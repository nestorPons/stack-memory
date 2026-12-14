# stack-memory

Memoria personal **tipada** para agentes: hechos, eventos y reglas. Local-first, auditable y con ciclo de vida (`ADD/UPDATE/DELETE`).

> Estado: **F0 completado** (2026-12-10). Siguiente: F1 (store y CLI).
> Medidas del spike en [docs/logs/0003](docs/logs/0003-f0-implementacion.md).

## Qué es / qué no es

| Qué NO es | Qué SÍ es |
|---|---|
| RAG de documentos (eso es `opencode-rag`) | Memoria de hechos, eventos y reglas del usuario/agente |
| Un chatbot | Librería + CLI + servidor MCP |
| Un wrapper de vector DB | Extracción + ciclo de vida + recuperación con fusión |

## Flujo

```
consulta → planner → vector (ONNX) + FTS5 → RRF + recencia → MMR + presupuesto → bloque + citas
turno    → cola   → extractor HTTP         → validación → dedupe/contradicción → SQLite
```

## Piezas

| Pieza | Rol |
|---|---|
| `crates/core` | Dominio, SQLite, embeddings, recuperación, aprendizaje |
| `crates/cli` | `mem …` (operación y diagnóstico) |
| daemon | Proceso único con el modelo cargado; autoapagado por inactividad |
| MCP | `memory_search/get/add/update/forget/timeline/stats` |

## Stack

Rust · SQLite (WAL, FTS5) · `fastembed` (ONNX, fp16, 384d) · `rmcp` · `tokio` · `serde`
Extractor: OpenCode Inference API (`https://opencode.ai/inference/openai/v1`).

## Arranque

```bash
cargo build --release
./target/release/mem doctor            # rutas, esquema, FTS5, proveedor
./target/release/mem embed-test        # spike local (913 MB, 53 ms)
./target/release/mem embed-test --provider http   # requiere clave
cp .env.example .env                   # clave y overrides
```

`mem` se puede copiar fuera del repo: el binario no depende de `libonnxruntime`.

## Documentación

| Documento | Contenido |
|---|---|
| [docs/antecedentes.md](docs/antecedentes.md) | Qué se toma y qué se descarta de `quarqlabs/argus` |
| [docs/arquitectura.md](docs/arquitectura.md) | Componentes, traits, concurrencia, almacenamiento |
| [docs/modelo-datos.md](docs/modelo-datos.md) | Esquema SQL, invariantes, consultas |
| [docs/recuperacion.md](docs/recuperacion.md) | Planner, RRF, MMR, presupuesto, cobertura |
| [docs/aprendizaje.md](docs/aprendizaje.md) | Extractor, validación, dedupe, contradicción, cola |
| [docs/proveedores.md](docs/proveedores.md) | Extractor remoto y embedder local/HTTP |
| [docs/operacion.md](docs/operacion.md) | CLI, MCP, daemon, backup, diagnóstico |
| [docs/evaluacion.md](docs/evaluacion.md) | Set de preguntas, métricas, A/B |
| [docs/plan.md](docs/plan.md) | Fases F0-F6 y gates |
| [docs/decisiones.md](docs/decisiones.md) | ADRs |
| [docs/logs/](docs/logs/) | Registro de cambios de estado |

## Requisitos

- Linux x86_64 (portátil actual). Binario + `libonnxruntime.so`.
- Rust solo para compilar; el uso diario es el binario.
- Extractor: API compatible con OpenAI (`base_url`, `model`, `key`).

## Convenciones

- Documentación en español, esquemática (tablas > prosa).
- Un binario; sin servicios externos obligatorios.
- Todo cambio de estado se anota en `docs/logs/`.
