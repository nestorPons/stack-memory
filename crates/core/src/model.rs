//! Dominio de stack-memory: tipos cerrados, sin dependencias de red.

use serde::{Deserialize, Serialize};

/// Las tres capas del sistema. No hay más: lo que no encaja, no se guarda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Fact,
    Event,
    Rule,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Fact => "fact",
            Kind::Event => "event",
            Kind::Rule => "rule",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "fact" | "hecho" => Some(Kind::Fact),
            "event" | "evento" => Some(Kind::Event),
            "rule" | "regla" => Some(Kind::Rule),
            _ => None,
        }
    }
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Memoria mínima para F0. Los campos de recuperación llegan en F1.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub kind: Kind,
    pub text: String,
    pub recorded_at: String,
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_roundtrip() {
        for kind in [Kind::Fact, Kind::Event, Kind::Rule] {
            assert_eq!(Kind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(Kind::parse("otra"), None);
    }
}
