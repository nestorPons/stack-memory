//! stack-memory · núcleo
//!
//! F0: dominio, SQLite y embeddings. La recuperación y el aprendizaje llegan en F1/F2.

pub mod db;
pub mod embed;
pub mod model;
pub mod provider;

use std::path::PathBuf;

/// Raíz de datos. `STACK_MEMORY_HOME` manda; si no, XDG.
pub fn data_dir() -> PathBuf {
    if let Ok(value) = std::env::var("STACK_MEMORY_HOME") {
        return PathBuf::from(value);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/share/stack-memory")
}

/// Ruta de la base. `STACK_MEMORY_DB` permite tests y pruebas aisladas.
pub fn db_path() -> PathBuf {
    if let Ok(value) = std::env::var("STACK_MEMORY_DB") {
        return PathBuf::from(value);
    }
    data_dir().join("memory.db")
}
