use std::collections::HashMap;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use bollard::Docker;
use bollard::container::LogOutput;
use bollard::errors::Error;
use bollard::exec::{StartExecOptions, StartExecResults};
use bollard::models::{ContainerCreateBody, ExecConfig, HostConfig};
use bollard::query_parameters::{
    CreateImageOptions, InspectImageOptions, RemoveContainerOptions, ResizeExecOptions,
};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

use crate::lab::{Check, Lab};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TerminalSize {
    pub cols: u16,
    pub rows: u16,
}

pub enum ShellInput {
    Write(Vec<u8>),
    Resize(TerminalSize),
}

pub enum ShellEvent {
    Output(Vec<u8>),
    Closed(Result<()>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum CheckResult {
    Passed,
    OutputMismatch {
        lines: usize,
    },
    Failed {
        exit: i64,
        observation: Option<&'static str>,
    },
    RecoveryFailed(&'static str),
    TimedOut,
    Unavailable,
}

impl CheckResult {
    pub fn passed(&self) -> bool {
        *self == Self::Passed
    }

    pub fn observation(&self) -> Option<String> {
        match self {
            Self::Passed => None,
            Self::RecoveryFailed(message) => Some((*message).into()),
            Self::OutputMismatch { lines } => Some(match lines {
                0 => "The check produced no output.".into(),
                1 => "The check returned one line, but the value differed.".into(),
                count => format!("The check returned {count} lines, but the output differed."),
            }),
            Self::Failed { exit, observation } => Some(observation.map_or_else(
                || format!("The check exited with code {exit}."),
                str::to_owned,
            )),
            Self::TimedOut => {
                Some("No result within 8 seconds. Check whether the service is responding.".into())
            }
            Self::Unavailable => {
                Some("Docker could not run this check. Check that the lab is still running.".into())
            }
        }
    }
}

struct ExecOutput {
    exit: i64,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn check_result(output: ExecOutput, expected: Option<&str>) -> CheckResult {
    if output.exit == 0 {
        let actual = String::from_utf8_lossy(&output.stdout);
        let actual = actual.trim_end();
        return if expected.is_none_or(|expected| expected == actual) {
            CheckResult::Passed
        } else {
            CheckResult::OutputMismatch {
                lines: actual.lines().count(),
            }
        };
    }
    // Only show known observations. Raw check output can expose fixture values or answer keys.
    let stderr = String::from_utf8_lossy(&output.stderr).to_ascii_lowercase();
    let observation =
        if stderr.contains("permission denied") || stderr.contains("operation not permitted") {
            Some("The check encountered a permission error.")
        } else if stderr.contains("no such file or directory") {
            Some("The check could not find a required file or command.")
        } else if stderr.contains("connection refused") {
            Some("The service refused the connection.")
        } else if stderr.contains("timed out") || stderr.contains("timeout") {
            Some("The request timed out.")
        } else if stderr.contains("404 not found") {
            Some("The service returned HTTP 404.")
        } else if output.exit == 127 {
            Some("The check could not find a required command.")
        } else {
            None
        };
    CheckResult::Failed {
        exit: output.exit,
        observation,
    }
}

pub struct Runner {
    docker: Docker,
}

impl Runner {
    pub async fn connect() -> Result<Self> {
        let docker = Docker::connect_with_local_defaults()?;
        let docker = tokio::time::timeout(Duration::from_secs(4), async {
            let docker = docker.negotiate_version().await?;
            let version = docker.version().await?;
            Ok::<_, Error>((docker, version))
        })
        .await
        .context("Docker did not respond in time")?
        .context(
            "Could not reach local Docker. Check that Docker is running and your user has access.",
        )?;
        let (docker, version) = docker;
        ensure!(
            version.os.as_deref() == Some("linux"),
            "Kisuke needs a Docker engine running Linux containers"
        );
        Ok(Self { docker })
    }

    pub async fn has_image(&self, image: &str) -> Result<bool> {
        match self
            .docker
            .inspect_image(image, None::<InspectImageOptions>)
            .await
        {
            Ok(_) => Ok(true),
            Err(Error::DockerResponseServerError {
                status_code: 404, ..
            }) => Ok(false),
            Err(err) => Err(err).context("Could not inspect the lab image"),
        }
    }

    pub async fn pull_image(&self, image: &str) -> Result<()> {
        let (name, tag) = image.rsplit_once(':').context("Lab image needs a tag")?;
        let mut pull = self.docker.create_image(
            Some(CreateImageOptions {
                from_image: Some(name.into()),
                tag: Some(tag.into()),
                ..Default::default()
            }),
            None,
            None,
        );
        while let Some(update) = pull.next().await {
            update.with_context(|| format!("Could not download {image}"))?;
        }
        Ok(())
    }

    pub async fn create(&self, lab: &Lab) -> Result<String> {
        let setup = lab.setup_script()?;
        let container = self
            .docker
            .create_container(
                None,
                ContainerCreateBody {
                    image: Some(lab.image.clone()),
                    entrypoint: Some(vec!["/bin/sh".into(), "-c".into()]),
                    cmd: Some(vec![setup]),
                    labels: Some(HashMap::from([
                        ("devlab.managed".into(), "true".into()),
                        ("devlab.lab".into(), lab.id.clone()),
                    ])),
                    host_config: Some(HostConfig {
                        network_mode: Some("none".into()),
                        init: Some(true),
                        memory: Some(128 * 1024 * 1024),
                        pids_limit: Some(128),
                        security_opt: Some(vec!["no-new-privileges".into()]),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .await
            .context("Could not create the lab container")?;
        Ok(container.id)
    }

    pub async fn start(&self, id: &str, lab: &Lab) -> Result<()> {
        self.docker
            .start_container(id, None)
            .await
            .context("Could not start the lab container")?;
        // Wait for setup to finish before the first shell opens.
        for _ in 0..20 {
            if self.exec(id, &lab.ready).await?.exit == 0 {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        bail!("The lab container did not finish setting up")
    }

    pub async fn remove(&self, id: &str) -> Result<()> {
        match self
            .docker
            .remove_container(
                id,
                Some(RemoveContainerOptions {
                    force: true,
                    v: true,
                    ..Default::default()
                }),
            )
            .await
        {
            Ok(())
            | Err(Error::DockerResponseServerError {
                status_code: 404, ..
            }) => Ok(()),
            Err(err) => Err(err).context("Could not remove the lab container"),
        }
    }

    pub async fn check(&self, id: &str, check: &Check) -> CheckResult {
        match tokio::time::timeout(Duration::from_secs(8), self.exec(id, &check.command)).await {
            Ok(Ok(output)) => check_result(output, check.expected.as_deref()),
            Ok(Err(error)) => {
                eprintln!("Could not run objective check: {error:#}");
                CheckResult::Unavailable
            }
            Err(_) => CheckResult::TimedOut,
        }
    }

    pub async fn check_recovery(&self, source: &str, lab: &Lab) -> Result<CheckResult> {
        let read_script = [
            "sh".into(),
            "-c".into(),
            "test -f /lab/recover.sh && head -c 32769 /lab/recover.sh".into(),
        ];
        let output =
            tokio::time::timeout(Duration::from_secs(8), self.exec(source, &read_script)).await??;
        let script = String::from_utf8(output.stdout).ok();
        let Some(script) = script.filter(|text| {
            output.exit == 0
                && !text.trim().is_empty()
                && text.len() <= 32768
                && !text.contains('\0')
        }) else {
            return Ok(CheckResult::RecoveryFailed(
                "Provide /lab/recover.sh as a nonempty UTF-8 shell script of at most 32 KiB.",
            ));
        };

        let scratch = self.create(lab).await?;
        let result = self.replay_recovery(&scratch, lab, script).await;
        self.remove(&scratch).await?;
        result
    }

    async fn replay_recovery(&self, id: &str, lab: &Lab, script: String) -> Result<CheckResult> {
        self.start(id, lab).await?;
        let run = [
            "sh".into(),
            "-ec".into(),
            r#"cd /lab; printf '%s' "$1" > recover.sh; exec sh recover.sh >/dev/null 2>&1"#.into(),
            "replay".into(),
            script,
        ];
        for failure in [
            "The script did not recover a fresh lab.",
            "The script did not preserve the recovered state on rerun.",
        ] {
            match tokio::time::timeout(Duration::from_secs(8), self.exec(id, &run)).await {
                Err(_) => return Ok(CheckResult::TimedOut),
                Ok(output) => {
                    if output?.exit != 0 {
                        return Ok(CheckResult::RecoveryFailed(failure));
                    }
                }
            }
            for check in &lab.checks {
                let result = self.check(id, check).await;
                if !result.passed() {
                    return Ok(match result {
                        CheckResult::TimedOut | CheckResult::Unavailable => result,
                        _ => CheckResult::RecoveryFailed(failure),
                    });
                }
            }
        }
        Ok(CheckResult::Passed)
    }

    async fn exec(&self, id: &str, cmd: &[String]) -> Result<ExecOutput> {
        let exec = self
            .docker
            .create_exec(
                id,
                ExecConfig {
                    attach_stdout: Some(true),
                    attach_stderr: Some(true),
                    cmd: Some(cmd.to_vec()),
                    ..Default::default()
                },
            )
            .await?;
        let StartExecResults::Attached { mut output, .. } =
            self.docker.start_exec(&exec.id, None).await?
        else {
            bail!("Docker did not attach to the command")
        };
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        while let Some(chunk) = output.next().await {
            match chunk? {
                LogOutput::StdErr { message } => {
                    let available = 4096usize.saturating_sub(stderr.len());
                    stderr.extend_from_slice(&message[..message.len().min(available)]);
                }
                chunk => stdout.extend_from_slice(chunk.as_ref()),
            }
        }
        let exit = self
            .docker
            .inspect_exec(&exec.id)
            .await?
            .exit_code
            .context("Docker did not report the command exit code")?;
        Ok(ExecOutput {
            exit,
            stdout,
            stderr,
        })
    }

    pub async fn shell(
        &self,
        id: &str,
        size: TerminalSize,
        events: mpsc::Sender<ShellEvent>,
    ) -> Result<mpsc::Sender<ShellInput>> {
        let exec = self
            .docker
            .create_exec(
                id,
                ExecConfig {
                    attach_stdin: Some(true),
                    attach_stdout: Some(true),
                    attach_stderr: Some(true),
                    tty: Some(true),
                    env: Some(vec!["TERM=xterm-256color".into()]),
                    cmd: Some(vec!["/bin/sh".into(), "-i".into()]),
                    working_dir: Some("/lab".into()),
                    console_size: Some(vec![usize::from(size.rows), usize::from(size.cols)]),
                    ..Default::default()
                },
            )
            .await?;
        let StartExecResults::Attached {
            mut input,
            mut output,
        } = self
            .docker
            .start_exec(
                &exec.id,
                Some(StartExecOptions {
                    tty: true,
                    ..Default::default()
                }),
            )
            .await?
        else {
            bail!("Docker did not attach to the terminal")
        };

        let (sender, mut commands) = mpsc::channel(256);
        let docker = self.docker.clone();
        tokio::spawn(async move {
            let write = async {
                while let Some(command) = commands.recv().await {
                    match command {
                        ShellInput::Write(bytes) => input.write_all(&bytes).await?,
                        ShellInput::Resize(size) => {
                            docker
                                .resize_exec(
                                    &exec.id,
                                    ResizeExecOptions {
                                        w: i32::from(size.cols),
                                        h: i32::from(size.rows),
                                    },
                                )
                                .await?
                        }
                    }
                }
                Ok(())
            };
            let read = async {
                while let Some(chunk) = output.next().await {
                    if events
                        .send(ShellEvent::Output(chunk?.into_bytes().to_vec()))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Ok(())
            };
            let result = tokio::select! {
                result = write => result,
                result = read => result,
            };
            let _ = events.send(ShellEvent::Closed(result)).await;
        });
        Ok(sender)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires Docker and the BusyBox lab image"]
    async fn recovery_requires_a_repeatable_repair() -> Result<()> {
        let catalog = crate::lab::catalog()?;
        let lab = catalog
            .labs
            .iter()
            .find(|lab| lab.id == "repair-symlink")
            .unwrap();
        let runner = Runner::connect().await?;
        let source = runner.create(lab).await?;
        let outcome: Result<()> = async {
            runner.start(&source, lab).await?;
            for (script, passes) in [
                ("true", false),
                (
                    "test ! -e service.conf && ln -snf config/service.conf service.conf",
                    false,
                ),
                ("ln -snf config/service.conf service.conf", true),
            ] {
                let command = [
                    "sh".into(),
                    "-ec".into(),
                    r#"printf '%s' "$1" > /lab/recover.sh"#.into(),
                    "write".into(),
                    script.into(),
                ];
                ensure!(runner.exec(&source, &command).await?.exit == 0);
                ensure!(runner.check_recovery(&source, lab).await?.passed() == passes);
            }
            Ok(())
        }
        .await;
        runner.remove(&source).await?;
        outcome
    }

    #[test]
    fn feedback_keeps_expected_values_and_command_output_private() {
        let output = ExecOutput {
            exit: 0,
            stdout: b"observed value\n".to_vec(),
            stderr: Vec::new(),
        };
        let mismatch = check_result(output, Some("answer key"));
        assert_eq!(mismatch, CheckResult::OutputMismatch { lines: 1 });
        let feedback = mismatch.observation().unwrap();
        assert!(!feedback.contains("observed value"));
        assert!(!feedback.contains("answer key"));

        let missing = check_result(
            ExecOutput {
                exit: 1,
                stdout: Vec::new(),
                stderr: b"cat: /lab/answer-key: No such file or directory".to_vec(),
            },
            None,
        );
        assert_eq!(
            missing.observation().as_deref(),
            Some("The check could not find a required file or command.")
        );
    }
}
