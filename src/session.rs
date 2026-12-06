use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use tokio::sync::mpsc::{self, Receiver, Sender};

use crate::docker::{CheckResult, Runner, ShellEvent, ShellInput, TerminalSize};
use crate::lab::Lab;
use crate::progress::Progress;
use crate::theme::Theme;

pub enum Action {
    Start(Arc<Lab>, TerminalSize),
    OpenShell(TerminalSize),
    Check,
    Reset(TerminalSize),
    Stop,
    CheckDocker,
    SetTheme(Theme),
    Quit,
}

pub enum Update {
    Active(bool),
    Docker(DockerStatus),
    Activity(&'static str),
    Shell(Sender<ShellInput>),
    Output(Vec<u8>),
    ShellClosed(String),
    Idle(String),
    Checked {
        results: Vec<CheckResult>,
        saved: Result<()>,
    },
    Error(String),
}

pub enum DockerStatus {
    Checking,
    Ready,
    Unavailable(String),
}

async fn check_docker(ui: &Sender<Update>) {
    let status = match Runner::connect().await {
        Ok(_) => DockerStatus::Ready,
        Err(error) => DockerStatus::Unavailable(format!("{error:#}")),
    };
    let _ = ui.send(Update::Docker(status)).await;
}

struct Container {
    runner: Runner,
    id: String,
    lab: Arc<Lab>,
}

#[derive(Default)]
struct Session {
    container: Option<Container>,
    shell: Option<Receiver<ShellEvent>>,
}

impl Session {
    async fn start(
        &mut self,
        lab: Arc<Lab>,
        size: TerminalSize,
        ui: &Sender<Update>,
    ) -> Result<()> {
        ensure!(self.container.is_none(), "Stop the current lab first");
        let _ = ui.send(Update::Activity("Connecting to Docker…")).await;
        let runner = match Runner::connect().await {
            Ok(runner) => runner,
            Err(error) => {
                let _ = ui
                    .send(Update::Docker(DockerStatus::Unavailable(format!(
                        "{error:#}"
                    ))))
                    .await;
                return Err(error);
            }
        };
        if !runner.has_image(&lab.image).await? {
            let _ = ui.send(Update::Activity("Downloading lab image…")).await;
            runner.pull_image(&lab.image).await?;
        }
        let _ = ui.send(Update::Activity("Starting lab…")).await;
        let id = runner.create(&lab).await?;
        self.container = Some(Container { runner, id, lab });
        let container = self.container.as_ref().expect("container was just created");
        if let Err(error) = container.runner.start(&container.id, &container.lab).await {
            return match self.stop().await {
                Ok(()) => Err(error),
                Err(cleanup) => Err(error.context(format!("Cleanup also failed: {cleanup:#}"))),
            };
        }
        let _ = ui.send(Update::Activity("Opening shell…")).await;
        self.open_shell(size, ui).await
    }

    async fn open_shell(&mut self, size: TerminalSize, ui: &Sender<Update>) -> Result<()> {
        let container = self.container.as_ref().context("Start the lab first")?;
        let (events, shell) = mpsc::channel(64);
        let input = container.runner.shell(&container.id, size, events).await?;
        self.shell = Some(shell);
        let _ = ui.send(Update::Shell(input)).await;
        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        if let Some(container) = &self.container {
            container.runner.remove(&container.id).await?;
        }
        self.shell = None;
        self.container = None;
        Ok(())
    }

    async fn reset(&mut self, size: TerminalSize, ui: &Sender<Update>) -> Result<()> {
        let lab = self
            .container
            .as_ref()
            .context("Start the lab first")?
            .lab
            .clone();
        self.stop().await?;
        let _ = ui.send(Update::Idle("Resetting lab".into())).await;
        self.start(lab, size, ui).await
    }

    async fn check(&self) -> Result<Vec<CheckResult>> {
        let container = self.container.as_ref().context("Start the lab first")?;
        let mut results = Vec::with_capacity(container.lab.checks.len());
        for check in &container.lab.checks {
            results.push(container.runner.check(&container.id, check).await);
        }
        if container.lab.recovery_drill && results.iter().all(CheckResult::passed) {
            results.push(
                container
                    .runner
                    .check_recovery(&container.id, &container.lab)
                    .await?,
            );
        }
        Ok(results)
    }
}

pub async fn run(mut actions: Receiver<Action>, ui: Sender<Update>, progress: Option<Progress>) {
    let mut session = Session::default();
    check_docker(&ui).await;
    loop {
        let result = tokio::select! {
            action = actions.recv() => match action {
                Some(Action::Start(lab, size)) => session.start(lab, size, &ui).await,
                Some(Action::OpenShell(size)) => session.open_shell(size, &ui).await,
                Some(Action::Reset(size)) => session.reset(size, &ui).await,
                Some(Action::Stop) => match session.stop().await {
                    Ok(()) => {
                        let _ = ui.send(Update::Idle("Lab stopped".into())).await;
                        Ok(())
                    }
                    Err(error) => Err(error),
                },
                Some(Action::Check) => match session.check().await {
                    Ok(results) => {
                        let saved = if results.iter().all(CheckResult::passed) {
                            let id = &session.container.as_ref().expect("check needs a container").lab.id;
                            progress.as_ref()
                                .context("The progress database is unavailable")
                                .and_then(|progress| progress.complete(id))
                        } else {
                            Ok(())
                        };
                        let _ = ui.send(Update::Checked { results, saved }).await;
                        Ok(())
                    }
                    Err(error) => Err(error),
                },
                Some(Action::SetTheme(theme)) => {
                    if let Err(error) = progress.as_ref()
                        .context("The preferences database is unavailable")
                        .and_then(|progress| progress.save_theme(theme))
                    {
                        let _ = ui.send(Update::Error(format!("{error:#}"))).await;
                    }
                    continue;
                }
                Some(Action::CheckDocker) => {
                    check_docker(&ui).await;
                    continue;
                }
                Some(Action::Quit) | None => break,
            },
            event = async {
                match &mut session.shell {
                    Some(shell) => shell.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                match event {
                    Some(ShellEvent::Output(bytes)) => {
                        if ui.send(Update::Output(bytes)).await.is_err() {
                            break;
                        }
                    }
                    Some(ShellEvent::Closed(Err(error))) => {
                        session.shell = None;
                        let _ = ui.send(Update::ShellClosed(format!("Shell disconnected: {error:#}"))).await;
                    }
                    Some(ShellEvent::Closed(Ok(()))) | None => {
                        session.shell = None;
                        let _ = ui.send(Update::ShellClosed("Shell exited".into())).await;
                    }
                }
                continue;
            }
        };
        if let Err(error) = result {
            let _ = ui.send(Update::Error(format!("{error:#}"))).await;
        }
        let _ = ui.send(Update::Active(session.container.is_some())).await;
    }
    if let Err(error) = session.stop().await {
        eprintln!("Could not clean up the lab container: {error:#}");
    }
}
