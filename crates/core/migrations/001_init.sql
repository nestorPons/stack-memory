PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
PRAGMA foreign_keys=ON;

CREATE TABLE IF NOT EXISTS memory (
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
CREATE INDEX IF NOT EXISTS idx_memory_kind      ON memory(kind, status);
CREATE INDEX IF NOT EXISTS idx_memory_valid     ON memory(valid_from, valid_to);
CREATE INDEX IF NOT EXISTS idx_memory_recorded  ON memory(recorded_at);

CREATE TABLE IF NOT EXISTS entities (
  id           TEXT PRIMARY KEY,
  canonical    TEXT NOT NULL UNIQUE,
  type         TEXT NOT NULL,
  aliases_json TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE IF NOT EXISTS memory_entities (
  memory_id TEXT NOT NULL REFERENCES memory(id) ON DELETE CASCADE,
  entity_id TEXT NOT NULL REFERENCES entities(id),
  role      TEXT NOT NULL DEFAULT 'subject',
  PRIMARY KEY (memory_id, entity_id, role)
);
CREATE INDEX IF NOT EXISTS idx_me_entity ON memory_entities(entity_id);

CREATE TABLE IF NOT EXISTS memory_links (
  from_id TEXT NOT NULL REFERENCES memory(id) ON DELETE CASCADE,
  to_id   TEXT NOT NULL REFERENCES memory(id) ON DELETE CASCADE,
  rel     TEXT NOT NULL CHECK (rel IN ('supersedes','contradicts','part_of')),
  PRIMARY KEY (from_id, to_id, rel)
);

CREATE TABLE IF NOT EXISTS turns (
  id          TEXT PRIMARY KEY,
  source      TEXT NOT NULL,
  session     TEXT,
  occurred_at TEXT NOT NULL,
  hash        TEXT NOT NULL UNIQUE,
  status      TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE IF NOT EXISTS extraction_queue (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  turn_id     TEXT NOT NULL REFERENCES turns(id),
  payload     TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'pending',
  attempts    INTEGER NOT NULL DEFAULT 0,
  next_at     TEXT,
  last_error  TEXT
);
CREATE INDEX IF NOT EXISTS idx_queue_status ON extraction_queue(status, next_at);

CREATE TABLE IF NOT EXISTS extraction_log (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  turn_id      TEXT NOT NULL,
  provider     TEXT NOT NULL,
  model        TEXT NOT NULL,
  actions_json TEXT NOT NULL,
  tokens_in    INTEGER,
  tokens_out   INTEGER,
  latency_ms   INTEGER,
  created_at   TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS state (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(
  text, entities, tags, memory_id UNINDEXED,
  tokenize='unicode61 remove_diacritics 2'
);
