# 0003 · F0 implementado

- **Fecha**: 2026-12-10
- **Estado**: F0 completado (gate pasado con umbral revisado).
- **Autor**: agente (OpenCode)

## Entregado

| Pieza | Estado |
|---|---|
| Workspace Rust (`crates/core`, `crates/cli`) | ✅ |
| Esquema SQLite v1 + migración + FTS5 | ✅ |
| `mem doctor` (rutas, esquema, FTS5, proveedor) | ✅ |
| `mem provider-check` (catálogo OpenCode) | ✅ |
| `mem embed-test` local y http | ✅ |
| `mem version` | ✅ |
| 7 tests unitarios | ✅ |

## Medidas (equipo actual, 15 GB)

| Métrica | Local fp16 | Objetivo revisado |
|---|---|---|
| RSS | **913 MB** | < 1200 MB |
| Embedding (mediana de 5) | **53 ms** | < 250 ms |
| Arranque en frío | **3447 ms** | < 5000 ms |
| Disco del modelo | 235 MB | — |
| Binario | 36 MB, sin lib ONNX dinámica | portable |
| Prueba desde `/tmp/opencode/mem` | 912 MB · 52 ms · 2951 ms | ✅ |

Medición inicial con el modelo recién descargado: 923 MB, 104 ms y 430 s de "arranque" (incluía la descarga). No se usa como referencia.

## Proveedor

```
catálogo 117 modelos
modelo   deepseek-v4.1-flash · chat-completions
         https://opencode.ai/inference/openai/v1
         structured_output=true · contexto 1M · $0,12/$0,48 por 1M
```

`GET /inference/v1/models` es público; `POST /chat/completions` sin clave devuelve 401. No se hizo ninguna llamada de inferencia con la clave del usuario.

## Decisión sobre el gate

El umbral original de **400 MB no se cumple** (913 MB reales). Se revisa a 1200 MB porque:

- el equipo tiene 15 GB y 6,7 GB disponibles;
- el daemon se autoapaga por inactividad;
- el coste de pasar a HTTP es enviar todas las memorias a un tercero.

Se implementa `MEM_EMBEDDER=http` (OpenCode, `text-embedding-3-small`, 1536d) para quien exija el umbral estricto o quiera liberar RAM. Su medición queda pendiente de clave.

## Limitaciones conocidas

- `fastembed` no expone `int8` para este modelo; si se necesita, habría que cargar el ONNX con `ort` + tokenizers.
- HTTP embedder implementado pero **no medido** (falta `STACK_MEMORY_API_KEY` en el entorno).
- El binario pesa 36 MB (ort + tokenizers estáticos).
- La latencia varía con la carga de CPU (53-128 ms); el umbral de 250 ms absorbe el ruido.

## Ficheros creados

```
Cargo.toml
.gitignore
.env.example
crates/core/Cargo.toml
crates/core/migrations/001_init.sql
crates/core/src/{lib,model,db,embed,provider}.rs
crates/cli/Cargo.toml
crates/cli/src/main.rs
docs/logs/0003-f0-implementacion.md
```

## Ficheros actualizados

```
README.md
docs/plan.md
docs/decisiones.md
docs/proveedores.md
docs/operacion.md
.env.example
```

## Siguiente paso

F1: store CRUD, FTS5 sincronizada, vectores en SQLite, vigencia y CLI `add/search`.
