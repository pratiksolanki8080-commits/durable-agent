//! LLM provider abstraction.

use async_trait::async_trait;
use durable_budget::MicroUsd;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionResponse {
    pub content: String,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub cost: MicroUsd,
}

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("api error: {0}")]
    Api(String),
    #[error("serialization: {0}")]
    Serde(#[from] serde_json::Error),
}

#[async_trait]
pub trait Provider: Send + Sync {
    async fn complete(&self, req: CompletionRequest) -> Result<CompletionResponse, ProviderError>;
}

/// OpenAI-compatible chat completions provider.
pub struct OpenAICompat {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
    /// micro-USD per 1K prompt tokens
    prompt_rate: u64,
    /// micro-USD per 1K completion tokens
    completion_rate: u64,
}

impl OpenAICompat {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key: api_key.into(),
            // rough defaults (adjust per model)
            prompt_rate: 500,      // $0.0005 / 1K
            completion_rate: 1500, // $0.0015 / 1K
        }
    }

    pub fn with_rates(mut self, prompt: u64, completion: u64) -> Self {
        self.prompt_rate = prompt;
        self.completion_rate = completion;
        self
    }
}

#[async_trait]
impl Provider for OpenAICompat {
    async fn complete(&self, req: CompletionRequest) -> Result<CompletionResponse, ProviderError> {
        let url = format!("{}/chat/completions", self.base_url);
        let body = serde_json::json!({
            "model": req.model,
            "messages": req.messages,
            "max_tokens": req.max_tokens,
            "temperature": req.temperature,
        });

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(ProviderError::Api(format!("{status}: {text}")));
        }

        let data: serde_json::Value = resp.json().await?;
        let content = data["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let prompt_tokens = data["usage"]["prompt_tokens"].as_u64().unwrap_or(0) as u32;
        let completion_tokens = data["usage"]["completion_tokens"].as_u64().unwrap_or(0) as u32;

        let cost = MicroUsd(
            (prompt_tokens as u64 * self.prompt_rate) / 1000
                + (completion_tokens as u64 * self.completion_rate) / 1000,
        );

        Ok(CompletionResponse {
            content,
            prompt_tokens,
            completion_tokens,
            cost,
        })
    }
}

/// Deterministic mock for tests and demos.
pub struct MockProvider;

#[async_trait]
impl Provider for MockProvider {
    async fn complete(&self, req: CompletionRequest) -> Result<CompletionResponse, ProviderError> {
        let last = req
            .messages
            .last()
            .map(|m| m.content.clone())
            .unwrap_or_default();
        Ok(CompletionResponse {
            content: format!("[mock] processed: {}", &last[..last.len().min(80)]),
            prompt_tokens: 100,
            completion_tokens: 50,
            cost: MicroUsd(200),
        })
    }
}
