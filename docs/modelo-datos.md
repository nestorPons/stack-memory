# Modelo de datos

SQLite único, WAL, sin ORM. `memory.db` es la fuente de verdad.

## Esquema

```sql
PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
PRAGMA foreign_keys=ON;

CREATE TABLE memory (
  id            TEXT PRIMARY KEY,
  kind          TEXT NOT NULL CHECK (kind IN ('fact','event','rule')),
  text          TEXT NOT NULL,
  hash          TEXT NOT NULL,
  entities_json TEXT NOT NULL DEFAULT '[]',
  tags          TEXT NOT NULL DEFAULT '',
  scope         TEXT NOT NULL DEFAULT 'global',
  valid_from    TEXT,
  valid_to      TEXT,
  occurred_at   TEXT,
  occurred_end  TEXT,
  reported_at   TEXT,
  recorded_at   TEXT NOT NULL,
  updated_at    TEXT NOT NULL,
  status        TEXT NOT NULL DEFAULT 'active'
                CHECK (status IN ('active','superseded','deleted')),
  confidence    REAL NOT NULL DEFAULT 1.0,
  source_json   TEXT NOT NULL DEFAULT '{}',
  evidence      TEXT NOT NULL DEFAULT '',
  vec           BLOB,
  vec_model     TEXT,
  tokens        INTEGER
);
CREATE INDEX idx_memory_kind      ON memory(kind, status);
CREATE INDEX idx_memory_valid     ON memory(valid_from, valid_to);
CREATE INDEX idx_memory_recorded  ON memory(recorded_at);

CREATE TABLE entities (
  id           TEXT PRIMARY KEY,
  canonical    TEXT NOT NULL UNIQUE,
  type         TEXT NOT NULL,             -- person|place|org|item|topic
  aliases_json TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE memory_entities (
  memory_id TEXT NOT NULL REFERENCES memory(id) ON DELETE CASCADE,
  entity_id TEXT NOT NULL REFERENCES entities(id),
  role      TEXT NOT NULL DEFAULT 'subject',
  PRIMARY KEY (memory_id, entity_id, role)
);
CREATE INDEX idx_me_entity ON memory_entities(entity_id);

CREATE TABLE memory_links (
  from_id TEXT NOT NULL REFERENCES memory(id) ON DELETE CASCADE,
  to_id   TEXT NOT NULL REFERENCES memory(id) ON DELETE CASCADE,
  rel     TEXT NOT NULL CHECK (rel IN ('supersedes','contradicts','part_of')),
  PRIMARY KEY (from_id, to_id, rel)
);

CREATE TABLE turns (
  id          TEXT PRIMARY KEY,
  source      TEXT NOT NULL,              -- opencode|telegram|cli|import
  session     TEXT,
  occurred_at TEXT NOT NULL,
  hash        TEXT NOT NULL UNIQUE,
  status      TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE extraction_queue (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  turn_id     TEXT NOT NULL REFERENCES turns(id),
  payload     TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'pending',  -- pending|running|done|failed
  attempts    INTEGER NOT NULL DEFAULT 0,
  next_at     TEXT,
  last_error  TEXT
);

CREATE TABLE extraction_log (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  turn_id     TEXT NOT NULL,
  provider    TEXT NOT NULL,
  model       TEXT NOT NULL,
  actions_json TEXT NOT NULL,
  tokens_in   INTEGER, tokens_out INTEGER,
  latency_ms  INTEGER,
  created_at  TEXT NOT NULL
);

CREATE TABLE state (key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE VIRTUAL TABLE memory_fts USING fts5(
  text, entities, tags, memory_id UNINDEXED,
  tokenize='unicode61 remove_diacritics 2'
);
```

La FTS se sincroniza **en la misma transacción** que la escritura (insert/update/delete). Sin triggers.

## Invariantes

| Regla | Comprobación |
|---|---|
| `kind` ∈ `fact/event/rule` | `CHECK` |
| `fact` tiene `valid_from` | validación en código |
| Solo un `fact` activo por `(entidad, propiedad)` | código; el histórico va `superseded` |
| `event` tiene `occurred_at` **o** `reported_at` | validación en código |
| `rule` con `scope` y `tags` | validación en código |
| `vec` mide 384 y `vec_model` = `state.embedder` | validación + `reindex` |
| `status=deleted` no se sirve | filtro en toda consulta |

## Formato de fila

| Campo | Ejemplo |
|---|---|
| `kind` | `event` |
| `text` | `Recibió un candelabro de cristal de su tía el 4 de marzo de 2023.` |
| `occurred_at` | `2023-03-04` |
| `reported_at` | `2023-03-05` |
| `entities_json` | `[{"name":"tía","type":"person","role":"source"}]` |
| `source_json` | `{"channel":"opencode","session":"ses_…","turn":"turn_…"}` |
| `evidence` | cita literal del turno |
| `vec_model` | `fastembed:paraphrase-multilingual-MiniLM-L12-v2:fp16` |

## Consultas clave

```sql
-- hechos vigentes en una fecha
SELECT * FROM memory
WHERE kind='fact' AND status='active'
  AND valid_from <= :t AND (valid_to IS NULL OR :t < valid_to);

-- timeline
SELECT * FROM memory
WHERE kind='event' AND status='active'
  AND occurred_at BETWEEN :from AND :to
ORDER BY occurred_at;

-- historial de una propiedad
SELECT text, valid_from, valid_to FROM memory
WHERE kind='fact' AND status IN ('active','superseded')
  AND json_extract(entities_json,'$[0].name') = :ent
ORDER BY valid_from;
```

## Migraciones

- `PRAGMA user_version` + carpeta `migrations/001_init.sql`, `002_…`.
- Migración aplicada en transacción; si falla, rollback y `doctor` lo reporta.
- Cambiar de embedder no migra vectores: marca `state.embedder` y obliga a `mem reindex`.
