use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension};

use crate::theme::Theme;

pub struct Progress(Connection);

impl Progress {
    pub fn open() -> Result<Self> {
        let base = std::env::var_os("XDG_DATA_HOME")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .or_else(default_data_directory)
            .context("No local data directory is configured")?;
        let dir = base.join("devlab");
        std::fs::create_dir_all(&dir).context("Could not create the Kisuke data directory")?;
        let connection = Connection::open(dir.join("progress.sqlite3"))
            .context("Could not open lab progress")?;
        connection.busy_timeout(Duration::from_secs(2))?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS completions (
                lab_id TEXT PRIMARY KEY NOT NULL,
                completed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            CREATE TABLE IF NOT EXISTS preferences (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
            );",
        )?;
        let progress = Self(connection);
        // Keep the original completion when upgrading from a file-based install.
        if dir.join("port-mismatch.completed").is_file() {
            progress.complete("port-mismatch")?;
        }
        Ok(progress)
    }

    pub fn completed(&self) -> Result<HashSet<String>> {
        let mut query = self.0.prepare("SELECT lab_id FROM completions")?;
        Ok(query
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?)
    }

    pub fn complete(&self, id: &str) -> Result<()> {
        self.0
            .execute(
                "INSERT OR IGNORE INTO completions (lab_id) VALUES (?1)",
                [id],
            )
            .context("Could not save lab completion")?;
        Ok(())
    }

    pub fn theme(&self) -> Result<Theme> {
        let value: Option<String> = self
            .0
            .query_row(
                "SELECT value FROM preferences WHERE key = 'theme'",
                [],
                |row| row.get(0),
            )
            .optional()
            .context("Could not load the theme preference")?;
        Ok(if value.as_deref() == Some(Theme::Light.label()) {
            Theme::Light
        } else {
            Theme::Dark
        })
    }

    pub fn save_theme(&self, theme: Theme) -> Result<()> {
        self.0
            .execute(
                "INSERT INTO preferences (key, value) VALUES ('theme', ?1)
                ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [theme.label()],
            )
            .context("Could not save the theme preference")?;
        Ok(())
    }
}

#[cfg(windows)]
fn default_data_directory() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
}

#[cfg(not(windows))]
fn default_data_directory() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
}
