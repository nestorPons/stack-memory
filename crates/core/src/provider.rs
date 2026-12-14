//! Proveedor de extracción: catálogo e inferencia de OpenCode.
//!
//! El catálogo es público; la inferencia exige `Authorization: Bearer oc_sk_…`.
//! Solo se aceptan modelos servidos por Chat Completions.

use serde_json::Value;
use std::time::Duration;
use thiserror::Error;

pub const DEFAULT_CATALOG_URL: &str = "https://opencode.ai/inference/v1/models";
pub const DEFAULT_BASE_URL: &str = "https://opencode.ai/inference/openai/v1";
pub const DEFAULT_MODEL: &str = "deepseek-v4.1-flash";

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("http: {0}")]
    Http(String),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("modelo no encontrado: {0}")]
    Missing(String),
    #[error("modelo no compatible: {0} (se exige chat-completions)")]
    Unsupported(String),
    #[error("sin clave: exporta STACK_MEMORY_API_KEY")]
    MissingKey,
}

#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub id: String,
    pub canonical_id: Option<String>,
    pub api: String,
    pub base_url: String,
    pub structured_output: bool,
    pub context: Option<u64>,
    pub input_price: Option<f64>,
    pub output_price: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct LiveCheck {
    pub text: String,
    pub cost: Option<f64>,
    pub tokens_in: Option<u64>,
    pub tokens_out: Option<u64>,
}

pub fn catalog_url() -> String {
    std::env::var("MEM_CATALOG_URL").unwrap_or_else(|_| DEFAULT_CATALOG_URL.to_string())
}

pub fn base_url() -> String {
    std::env::var("MEM_EXTRACT_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string())
}

pub fn model_id() -> String {
    std::env::var("MEM_EXTRACT_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string())
}

pub fn api_key() -> Option<String> {
    std::env::var("STACK_MEMORY_API_KEY")
        .ok()
        .or_else(|| std::env::var("OPENCODE_API_KEY").ok())
        .filter(|value| !value.trim().is_empty())
}

fn agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build();
    config.into()
}

pub fn fetch_catalog() -> Result<Vec<ModelInfo>, ProviderError> {
    let response = agent()
        .get(&catalog_url())
        .call()
        .map_err(|error| ProviderError::Http(error.to_string()))?;

    let value: Value = response
        .into_body()
        .read_json()
        .map_err(|error| ProviderError::Http(error.to_string()))?;

    let items = value
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| value.as_array())
        .ok_or_else(|| ProviderError::Http("catálogo sin array de modelos".to_string()))?;

    Ok(items.iter().filter_map(parse_model).collect())
}

fn parse_model(value: &Value) -> Option<ModelInfo> {
    let id = value.get("id")?.as_str()?.to_string();
    let canonical_id = value
        .get("canonical_id")
        .and_then(Value::as_str)
        .map(str::to_string);

    let api = value.get("api")?.as_object()?;
    let (api_name, api_body) = match api.get("chat-completions") {
        Some(chat) => ("chat-completions", chat),
        None => {
            let (name, body) = api.iter().next()?;
            (name.as_str(), body)
        }
    };

    let base_url = api_body
        .get("base_url")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_BASE_URL)
        .trim_end_matches('/')
        .to_string();

    Some(ModelInfo {
        id,
        canonical_id,
        api: api_name.to_string(),
        base_url,
        structured_output: value
            .pointer("/capabilities/structured_output")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        context: value.pointer("/limit/context").and_then(Value::as_u64),
        input_price: value.pointer("/cost/text/input/price").and_then(Value::as_f64),
        output_price: value.pointer("/cost/text/output/price").and_then(Value::as_f64),
    })
}

pub fn find_model(catalog: &[ModelInfo], id: &str) -> Result<ModelInfo, ProviderError> {
    catalog
        .iter()
        .find(|model| {
            model.id == id || model.canonical_id.as_deref() == Some(id)
        })
        .cloned()
        .ok_or_else(|| ProviderError::Missing(id.to_string()))
}

pub fn check_model(model: &ModelInfo) -> Result<(), ProviderError> {
    if model.api == "chat-completions" && !model.base_url.is_empty() {
        Ok(())
    } else {
        Err(ProviderError::Unsupported(model.id.clone()))
    }
}

pub fn live_completion(key: &str, model: &str) -> Result<LiveCheck, ProviderError> {
    let url = format!("{}/chat/completions", base_url().trim_end_matches('/'));
    let body = serde_json::json!({
        "model": model,
        "temperature": 0,
        "max_tokens": 16,
        "messages": [
            {"role": "user", "content": "Responde solo: ok"}
        ]
    });

    let response = agent()
        .post(&url)
        .header("Authorization", format!("Bearer {key}"))
        .send_json(body)
        .map_err(|error| ProviderError::Http(error.to_string()))?;

    let value: Value = response
        .into_body()
        .read_json()
        .map_err(|error| ProviderError::Http(error.to_string()))?;

    Ok(LiveCheck {
        text: value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string(),
        cost: value.pointer("/usage/cost").and_then(Value::as_f64),
        tokens_in: value.pointer("/usage/prompt_tokens").and_then(Value::as_u64),
        tokens_out: value
            .pointer("/usage/completion_tokens")
            .and_then(Value::as_u64),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_modelo_chat_completions() {
        let raw = serde_json::json!({
            "id": "deepseek-v4.1-flash",
            "canonical_id": "deepseek/deepseek-v4.1-flash-1017",
            "api": {
                "chat-completions": {
                    "base_url": "https://opencode.ai/inference/openai/v1"
                }
            },
            "capabilities": {"structured_output": true},
            "limit": {"context": 1000000},
            "cost": {"text": {"input": {"price": 0.12}, "output": {"price": 0.48}}}
        });

        let model = parse_model(&raw).expect("modelo");
        assert_eq!(model.id, "deepseek-v4.1-flash");
        assert_eq!(model.api, "chat-completions");
        assert!(model.structured_output);
        assert_eq!(model.context, Some(1_000_000));
        assert!(check_model(&model).is_ok());
    }

    #[test]
    fn rechaza_modelo_sin_chat_completions() {
        let raw = serde_json::json!({
            "id": "gpt-6",
            "api": {"responses": {"base_url": "https://opencode.ai/inference/openai/v1"}}
        });
        let model = parse_model(&raw).expect("modelo");
        assert!(check_model(&model).is_err());
    }
}
