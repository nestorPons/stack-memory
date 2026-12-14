# 0002 · Proveedor: OpenCode Inference API

- **Fecha**: 2026-12-10
- **Estado**: decisión de proveedor cerrada.
- **Autor**: agente (OpenCode)

## Contexto

El usuario quiere usar la API de OpenCode en lugar de una cuenta aparte. Hay suscripción **Go** y clave guardada (`opencode auth list` → "OpenCode Go").

## Decisión

| Campo | Valor |
|---|---|
| `kind` | `opencode` |
| `base_url` | `https://opencode.ai/inference/openai/v1` |
| Endpoint | `POST /chat/completions` |
| Modelo defecto | `deepseek-v4.1-flash` |
| Escalada | `glm-5.3` si el JSON falla |
| Auth | `Authorization: Bearer oc_sk_…` en `STACK_MEMORY_API_KEY` |
| Embeddings | siguen locales (fp16); remotos solo como opción |

## Consecuencias

- Un único cliente HTTP compatible con OpenAI; sin SDK propietario.
- `json_schema` no está garantizado en modelos abiertos → cadena `json_schema → json_object → parser`.
- Los modelos gratuitos no funcionan desde clientes externos (403); se usa Go o pago.
- El coste real llega en `usage.cost` y se registra en `extraction_log`.
- El import masivo de F6 puede usar `/inference/v1/batches`.

## Verificación

| Prueba | Resultado |
|---|---|
| `GET /inference/v1/models` sin clave | `200`, 117 modelos, con familia y `base_url` |
| `POST /inference/openai/v1/chat/completions` sin clave | `401` |
| Familias de los modelos elegidos | `chat-completions` |

No se ha hecho ninguna llamada de inferencia con la clave del usuario; eso queda para `mem doctor` en F0.

## Ficheros modificados

```
README.md
docs/proveedores.md
docs/aprendizaje.md
docs/operacion.md
docs/plan.md
docs/decisiones.md
docs/logs/0002-proveedor-opencode.md
```

## Siguiente paso

Sin cambios: F0 (workspace Rust, spike de embeddings, `mem doctor`), añadiendo la comprobación del proveedor.
