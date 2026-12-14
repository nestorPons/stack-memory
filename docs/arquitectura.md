# Arquitectura

## Vista general

```
┌──────────────┐   ┌──────────────┐   ┌──────────────┐
│ OpenCode/MCP │   │ CLI `mem`    │   │ scripts      │
└──────┬───────┘   └──────┬───────┘   └──────┬───────┘
       └──────────────┬───┴──────────────────┘
                      ▼
              ┌───────────────┐
              │ daemon        │  modelo ONNX cargado una vez
              │  · consulta   │  autoapagado por inactividad
              │  · aprendizaje│
              └──────┬────────┘
                     ▼
              ┌───────────────┐
              │ SQLite (WAL)  │  memory + FTS5 + entidades
              └───────────────┘
```

## Componentes

| Componente | Responsabilidad | No hace |
|---|---|---|
| `core::db` | Esquema, migraciones, transacciones | Lógica de ranking |
| `core::model` | `Kind`, `Memory`, acciones, validación | Red |
| `core::embed` | `trait Embedder` (local ONNX / HTTP) | Persistencia |
| `core::retrieve` | Planner, candidatos, RRF, MMR, presupuesto | Escritura |
| `core::learn` | Extractor, dedupe, contradicción, entidades | Ranking |
| `cli` | Operación y diagnóstico | Lógica de dominio |
| `daemon` | Ciclo de vida del proceso y del modelo | Reglas de negocio |

## Interfaces

```rust
trait Embedder {
    fn id(&self) -> &str;                 // "fastembed:miniLM-L12:fp16"
    fn dim(&self) -> usize;               // 384
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>>;
}

trait Extractor {
    fn extract(&self, turn: &Turn, ctx: &[Memory]) -> Result<Actions>;
}

fn build_context(db: &Db, embed: &dyn Embedder, q: &Query, budget: usize)
    -> Result<Context>;   // Context { block, citations, coverage }
```

## Concurrencia

| Regla | Implementación |
|---|---|
| Un solo escritor | Actor con canal `mpsc`; el resto lee |
| Lecturas concurrentes | WAL + pool de conexiones de solo lectura |
| Aprendizaje fuera del camino de respuesta | Cola persistente + 1 worker |
| Modelo ONNX | Mutex; `intra_threads=2` en portátil |
| Autoapagado | Sin uso durante `MEM_IDLE_SECONDS` → descarga modelo y sale |

## Almacenamiento

```
~/.local/share/stack-memory/
  memory.db            # SQLite (fuente de verdad)
  models/              # caché ONNX (no se versiona)
  mem.sock             # socket del daemon (0600)
  daemon.log
~/.config/stack-memory/
  config.toml          # proveedores, presupuesto, rutas
```

## Flujo de consulta

1. El cliente llama `build_context` (librería, MCP o CLI).
2. Planner → probes, entidades, ventana temporal, modo.
3. Candidatos vector + FTS5 + entidad.
4. RRF + recencia → MMR + presupuesto.
5. Devuelve bloque, citas y cobertura. El agente decide responder o decir "no consta".

## Flujo de aprendizaje

1. El turno se encola (`extraction_queue`) con hash e idempotencia.
2. El worker recupera contexto candidato (solo lo necesario para `UPDATE/DELETE`).
3. Una llamada al extractor → acciones JSON.
4. Validación por tipo → resolución de entidades → dedupe/contradicción.
5. Transacción única; se registra en `extraction_log`.

## Principios

- Retrieval amplio, razonamiento estrecho.
- Cada memoria tiene tipo, vigencia y fuente.
- Si falta evidencia, se dice; no se rellena.
- El contexto se adapta al presupuesto, nunca al revés.
