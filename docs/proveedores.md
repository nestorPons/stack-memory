# Proveedores

Dos interfaces sustituibles: `Extractor` y `Embedder`. El dominio no conoce al proveedor.

## Configuración

`~/.config/stack-memory/config.toml`

> F0 lee **solo variables de entorno**. El TOML es el objetivo de F1; hasta entonces, usa `.env`.

```toml
[extractor]
kind    = "opencode"
base_url = "https://opencode.ai/inference/openai/v1"
model   = "deepseek-v4.1-flash"
api_key_env = "STACK_MEMORY_API_KEY"
timeout_s = 30
retries = 2

[embedder]
kind  = "local"          # local | http
model = "paraphrase-multilingual-MiniLM-L12-v2"
quant = "fp16"           # fp16 | fp32
threads = 2

[retrieval]
budget_tokens = 1200
rrf_k = 60
w_vector = 1.0
w_fts = 0.8
recency_weight = 0.15
recency_halflife_days = 180
mmr_lambda = 0.7

[daemon]
idle_seconds = 900
```

## Variables de entorno

| Variable | Uso |
|---|---|
| `STACK_MEMORY_HOME` | Raíz de datos (def. `~/.local/share/stack-memory`) |
| `STACK_MEMORY_API_KEY` | Clave del extractor (nunca en el TOML) |
| `MEM_EXTRACT_BASE_URL` / `MEM_EXTRACT_MODEL` | Override del extractor |
| `MEM_EMBEDDER` | `local` o `http` |
| `MEM_EMBED_BASE_URL` | Endpoint si `http` |
| `MEM_BUDGET_TOKENS` | Presupuesto de contexto |
| `MEM_IDLE_SECONDS` | Autoapagado del daemon |
| `MEM_LOG_TEXT` | `1` para incluir texto en logs (def. 0) |

## Extractor (remoto)

Contrato: `POST {base_url}/chat/completions` compatible con OpenAI.

```json
{
  "model": "deepseek-v4.1-flash",
  "temperature": 0,
  "messages": [
    {"role": "system", "content": "<prompt de extracción>"},
    {"role": "user", "content": "<turno + candidatas>"}
  ],
  "response_format": {"type": "json_schema", "json_schema": {"name": "actions", "strict": true, "schema": { }}},
  "max_tokens": 1200
}
```

| Aspecto | Regla |
|---|---|
| Timeout | 30 s |
| Reintentos | 2 con backoff 2 s / 8 s |
| `json_schema` no soportado | fallback a `json_object` + validación estricta |
| Respuesta inválida | 2 reintentos con el error en el mensaje; si falla, 0 escrituras |
| Modelo | configurable; recomendado uno barato y con buen JSON |

Coste orientativo: 2-4k tokens de entrada + 300-600 de salida por turno → fracción de céntimo con un modelo flash. Cada respuesta devuelve `usage.cost`, que se guarda en `extraction_log`.

## OpenCode Inference API (por defecto)

`kind = "opencode"`. Es la Console de OpenCode: APIs compatibles con OpenAI, Anthropic y Gemini bajo una sola clave.

| Endpoint | Uso |
|---|---|
| `POST /inference/openai/v1/chat/completions` | Extracción y planner |
| `GET /inference/v1/models` | Catálogo + familia de API por modelo |
| `POST /inference/openai/v1/embeddings` | Embeddings remotos (opcional) |
| `POST /inference/v1/batches` | Ingesta masiva (F6) con descuento |

Autenticación: `Authorization: Bearer oc_sk_…`

- Clave personal: Console → **Account → Personal API keys** (se muestra una sola vez).
- Con suscripción **Go**, la clave guardada en `opencode auth list` ("OpenCode Go") sirve para clientes externos.
- Modelos gratuitos: solo dentro de OpenCode; desde fuera dan `403`. Usar Go o pago.

Modelos servidos por **Chat Completions** (un solo cliente, sin adaptadores):

| Modelo | Papel |
|---|---|
| `deepseek-v4.1-flash` | Extracción (defecto) |
| `glm-5.3-flash` | Alternativa barata |
| `glm-5.3` | Escalada si el JSON falla |
| `kimi-k3` | Alternativa de mayor contexto |

Otros modelos usan otras familias: GPT → `/responses`; Claude y Qwen → `/anthropic/v1/messages`. No se mezclan en v1.

Reglas del proveedor:

