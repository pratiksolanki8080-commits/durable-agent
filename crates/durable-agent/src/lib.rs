//! Durable Agent — public API.

pub use durable_budget::{Budget, MicroUsd};
pub use durable_checkpoint::{Checkpoint, CheckpointStore, LocalStore};
pub use durable_provider::{MockProvider, OpenAICompat, Provider};
pub use durable_runtime::{
    RunResult, Runtime, RuntimeError, Step, StepBuilder, Workflow, WorkflowBuilder,
};

use std::sync::Arc;

impl Runtime {
    /// Convenience: local filesystem checkpoints + mock provider (for demos/tests).
    pub fn local_mock(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        let store = Arc::new(LocalStore::new(path)?);
        let provider = Arc::new(MockProvider);
        Ok(Self::new(store, provider))
    }

    /// Local checkpoints + OpenAI-compatible provider.
    pub fn local_openai(
        path: impl AsRef<std::path::Path>,
        base_url: impl Into<String>,
        api_key: impl Into<String>,
    ) -> anyhow::Result<Self> {
        let store = Arc::new(LocalStore::new(path)?);
        let provider = Arc::new(OpenAICompat::new(base_url, api_key));
        Ok(Self::new(store, provider))
    }
}
