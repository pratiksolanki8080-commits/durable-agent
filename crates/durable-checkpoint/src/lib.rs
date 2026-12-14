//! Checkpoint storage for durable agent runs.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub run_id: Uuid,
    pub step_index: usize,
    pub step_name: String,
    pub state: serde_json::Value,
    pub cost_micro_usd: u64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Error)]
pub enum CheckpointError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("checkpoint not found")]
    NotFound,
}

#[async_trait]
pub trait CheckpointStore: Send + Sync {
    async fn save(&self, cp: &Checkpoint) -> Result<(), CheckpointError>;
    async fn latest(&self, run_id: Uuid) -> Result<Option<Checkpoint>, CheckpointError>;
    async fn list(&self, run_id: Uuid) -> Result<Vec<Checkpoint>, CheckpointError>;
}

/// Simple filesystem-backed store. One directory per run.
pub struct LocalStore {
    root: PathBuf,
}

impl LocalStore {
    pub fn new(root: impl AsRef<Path>) -> std::io::Result<Self> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    fn run_dir(&self, run_id: Uuid) -> PathBuf {
        self.root.join(run_id.to_string())
    }
}

#[async_trait]
impl CheckpointStore for LocalStore {
    async fn save(&self, cp: &Checkpoint) -> Result<(), CheckpointError> {
        let dir = self.run_dir(cp.run_id);
        tokio::fs::create_dir_all(&dir).await?;
        let path = dir.join(format!("{:06}_{}.json", cp.step_index, cp.step_name));
        let data = serde_json::to_vec_pretty(cp)?;
        tokio::fs::write(path, data).await?;
        Ok(())
    }

    async fn latest(&self, run_id: Uuid) -> Result<Option<Checkpoint>, CheckpointError> {
        let mut all = self.list(run_id).await?;
        Ok(all.pop())
    }

    async fn list(&self, run_id: Uuid) -> Result<Vec<Checkpoint>, CheckpointError> {
        let dir = self.run_dir(run_id);
        if !dir.exists() {
            return Ok(vec![]);
        }
        let mut entries = tokio::fs::read_dir(&dir).await?;
        let mut cps = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                let data = tokio::fs::read(&path).await?;
                let cp: Checkpoint = serde_json::from_slice(&data)?;
                cps.push(cp);
            }
        }
        cps.sort_by_key(|c| c.step_index);
        Ok(cps)
    }
}