| Aspecto | Regla |
|---|---|
| `response_format` | `json_schema` no está garantizado en modelos abiertos → `json_object` → JSON en texto + parser |
| Coste | `usage.cost` + `usage.opencode.billing_source` (`go`, `balance`, `free`) en `extraction_log` |
| Límites | los del plan Go o el balance de Console; `mem stats` muestra gasto acumulado |
| Modelo caído | reintentos de la cola; sin cambio de modelo automático en v1 |

`mem doctor` verifica el proveedor con `GET /inference/v1/models` y un `chat/completions` mínimo.

Comprobado el 2026-12-10:

| Prueba | Resultado |
|---|---|
| `GET /inference/v1/models` sin clave | `200`, 117 modelos |
| `POST /chat/completions` sin clave | `401` |
| Cada modelo del catálogo | declara familia (`chat-completions`, `embeddings`…) y `base_url` |
| `deepseek-v4.1-flash`, `glm-5.3`, `glm-5.3-flash`, `minimax-m3` | familia `chat-completions` |
| `kimi-k3` | `chat-completions` + tools estrictas |

**Plan Go / Go Plus**: vale cualquier modelo del catálogo cuya familia sea `chat-completions` y esté incluido en el plan. `mem provider-check --model <id>` lo valida contra la lista pública y, con `--live`, contra tu clave. `doctor` muestra `structured_output` de cada modelo: `deepseek-v4.1-flash` lo declara `true`.

Regla de `doctor`: leer el catálogo, exigir familia `chat-completions` y usar el `base_url` que declara el propio modelo (hoy coincide con `…/openai/v1`).

Embeddings remotos (opcional): mismo `base_url`, `POST /embeddings`, `model = "text-embedding-3-small"` (1536d) y `mem reindex`. Por defecto se mantiene el embedder local fp16: menos latencia y sin red por consulta.

## Embedder local

| Aspecto | Valor |
|---|---|
| Modelo | `paraphrase-multilingual-MiniLM-L12-v2` (384d) |
| Variante | `fp16` por defecto (`ParaphraseMLMiniLML12V2Q`); `fp32` como fallback |
| Límite | `fastembed` no expone `int8` para este modelo: solo `Q` (fp16) y fp32 |
| Medido (portátil) | 235 MB disco · **913 MB RSS** · 53 ms/frase · 3,4 s arranque |
| Caché | `~/.local/share/stack-memory/models` (no se versiona) |
| Hilos | `threads = 2` en portátil |
| Identificador | `fastembed:paraphrase-multilingual-MiniLM-L12-v2:fp16` |

Cambiar de variante cambia los vectores: se actualiza `state.embedder` y `mem reindex` recalcula todo. Nunca se mezclan.

## Embedder HTTP

Contrato compatible con OpenAI: `POST {base_url}/embeddings`.

```http
POST https://opencode.ai/inference/openai/v1/embeddings
{"model": "text-embedding-3-small", "input": ["...", "..."]}
→ {"data": [{"index": 0, "embedding": [...]}, ...], "usage": {...}}
```

| Variable | Valor |
|---|---|
| `MEM_EMBEDDER` | `http` |
| `MEM_EMBED_BASE_URL` | `https://opencode.ai/inference/openai/v1` (defecto) |
| `MEM_EMBED_MODEL` | `text-embedding-3-small` |
| `MEM_EMBED_DIM` | `1536` |

- Autenticación: la misma `STACK_MEMORY_API_KEY`.
- Ventaja: el portátil no carga el modelo (RSS ~40 MB).
- Coste: ~$0,02 por millón de tokens; una consulta de 5 probes son unos pocos tokens.
- Cambiar de proveedor cambia la dimensión y los vectores: `mem reindex` obligatorio.
- El identificador (`opencode:<modelo>:<dim>`) se guarda en `vec_model`; si no coincide, se rechaza la escritura.

## Cambio a VPS

1. Montar el servicio (Ollama, llama.cpp o el propio `stack-memory` en modo embedder).
2. `MEM_EMBEDDER=http` + `MEM_EMBED_BASE_URL=https://…`.
3. `mem reindex` si cambia el modelo.
4. El extractor puede seguir remoto o apuntar al VPS; mismo contrato.

## Matriz de decisión

| Prioridad | Extractor | Embedder |
|---|---|---|
| Equilibrio (equipo de 15 GB) | remoto | local fp16 (913 MB, medido) |
| Portátil muy justo | remoto | http (~40 MB) |
| Todo local (VPS) | local | local |
| Sin red | local | local |
