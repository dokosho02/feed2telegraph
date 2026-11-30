//! Persistent history of already published entries (`data/rss_updates.json`).

use std::collections::HashMap;
use std::path::Path;

use anyhow::Context;
use serde::{Deserialize, Serialize};
use tracing::warn;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub title: String,
    pub link: String,
    pub telegraph: String,
    pub processed_at: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct History {
    #[serde(flatten)]
    entries: HashMap<String, HistoryRecord>,
}

impl History {
    /// Load the history file; a missing or unreadable file degrades to an
    /// empty history (first run in CI behaves like this).
    pub fn load(path: &Path) -> History {
        match std::fs::read_to_string(path) {
            Ok(raw) => match serde_json::from_str(&raw) {
                Ok(history) => history,
                Err(e) => {
                    warn!(path = %path.display(), error = %e, "history file is corrupt, starting empty");
                    History::default()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => History::default(),
            Err(e) => {
                warn!(path = %path.display(), error = %e, "failed to read history file, starting empty");
                History::default()
            }
        }
    }

    pub fn contains(&self, id: &str) -> bool {
        self.entries.contains_key(id)
    }

    pub fn record(&mut self, id: impl Into<String>, record: HistoryRecord) {
        self.entries.insert(id.into(), record);
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("failed to create {}", parent.display()))?;
            }
        }
        let json = serde_json::to_string_pretty(self).context("failed to serialize history")?;
        std::fs::write(path, json)
            .with_context(|| format!("failed to write history file {}", path.display()))?;
        Ok(())
    }
}
