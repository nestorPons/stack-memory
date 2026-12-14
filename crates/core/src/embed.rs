//! Embeddings. El trait es lo único que conoce el resto del sistema.
//!
//! Dos implementaciones: `FastEmbedder` (ONNX local) y `HttpEmbedder`
//! (OpenCode Inference, compatible con OpenAI).

use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};
use serde_json::Value;
use std::time::Duration;
use thiserror::Error;

pub const DIM: usize = 384;
pub const DEFAULT_HTTP_MODEL: &str = "text-embedding-3-small";
pub const DEFAULT_HTTP_DIM: usize = 1536;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quant {
    Fp16,
    Fp32,
}

impl Quant {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "fp16" | "q" | "half" => Some(Quant::Fp16),
            "fp32" | "full" => Some(Quant::Fp32),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Quant::Fp16 => "fp16",
            Quant::Fp32 => "fp32",
        }
    }
}

#[derive(Debug, Error)]
pub enum EmbedError {
    #[error("modelo: {0}")]
    Model(String),
    #[error("http: {0}")]
    Http(String),
    #[error("config: {0}")]
    Config(String),
}

pub trait Embedder {
    /// Identificador estable que se guarda en `vec_model`.
    fn id(&self) -> &str;
    fn dim(&self) -> usize;
    fn embed(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbedError>;
}

/// Construye el embedder según `MEM_EMBEDDER` (`local` por defecto).
pub fn from_env() -> Result<Box<dyn Embedder>, EmbedError> {
    let kind = std::env::var("MEM_EMBEDDER").unwrap_or_else(|_| "local".to_string());
    match kind.trim().to_ascii_lowercase().as_str() {
        "http" => Ok(Box::new(HttpEmbedder::from_env()?)),
        "local" => {
            let quant = std::env::var("MEM_EMBED_QUANT")
                .ok()
                .and_then(|value| Quant::parse(&value))
                .unwrap_or(Quant::Fp16);
            Ok(Box::new(FastEmbedder::new(quant)?))
        }
        other => Err(EmbedError::Config(format!(
            "MEM_EMBEDDER desconocido: {other} (local | http)"
        ))),
    }
}

fn normalize(vector: Vec<f32>) -> Vec<f32> {
    let norm = vector
        .iter()
        .map(|value| value * value)
        .sum::<f32>()
        .sqrt();
    if norm > 0.0 {
        vector.into_iter().map(|value| value / norm).collect()
    } else {
        vector
    }
}

pub struct FastEmbedder {
    model: TextEmbedding,
    id: String,
    dim: usize,
}

impl FastEmbedder {
    pub fn new(quant: Quant) -> Result<Self, EmbedError> {
        let (model, label) = match quant {
            Quant::Fp16 => (EmbeddingModel::ParaphraseMLMiniLML12V2Q, "fp16"),
            Quant::Fp32 => (EmbeddingModel::ParaphraseMLMiniLML12V2, "fp32"),
        };

        let options = TextInitOptions::new(model)
            .with_show_download_progress(true)
            .with_intra_threads(2);

        let model =
            TextEmbedding::try_new(options).map_err(|error| EmbedError::Model(error.to_string()))?;

        Ok(Self {
            model,
            id: format!("fastembed:paraphrase-multilingual-MiniLM-L12-v2:{label}"),
            dim: DIM,
        })
    }
}

impl Embedder for FastEmbedder {
    fn id(&self) -> &str {
        &self.id
    }

    fn dim(&self) -> usize {
        self.dim
    }

    fn embed(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbedError> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let vectors = self
            .model
            .embed(texts, Some(8))
            .map_err(|error| EmbedError::Model(error.to_string()))?;

        Ok(vectors.into_iter().map(normalize).collect())
    }
}

pub struct HttpEmbedder {
    id: String,
    dim: usize,
    model: String,
    base_url: String,
    key: String,
}

impl HttpEmbedder {
    pub fn from_env() -> Result<Self, EmbedError> {
        let key = crate::provider::api_key()
            .ok_or_else(|| EmbedError::Config("sin STACK_MEMORY_API_KEY".to_string()))?;

        let base_url = std::env::var("MEM_EMBED_BASE_URL")
            .unwrap_or_else(|_| crate::provider::base_url())
            .trim_end_matches('/')
            .to_string();

        let model = std::env::var("MEM_EMBED_MODEL")
            .unwrap_or_else(|_| DEFAULT_HTTP_MODEL.to_string());

        let dim = std::env::var("MEM_EMBED_DIM")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_HTTP_DIM);

        Ok(Self {
            id: format!("opencode:{model}:{dim}"),
            dim,
            model,
            base_url,
            key,
        })
    }
}

impl Embedder for HttpEmbedder {
    fn id(&self) -> &str {
        &self.id
    }

    fn dim(&self) -> usize {
        self.dim
    }

    fn embed(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbedError> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let body = serde_json::json!({
            "model": self.model,
            "input": texts,
        });

        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .build();
        let agent: ureq::Agent = config.into();

        let response = agent
            .post(&format!("{}/embeddings", self.base_url))
            .header("Authorization", format!("Bearer {}", self.key))
            .send_json(body)
            .map_err(|error| EmbedError::Http(error.to_string()))?;

        let value: Value = response
            .into_body()
            .read_json()
            .map_err(|error| EmbedError::Http(error.to_string()))?;

        let data = value
            .get("data")
            .and_then(Value::as_array)
            .ok_or_else(|| EmbedError::Http("respuesta sin data".to_string()))?;

        let mut items: Vec<(usize, Vec<f32>)> = Vec::with_capacity(data.len());
        for item in data {
            let index = item.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
            let vector = item
                .get("embedding")
                .and_then(Value::as_array)
                .ok_or_else(|| EmbedError::Http("embedding ausente".to_string()))?;

            let vector: Vec<f32> = vector
                .iter()
                .filter_map(Value::as_f64)
                .map(|value| value as f32)
                .collect();

            if vector.len() != self.dim {
                return Err(EmbedError::Config(format!(
                    "dimensión {} != {}",
                    vector.len(),
                    self.dim
                )));
            }
            items.push((index, vector));
        }

        items.sort_by_key(|(index, _)| *index);

        if items.len() != texts.len() {
            return Err(EmbedError::Http(format!(
                "esperaba {} vectores, llegaron {}",
                texts.len(),
                items.len()
            )));
        }

        Ok(items.into_iter().map(|(_, vector)| normalize(vector)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quant_parse() {
        assert_eq!(Quant::parse("fp16"), Some(Quant::Fp16));
        assert_eq!(Quant::parse("FP32"), Some(Quant::Fp32));
        assert_eq!(Quant::parse("int8"), None);
    }

    #[test]
    fn normaliza_vectores() {
        let vector = normalize(vec![3.0, 4.0]);
        assert!((vector[0] - 0.6).abs() < 1e-6);
        assert!((vector[1] - 0.8).abs() < 1e-6);
    }
}
