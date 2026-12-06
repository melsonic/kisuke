use std::collections::HashSet;
use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use rust_embed::RustEmbed;
use serde::Deserialize;

#[derive(RustEmbed)]
#[folder = "labs/"]
struct Assets;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub title: String,
    pub description: String,
}

pub struct Catalog {
    pub sections: Vec<Section>,
    pub labs: Vec<Arc<Lab>>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Beginner, Self::Intermediate, Self::Advanced];

    pub fn label(self) -> &'static str {
        match self {
            Self::Beginner => "Easy",
            Self::Intermediate => "Medium",
            Self::Advanced => "Hard",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub objective: String,
    pub command: Vec<String>,
    pub expected: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lab {
    pub id: String,
    pub section: String,
    pub difficulty: Difficulty,
    pub learning_value: u8,
    #[serde(default)]
    pub recovery_drill: bool,
    pub title: String,
    pub summary: String,
    pub scenario: String,
    pub hints: Vec<String>,
    pub image: String,
    pub setup: String,
    pub ready: Vec<String>,
    pub checks: Vec<Check>,
}

impl Lab {
    pub fn objectives(&self) -> impl Iterator<Item = &str> {
        let recovery = self.recovery_drill.then_some(
            "Write /lab/recover.sh as a self-contained shell script (32 KiB maximum). It runs from /lab on a fresh copy, then again after recovery. Both runs must finish within 8 seconds and pass all preceding objectives.",
        );
        self.checks
            .iter()
            .map(|check| check.objective.as_str())
            .chain(recovery)
    }

    pub fn matches_search(&self, terms: &[&str]) -> bool {
        if terms.is_empty() {
            return true;
        }
        let searchable = format!(
            "{} {} {} {} {}",
            self.title, self.summary, self.scenario, self.section, self.id,
        )
        .to_lowercase();
        terms.iter().all(|term| searchable.contains(term))
    }

    pub fn setup_script(&self) -> Result<String> {
        let asset = Assets::get(&self.setup)
            .with_context(|| format!("Missing setup script {} for {}", self.setup, self.id))?;
        String::from_utf8(asset.data.into_owned())
            .with_context(|| format!("Setup script {} must be UTF-8", self.setup))
    }
}

pub fn catalog() -> Result<Catalog> {
    let sections_asset = Assets::get("sections.json").context("Missing catalog sections")?;
    let sections: Vec<Section> =
        serde_json::from_slice(&sections_asset.data).context("Could not read catalog sections")?;
    let labs_asset = Assets::get("challenges.json").context("Missing challenge catalog")?;
    let labs: Vec<Lab> =
        serde_json::from_slice(&labs_asset.data).context("Could not read the challenge catalog")?;
    ensure!(
        !sections.is_empty(),
        "The challenge catalog needs a section"
    );
    ensure!(!labs.is_empty(), "The challenge catalog is empty");

    let mut section_ids = HashSet::new();
    for section in &sections {
        ensure!(!section.id.is_empty(), "Section ID cannot be empty");
        ensure!(
            section_ids.insert(&section.id),
            "Duplicate section ID: {}",
            section.id
        );
    }
    let mut ids = HashSet::new();
    for lab in &labs {
        ensure!(
            (1..=5).contains(&lab.learning_value),
            "Invalid learning value for {}",
            lab.id
        );
        ensure!(!lab.id.is_empty(), "Challenge ID cannot be empty");
        ensure!(ids.insert(&lab.id), "Duplicate challenge ID: {}", lab.id);
        ensure!(
            section_ids.contains(&lab.section),
            "Unknown section {} for {}",
            lab.section,
            lab.id
        );
        ensure!(
            !lab.ready.is_empty(),
            "Missing readiness command for {}",
            lab.id
        );
        ensure!(!lab.checks.is_empty(), "Missing objectives for {}", lab.id);
        ensure!(
            lab.checks.iter().all(|check| !check.command.is_empty()),
            "Missing check command for {}",
            lab.id
        );
        lab.setup_script()?;
    }
    Ok(Catalog {
        sections,
        labs: labs.into_iter().map(Arc::new).collect(),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_catalog_is_valid() -> anyhow::Result<()> {
        super::catalog()?;
        Ok(())
    }

    #[test]
    fn search_matches_words_across_titles_and_sections() -> anyhow::Result<()> {
        let catalog = super::catalog()?;
        let lab = catalog
            .labs
            .iter()
            .find(|lab| lab.id == "kubernetes-batch-scheduling")
            .unwrap();
        assert!(lab.matches_search(&["kubernetes", "scheduling"]));
        assert!(lab.matches_search(&["pending", "export"]));
        assert!(!lab.matches_search(&["scheduling", "dagger"]));
        Ok(())
    }
}
