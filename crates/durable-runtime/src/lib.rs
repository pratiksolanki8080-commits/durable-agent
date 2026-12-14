//! Core durable workflow runtime.

use chrono::Utc;
use durable_budget::{Budget, BudgetError, MicroUsd};
use durable_checkpoint::{Checkpoint, CheckpointStore};
use durable_provider::{ChatMessage, CompletionRequest, Provider};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepKind {
    Llm { prompt: String, model: String },
    Tool { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub name: String,
    pub kind: StepKind,
    pub max_retries: u32,
}

impl Step {
    pub fn llm(name: impl Into<String>) -> StepBuilder {
        StepBuilder {
            name: name.into(),
            kind: None,
            max_retries: 2,
        }
    }
}

pub struct StepBuilder {
    name: String,
    kind: Option<StepKind>,
    max_retries: u32,
}

impl StepBuilder {
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.kind = Some(StepKind::Llm {
            prompt: prompt.into(),
            model: "gpt-4o-mini".into(),
        });
        self
    }

    pub fn model(mut self, model: impl Into<String>) -> Self {
        if let Some(StepKind::Llm { prompt, .. }) = self.kind.take() {
            self.kind = Some(StepKind::Llm {
                prompt,
                model: model.into(),
            });
        }
        self
    }

    pub fn max_retries(mut self, n: u32) -> Self {
        self.max_retries = n;
        self
    }

    pub fn build(self) -> Step {
        Step {
            name: self.name,
            kind: self.kind.unwrap_or(StepKind::Llm {
                prompt: String::new(),
                model: "gpt-4o-mini".into(),
            }),
            max_retries: self.max_retries,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Workflow {
    pub name: String,
    pub steps: Vec<Step>,
    pub budget: Budget,
}

impl Workflow {
    pub fn new(name: impl Into<String>) -> WorkflowBuilder {
        WorkflowBuilder {
            name: name.into(),
            steps: vec![],
            budget: Budget::from_usd(1.0),
        }
    }
}

pub struct WorkflowBuilder {
    name: String,
    steps: Vec<Step>,
    budget: Budget,
}

impl WorkflowBuilder {
    pub fn step(mut self, builder: StepBuilder) -> Self {
        self.steps.push(builder.build());
        self
    }

    pub fn budget(mut self, budget: Budget) -> Self {
        self.budget = budget;
        self
    }

    pub fn build(self) -> Workflow {
        Workflow {
            name: self.name,
            steps: self.steps,
            budget: self.budget,
        }
    }
}

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("budget: {0}")]
    Budget(#[from] BudgetError),
    #[error("checkpoint: {0}")]
    Checkpoint(#[from] durable_checkpoint::CheckpointError),
    #[error("provider: {0}")]
    Provider(#[from] durable_provider::ProviderError),
    #[error("step failed after retries: {0}")]
    StepFailed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub run_id: Uuid,
    pub output: String,
    pub total_cost: MicroUsd,
    pub steps_completed: usize,
}

impl RunResult {
    pub fn cost_usd(&self) -> f64 {
        self.total_cost.as_usd()
    }
}

pub struct Runtime {
    store: Arc<dyn CheckpointStore>,
    provider: Arc<dyn Provider>,
}

impl Runtime {
    pub fn new(store: Arc<dyn CheckpointStore>, provider: Arc<dyn Provider>) -> Self {
        Self { store, provider }
    }

    pub async fn run(&self, mut workflow: Workflow) -> Result<RunResult, RuntimeError> {
        let run_id = Uuid::new_v4();
        tracing::info!(%run_id, workflow = %workflow.name, "starting run");

        // Try resume
        let start_index = if let Some(cp) = self.store.latest(run_id).await? {
            tracing::info!(step = cp.step_index, "resuming from checkpoint");
            workflow.budget = Budget::new(workflow.budget.ceiling()); // re-apply ceiling
            // In a full impl we would restore spent from cp.cost_micro_usd
            cp.step_index + 1
        } else {
            0
        };

        let mut last_output = String::new();
        let mut total_cost = MicroUsd(0);

        for (idx, step) in workflow.steps.iter().enumerate().skip(start_index) {
            tracing::info!(step = %step.name, index = idx, "executing step");

            let mut attempts = 0;
            let result = loop {
                attempts += 1;
                match self.execute_step(step, &last_output).await {
                    Ok(resp) => break Ok(resp),
                    Err(e) if attempts <= step.max_retries => {
                        tracing::warn!(attempt = attempts, error = %e, "retrying step");
                        tokio::time::sleep(std::time::Duration::from_millis(200 * attempts as u64)).await;
                    }
                    Err(e) => break Err(e),
                }
            };

            let resp = result.map_err(|e| RuntimeError::StepFailed(e.to_string()))?;

            workflow.budget.charge(resp.cost)?;
            total_cost = total_cost.saturating_add(resp.cost);
            last_output = resp.content;

            let cp = Checkpoint {
                run_id,
                step_index: idx,
                step_name: step.name.clone(),
                state: serde_json::json!({ "output": last_output }),
                cost_micro_usd: total_cost.0,
                created_at: Utc::now(),
            };
            self.store.save(&cp).await?;
        }

        Ok(RunResult {
            run_id,
            output: last_output,
            total_cost,
            steps_completed: workflow.steps.len(),
        })
    }

    async fn execute_step(
        &self,
        step: &Step,
        previous: &str,
    ) -> Result<durable_provider::CompletionResponse, durable_provider::ProviderError> {
        match &step.kind {
            StepKind::Llm { prompt, model } => {
                let user_content = if previous.is_empty() {
                    prompt.clone()
                } else {
                    format!("{prompt}\n\nPrevious output:\n{previous}")
                };
                let req = CompletionRequest {
                    model: model.clone(),
                    messages: vec![
                        ChatMessage {
                            role: "system".into(),
                            content: "You are a careful assistant. Be concise and accurate.".into(),
                        },
                        ChatMessage {
                            role: "user".into(),
                            content: user_content,
                        },
                    ],
                    max_tokens: Some(1024),
                    temperature: Some(0.2),
                };
                self.provider.complete(req).await
            }
            StepKind::Tool { name } => {
                // Placeholder tool execution
                Ok(durable_provider::CompletionResponse {
                    content: format!("[tool:{name}] executed"),
                    prompt_tokens: 0,
                    completion_tokens: 0,
                    cost: MicroUsd(0),
                })
            }
        }
    }
}
