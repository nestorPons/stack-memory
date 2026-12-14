# Operación

## CLI `mem`

| Comando | Función |
|---|---|
| `mem add "…" --kind fact` | Alta manual |
| `mem search "…" [--budget N]` | Consulta y bloque resultante |
| `mem get <id>` | Memoria completa con fuente |
| `mem list [--kind] [--status]` | Listado |
| `mem timeline --from A --to B` | Eventos en orden |
| `mem forget <id>` | Borrado lógico (`deleted`) |
| `mem reindex` | Recalcula vectores con el embedder actual |
| `mem export --out mem.jsonl` | Export completo |
| `mem import mem.jsonl` | Import idempotente |
| `mem stats` | Conteos por tipo/estado |
| `mem doctor` | Diagnóstico |
| `mem provider-check [--model id] [--live]` | Valida modelo contra el catálogo de OpenCode |
| `mem version` | Versión, esquema y rutas |
| `mem embed-test "frase"` | Spike: dimensión, latencia, RSS (`--provider local\|http`) |
| `mem eval --set …` | Evaluación contra el set de preguntas |
| `mem daemon start\|stop\|status` | Ciclo de vida |

## MCP

| Tool | Entrada | Salida |
|---|---|---|
| `memory_search` | `query`, `budget?` | bloque + citas + cobertura |
| `memory_get` | `id` | memoria + fuente |
| `memory_add` | `kind`, `text`, campos | id |
| `memory_update` | `id`, cambios | id |
| `memory_forget` | `id` | ok |
| `memory_timeline` | `from`, `to`, `entity?` | eventos |
| `memory_stats` | — | conteos |

## Daemon

```
mem.sock (0600) ← proxy ligero ← cliente (MCP/CLI)
                     │
                     └── daemon (modelo ONNX, DB)
```

- Arranque perezoso en la primera llamada; mutex para no duplicar.
- Autoapagado tras `MEM_IDLE_SECONDS` (900 por defecto).
- `daemon.log` rota a 5 MB × 3.

## Backup

```bash
sqlite3 memory.db "VACUUM INTO '$HOME/backups/memory-$(date +%F).db'"
```

- Copia consistente en caliente.
- Restaurar: parar daemon, sustituir `memory.db`, arrancar.
- Export lógico (`mem export`) para migrar de máquina; conserva IDs y vigencias.

## Diagnóstico (`mem doctor`)

| Check | Falla si |
|---|---|
| Esquema | `user_version` ≠ esperado |
| FTS5 | `PRAGMA compile_options` sin `ENABLE_FTS5` |
| Vectores | longitud ≠ 384 o `vec_model` ≠ `state.embedder` |
| Órphanos | `memory_entities` sin memoria |
| Activos duplicados | >1 `fact` activo por `(entidad, propiedad)` |
| Cola | `failed` con `attempts ≥ 5` |
| Modelo | caché ausente o corrupta |
| Proveedor | `GET /inference/v1/models` o un `chat/completions` mínimo falla |
| Permisos | DB o socket con modo distinto de 0600 |

## Troubleshooting

| Síntoma | Causa probable | Acción |
|---|---|---|
| Búsqueda devuelve vacío | `vec_model` distinto tras cambiar embedder | `mem reindex` |
| Respuestas con datos viejos | hecho no cerrado (`valid_to`) | revisar historial del `(subject, property)` |
| Duplicados | extracción sin `target_id` | revisar `extraction_log` |
| Cola creciendo | extractor caído o clave inválida | `mem doctor`, revisar `last_error` |
| RAM alta | modelo fp32 o varias instancias | `MEM_EMBEDDER=http` o `fp16`; comprobar daemon único |
| Latencia alta | planner remoto lento | bajar probes o usar fallback heurístico |

## Retención

| Dato | Política |
|---|---|
| Texto del turno | se borra tras procesar (`MEM_KEEP_RAW_DAYS=0`) |
| `evidence` | cita corta, se conserva |
| `extraction_log` | 30 días (configurable) |
| `turns` | solo hash y metadatos |
| Backups | 7 diarios + 4 semanales |
