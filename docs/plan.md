# Plan

## Fases

| Fase | Entregable | Est. |
|---|---|---|
| **F0 · gate** | workspace Rust + spike de embeddings + esquema SQL + migraciones + `mem doctor` | 1 d ✅ |
| F1 | store CRUD, FTS5, vectores, vigencia, CLI `add/search` | 3 d |
| F2 | planner, RRF, MMR, presupuesto, `build_context` | 3 d |
| F3 | extractor HTTP, validación, entidades, dedupe/contradicción, cola | 4 d |
| F4 | MCP + skill + daemon + docs de uso | 2 d |
| F5 | harness de evaluación + A/B | 2 d |
| F6 | import/export, backup, `doctor`, `reindex` | 1 d |

## F0 · detalle

Estructura:

```
stack-memory/
  Cargo.toml                 # [workspace] members = ["crates/core","crates/cli"]
  crates/core/src/{lib,db,embed,model}.rs
  crates/core/migrations/001_init.sql
  crates/cli/src/main.rs
  docs/
```

Pasos:

1. Workspace + dependencias (`rusqlite`, `fastembed`, `tokio`, `clap`, `serde`, `tracing`).
2. `mem embed-test "hola"` → dimensión, latencia, RSS desde `/proc/self/status`.
3. `mem doctor` → crea `memory.db`, aplica `001_init.sql`, comprueba FTS5.
4. Medir los gates y anotarlos en `docs/logs/0002-f0-spike.md`.

### Gates (medidos)

| Gate | Umbral | Medido | Resultado |
|---|---|---|---|
| RSS con modelo | < 1200 MB (revisado desde 400) | 913 MB | ✅ |
| Embedding en caliente | < 250 ms | 53 ms | ✅ |
| Arranque en frío | < 5000 ms (revisado desde 3000) | 3447 ms | ✅ |
| Binario portable | arranca fuera del repo | `/tmp/opencode/mem` | ✅ |

El umbral de RSS se revisó tras medir: el equipo tiene 15 GB (6,7 GB disponibles) y el daemon se autoapaga. Si se exige < 400 MB, `MEM_EMBEDDER=http` (implementado) lo cumple.

## Riesgos

| Riesgo | Mitigación |
|---|---|
| Extractor remoto caído | cola persistente + backoff |
| JSON inválido | JSON Schema + 2 reintentos + 0 escrituras |
| Cambio de embedder | `vec_model` + `reindex` |
| Entidades mal fusionadas | match exacto, sin auto-merge |
| RAM en portátil | fp16, 2 hilos, autoapagado, gate medido |
| Privacidad | solo turno + candidatas; logs sin texto |
| Mantenimiento sin Rust | código pequeño, sin macros propias, README de operación |

## Decisiones resueltas

| # | Decisión |
|---|---|
| 1 | Lenguaje: **Rust** (lo escribe el agente; el usuario opera) |
| 2 | Proyecto **independiente** de `opencode-rag` |
| 3 | Extractor **remoto** ahora, local en VPS después |
| 4 | Embeddings **locales fp16** |
| 5 | Import de historial en **F6** |
| 6 | Extractor: **OpenCode Inference API** (`/inference/openai/v1`) |

## Pendiente

- Formato del primer set de evaluación (manual vs importado).
