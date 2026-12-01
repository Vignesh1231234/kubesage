//! Optional provider-agnostic LLM mode (Stage 5).
//!
//! Offline rules always run first. The LLM is only used to explain long-tail
//! errors and is configured entirely via environment variables:
//!   KUBESAGE_LLM_BASE_URL  (e.g. http://localhost:11434/v1  OR  https://api.openai.com/v1  OR  https://api.anthropic.com/v1)
//!   KUBESAGE_LLM_API_KEY   (never stored, never committed)
//!   KUBESAGE_LLM_MODEL     (e.g. qwen2.5:0.5b  OR  gpt-4o-mini  OR  claude-...)
//!
//! Fully local works (Ollama / llama.cpp).

use serde_json::json;

use crate::error::KubesageError;

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl LlmConfig {
    /// Build from `KUBESAGE_LLM_*` env vars. Returns `None` if not configured.
    pub fn from_env() -> Option<Self> {
        let base_url = std::env::var("KUBESAGE_LLM_BASE_URL").ok()?;
        let model = std::env::var("KUBESAGE_LLM_MODEL").ok()?;
        let api_key = std::env::var("KUBESAGE_LLM_API_KEY").unwrap_or_default();
        Some(Self {
            base_url,
            api_key,
            model,
        })
    }
}

const SYSTEM_PROMPT: &str = "You are a senior Kubernetes SRE. Given a Kubernetes error (and any rule-engine hints), explain the root cause in plain English and give exact copy-paste kubectl fixes. Be concise. Never suggest mutating commands without a warning; prefer read-only diagnostics.";

/// Ask the configured LLM to explain `error_text`. Provider-agnostic (OpenAI-compatible `/chat/completions`).
pub async fn explain(
    cfg: &LlmConfig,
    error_text: &str,
    offline_hints: &str,
) -> Result<String, KubesageError> {
    let client = reqwest::Client::new();
    let url = format!("{}/chat/completions", cfg.base_url.trim_end_matches('/'));
    let user = format!(
        "Kubernetes error:\n{error_text}\n\nOffline rule-engine hints (may be incomplete):\n{offline_hints}\n\nExplain root cause + exact fix."
    );
    let body = json!({
        "model": cfg.model,
        "stream": false,
        "messages": [
            { "role": "system", "content": SYSTEM_PROMPT },
            { "role": "user", "content": user }
        ]
    });

    let mut req = client.post(&url).json(&body);
    if !cfg.api_key.is_empty() {
        req = req.bearer_auth(&cfg.api_key);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| KubesageError::Other(anyhow::anyhow!("LLM request failed: {e}")))?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(KubesageError::Other(anyhow::anyhow!(
            "LLM HTTP {status}: {body}"
        )));
    }
    let v: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| KubesageError::Other(anyhow::anyhow!("LLM json error: {e}")))?;
    let content = v
        .pointer("/choices/0/message/content")
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string();
    Ok(content)
}
