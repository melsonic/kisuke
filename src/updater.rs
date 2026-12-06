use std::fs::{self, File};
use std::io::{Read, Seek, Write};
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use reqwest::{Client, StatusCode, redirect};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

const REPOSITORY: Option<&str> = option_env!("DEVLAB_UPDATE_REPOSITORY");
const MAX_BINARY_SIZE: u64 = 100 * 1024 * 1024;

#[derive(Clone, Copy)]
enum ReleaseBinary {
    LinuxX64,
    MacArm64,
    MacX64,
    WindowsX64,
}

impl ReleaseBinary {
    fn current() -> Option<Self> {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => Some(Self::LinuxX64),
            ("macos", "aarch64") => Some(Self::MacArm64),
            ("macos", "x86_64") => Some(Self::MacX64),
            ("windows", "x86_64") => Some(Self::WindowsX64),
            _ => None,
        }
    }

    fn asset(self) -> &'static str {
        match self {
            Self::LinuxX64 => "devlab-linux-x86_64",
            Self::MacArm64 => "devlab-macos-arm64",
            Self::MacX64 => "devlab-macos-x86_64",
            Self::WindowsX64 => "devlab-windows-x86_64.exe",
        }
    }

    fn matches(self, file: &mut File) -> Result<bool> {
        file.rewind()?;
        let mut header = [0; 20];
        file.read_exact(&mut header)?;
        match self {
            Self::LinuxX64 => Ok(header.starts_with(b"\x7fELF\x02\x01")
                && u16::from_le_bytes([header[18], header[19]]) == 62),
            Self::MacArm64 => Ok(header.starts_with(b"\xcf\xfa\xed\xfe\x0c\x00\x00\x01")),
            Self::MacX64 => Ok(header.starts_with(b"\xcf\xfa\xed\xfe\x07\x00\x00\x01")),
            Self::WindowsX64 => {
                if !header.starts_with(b"MZ") {
                    return Ok(false);
                }
                let mut offset = [0; 4];
                file.seek(std::io::SeekFrom::Start(0x3c))?;
                file.read_exact(&mut offset)?;
                file.seek(std::io::SeekFrom::Start(u32::from_le_bytes(offset).into()))?;
                let mut pe = [0; 6];
                file.read_exact(&mut pe)?;
                Ok(&pe == b"PE\0\0\x64\x86")
            }
        }
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

pub async fn check_and_install() -> Result<Option<Version>> {
    let Some((repository, binary)) = REPOSITORY.zip(ReleaseBinary::current()) else {
        return Ok(None);
    };
    let (owner, name) = repository
        .split_once('/')
        .context("Expected a GitHub owner/repo")?;
    ensure!(
        [owner, name].iter().all(|part| {
            !part.is_empty()
                && *part != "."
                && *part != ".."
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte))
        }),
        "Invalid GitHub repository name"
    );

    let destination = std::env::current_exe().context("Could not locate Kisuke's executable")?;
    let running_path = if cfg!(target_os = "linux") {
        Path::new("/proc/self/exe")
    } else {
        &destination
    };
    let running = File::open(running_path).context("Could not open the running executable")?;
    let client = Client::builder()
        .user_agent(concat!("Kisuke/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .redirect_policy(redirect::Policy::custom(|attempt| {
            match attempt.url().host_str() {
                Some(
                    "api.github.com"
                    | "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com",
                ) if attempt.previous().len() < 5 => attempt.follow(),
                _ => attempt.error("Unexpected GitHub release redirect"),
            }
        }))
        .build()?;
    let response = client
        .get(format!(
            "https://api.github.com/repos/{repository}/releases/latest"
        ))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .context("Could not check GitHub for a Kisuke release")?;
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let release: Release = response.error_for_status()?.json().await?;
    let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
    let Some(version) = newer_version(&release.tag_name, &current)? else {
        return Ok(None);
    };
    let asset_name = binary.asset();
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == asset_name)
        .with_context(|| format!("The Kisuke release is missing {asset_name}"))?;
    let directory = destination
        .parent()
        .context("Kisuke has no executable directory")?;
    let mut staged = NamedTempFile::new_in(directory)
        .context("Could not create an update file beside the executable")?;
    let url = format!(
        "https://github.com/{repository}/releases/download/{}/{asset_name}",
        release.tag_name
    );
    let digest = download(&client, &url, asset, staged.as_file_mut()).await?;
    ensure!(
        binary.matches(staged.as_file_mut())?,
        "The update is not the expected executable format for {asset_name}"
    );
    if install(staged, running, &destination, &digest)? {
        return Ok(Some(version));
    }
    Ok(None)
}

fn newer_version(tag: &str, current: &Version) -> Result<Option<Version>> {
    let version = Version::parse(
        tag.strip_prefix('v')
            .context("Expected a vVERSION release tag")?,
    )?;
    Ok((version.pre.is_empty() && version.cmp_precedence(current).is_gt()).then_some(version))
}

