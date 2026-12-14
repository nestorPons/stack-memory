//! SQLite: esquema, migraciones y comprobaciones de salud.

use rusqlite::Connection;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const SCHEMA_VERSION: i32 = 1;
const INIT_SQL: &str = include_str!("../migrations/001_init.sql");

#[derive(Debug, Error)]
pub enum DbError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("esquema: {0}")]
    Schema(String),
}

pub type Result<T> = std::result::Result<T, DbError>;

#[derive(Debug, Clone, Default)]
pub struct Counts {
    pub facts: i64,
    pub events: i64,
    pub rules: i64,
    pub active: i64,
}

pub struct Db {
    conn: Connection,
    path: PathBuf,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&path)?;
        Self::configure(&conn)?;
        let db = Self { conn, path };
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::configure(&conn)?;
        let db = Self {
            conn,
            path: PathBuf::from(":memory:"),
        };
        db.migrate()?;
        Ok(db)
    }

    fn configure(conn: &Connection) -> Result<()> {
        // En memoria WAL no aplica; el error se ignora a propósito.
        let _ = conn.pragma_update(None, "journal_mode", "WAL");
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(())
    }

    fn migrate(&self) -> Result<()> {
        let version: i32 = self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;

        if version == 0 {
            self.conn.execute_batch(INIT_SQL)?;
            self.conn
                .pragma_update(None, "user_version", SCHEMA_VERSION)?;
        } else if version != SCHEMA_VERSION {
            return Err(DbError::Schema(format!(
                "versión {version}, esperada {SCHEMA_VERSION}"
            )));
        }
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn schema_version(&self) -> Result<i32> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }

    /// FTS5 viene compilado en `rusqlite/bundled`; se comprueba de verdad creando
    /// una tabla temporal, que es más fiable que leer `compile_options`.
    pub fn fts5_enabled(&self) -> bool {
        self.conn
            .execute_batch("CREATE VIRTUAL TABLE temp._fts_probe USING fts5(x); DROP TABLE temp._fts_probe;")
            .is_ok()
    }

    pub fn counts(&self) -> Result<Counts> {
        let mut counts = Counts::default();
        let mut stmt = self.conn.prepare(
            "SELECT kind, COUNT(*) FROM memory WHERE status != 'deleted' GROUP BY kind",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))?;

        for row in rows {
            let (kind, total) = row?;
            match kind.as_str() {
                "fact" => counts.facts = total,
                "event" => counts.events = total,
                "rule" => counts.rules = total,
                _ => {}
            }
        }

        counts.active = self.conn.query_row(
            "SELECT COUNT(*) FROM memory WHERE status = 'active'",
            [],
            |row| row.get(0),
        )?;
        Ok(counts)
    }

    pub fn table_exists(&self, name: &str) -> Result<bool> {
        let total: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = ?1",
            [name],
            |row| row.get(0),
        )?;
        Ok(total > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migra_y_expone_esquema() {
        let db = Db::open_in_memory().expect("db");
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
        assert!(db.fts5_enabled());
        for table in ["memory", "entities", "memory_entities", "memory_links", "turns"] {
            assert!(db.table_exists(table).unwrap(), "falta {table}");
        }
    }

    #[test]
    fn counts_vacio() {
        let db = Db::open_in_memory().unwrap();
        let counts = db.counts().unwrap();
        assert_eq!(counts.facts + counts.events + counts.rules, 0);
    }
}