async fn download(
    client: &Client,
    url: &str,
    asset: &Asset,
    staged: &mut File,
) -> Result<[u8; 32]> {
    ensure!(
        (1..=MAX_BINARY_SIZE).contains(&asset.size),
        "Unexpected update file size"
    );
    let digest = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .context("GitHub did not provide a SHA-256 digest for the update")?;
    let mut expected = [0; 32];
    hex::decode_to_slice(digest, &mut expected).context("Invalid update digest")?;

    let mut response = client
        .get(url)
        .timeout(Duration::from_secs(300))
        .send()
        .await?
        .error_for_status()?;
    let mut actual = Sha256::new();
    let mut size = 0;
    while let Some(chunk) = response.chunk().await? {
        size += chunk.len() as u64;
        ensure!(
            size <= asset.size,
            "The update exceeded its published file size"
        );
        staged.write_all(&chunk)?;
        actual.update(&chunk);
    }
    ensure!(size == asset.size, "The update download was incomplete");
    ensure!(
        actual.finalize()[..] == expected,
        "The update failed its SHA-256 check"
    );
    Ok(expected)
}

#[cfg(unix)]
fn install(
    staged: NamedTempFile,
    running: File,
    destination: &Path,
    _digest: &[u8; 32],
) -> Result<bool> {
    // Instances of the same executable lock the same inode. Recheck the path after
    // locking so a slower updater cannot overwrite a binary already installed.
    running.lock()?;
    let original = running.metadata()?;
    let installed = fs::symlink_metadata(destination)?;
    if (installed.dev(), installed.ino()) != (original.dev(), original.ino()) {
        return Ok(false);
    }
    staged
        .as_file()
        .set_permissions(fs::Permissions::from_mode(original.mode() & 0o777))?;
    staged.as_file().sync_all()?;
    staged
        .persist(destination)
        .map_err(|error| error.error)
        .context("Could not replace the Kisuke executable")?;
    Ok(true)
}

#[cfg(windows)]
fn install(
    staged: NamedTempFile,
    mut running: File,
    destination: &Path,
    digest: &[u8; 32],
) -> Result<bool> {
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut original = Sha256::new();
    std::io::copy(&mut running, &mut original)?;
    staged.as_file().sync_all()?;
    let staged = staged.into_temp_path();
    let powershell =
        PathBuf::from(std::env::var_os("SystemRoot").context("SystemRoot is unavailable")?)
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    Command::new(powershell)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("../scripts/apply-update.ps1"),
        ])
        .env("DEVLAB_UPDATE_PID", std::process::id().to_string())
        .env("DEVLAB_UPDATE_PATH", destination)
        .env("DEVLAB_UPDATE_STAGED", &*staged)
        .env(
            "DEVLAB_UPDATE_ORIGINAL_SHA256",
            hex::encode(original.finalize()),
        )
        .env("DEVLAB_UPDATE_STAGED_SHA256", hex::encode(digest))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .context("Could not start the Windows update helper")?;
    staged.keep()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_newer_stable_versions() -> Result<()> {
        let current = Version::parse("0.1.9")?;
        assert_eq!(
            newer_version("v0.1.10", &current)?,
            Some(Version::parse("0.1.10")?)
        );
        for tag in ["v0.1.8", "v0.1.9", "v0.1.9+rebuild", "v0.2.0-beta.1"] {
            assert_eq!(newer_version(tag, &current)?, None);
        }
        assert!(newer_version("latest", &current).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn replaces_the_binary_once_and_keeps_it_executable() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let destination = directory.path().join("devlab");
        fs::write(&destination, b"old")?;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o755))?;
        let running = File::open(&destination)?;
        let stale = File::open(&destination)?;

        let mut staged = NamedTempFile::new_in(directory.path())?;
        staged.write_all(b"new")?;
        assert!(install(staged, running, &destination, &[0; 32])?);
        assert_eq!(fs::metadata(&destination)?.mode() & 0o777, 0o755);

        let mut staged = NamedTempFile::new_in(directory.path())?;
        staged.write_all(b"stale")?;
        assert!(!install(staged, stale, &destination, &[0; 32])?);
        assert_eq!(fs::read(&destination)?, b"new");
        Ok(())
    }

    #[test]
    fn recognizes_only_the_expected_executable_format() -> Result<()> {
        let mut elf = [0; 20];
        elf[..6].copy_from_slice(b"\x7fELF\x02\x01");
        elf[18] = 62;
        let mut mac_arm = [0; 20];
        mac_arm[..8].copy_from_slice(b"\xcf\xfa\xed\xfe\x0c\x00\x00\x01");
        let mut mac_x64 = mac_arm;
        mac_x64[4] = 7;
        let mut pe = [0; 70];
        pe[..2].copy_from_slice(b"MZ");
        pe[0x3c] = 64;
        pe[64..].copy_from_slice(b"PE\0\0\x64\x86");

        for (index, (header, format)) in [
            (elf.as_slice(), ReleaseBinary::LinuxX64),
            (mac_arm.as_slice(), ReleaseBinary::MacArm64),
            (mac_x64.as_slice(), ReleaseBinary::MacX64),
            (pe.as_slice(), ReleaseBinary::WindowsX64),
        ]
        .into_iter()
        .enumerate()
        {
            let mut file = tempfile::tempfile()?;
            file.write_all(header)?;
            assert!(format.matches(&mut file)?);
            assert_eq!(ReleaseBinary::LinuxX64.matches(&mut file)?, index == 0);
        }
        Ok(())
    }
}
