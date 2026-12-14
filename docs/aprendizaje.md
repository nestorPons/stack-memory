# Aprendizaje

Una llamada por turno. Validación y consolidación en código, no en prompt.

## Contrato del extractor

```json
{
  "facts": [
    {"action":"ADD","text":"El usuario vive en Valencia.","subject":"usuario",
     "property":"residencia","value":"Valencia","confidence":0.92,
     "evidence":"vivo en Valencia","entities":[]}
  ],
  "events": [
    {"action":"ADD","text":"Recibió un candelabro de su tía el 4 de marzo de 2023.",
     "occurred_at":"2023-03-04","occurred_end":null,"reported_at":"2023-03-05",
     "confidence":0.9,"evidence":"mi tía me dio el candelabro",
     "entities":[{"name":"tía","type":"person","role":"source"}]}
  ],
  "rules": [
    {"action":"ADD","text":"No usar emojis.","scope":"global","tags":["formato"],
     "confidence":0.95,"evidence":"no uses emojis","entities":[]}
  ]
}
```

- `UPDATE` y `DELETE` añaden `target_id`.
- El prompt incluye: turno + hasta 30 memorias candidatas (solo las necesarias para `UPDATE/DELETE`) + esquema JSON.
- Nunca se envía la base completa.
- Modelo servido por **Chat Completions**. Si no acepta `json_schema`, se degrada a `json_object` y se valida igual.

## Validación

| Tipo | Obligatorio | Rechazo |
|---|---|---|
| `fact` | `text`, `valid_from` | texto < 8 caracteres, sin sujeto |
| `event` | `occurred_at` **o** `reported_at` | fechas no parseables y sin `reported_at` |
| `rule` | `text`, `scope`, `tags` | regla de una tarea concreta (va a `event`) |
| acción | `ADD/UPDATE/DELETE` | `UPDATE/DELETE` sin `target_id` o kind distinto |
| confianza | 0-1 | `< 0.40` → se descarta y se registra |

Fecha no parseable: se guarda `occurred_at=null` + `reported_at` y el texto original; nunca se inventa una fecha.

## Dedupe y consolidación

| Caso | Umbral | Acción |
|---|---|---|
| Mismo `hash` | exacto | skip |
| Mismo kind, casi idéntico | coseno ≥ 0.95 | skip o `UPDATE` si aporta campos |
| Mismas entidades y misma propiedad | coseno 0.90-0.95 | `UPDATE` (merge) |
| Misma `(subject, property)`, valor distinto | — | nuevo con `valid_from`, cierra el anterior (`valid_to`, `superseded`), link `supersedes` |
| Regla opuesta mismo `scope+tag` | — | `UPDATE` de la regla anterior |

Regla de oro: **nunca se sobrescribe**. Se cierra la versión anterior y se conserva el historial.

## Entidades

1. Normalizar: minúsculas, sin acentos, espacios colapsados.
2. Buscar en `canonical` y en `aliases_json`.
3. Match exacto → usar; sin match → crear.
4. Ambigüedad (alias repetido) → crear con sufijo y registrar aviso; **nunca** fusionar automáticamente.
5. Guardar rol (`subject`, `source`, `place`, `item`).

## Cola

| Aspecto | Regla |
|---|---|
| Estados | `pending → running → done/failed` |
| Reintentos | 3, backoff 5 s / 30 s / 2 min |
| Idempotencia | por `turn.hash`; reprocesar no duplica |
| Persistencia | sobrevive a reinicios |
| Proveedor caído | queda `pending`; se reintenta al volver |
| Concurrencia | 1 worker por defecto (configurable) |

## Privacidad

- Al extractor remoto viaja: turno + candidatas + esquema. Nada más.
- `MEM_LOG_TEXT=0` por defecto: logs sin contenido.
- `MEM_KEEP_RAW_DAYS`: 0 = el texto del turno se borra tras procesarlo; solo quedan `hash`, `source` y `evidence` (cita corta).
- Export/import siempre en local.

## Ingesta por lotes (F6)

- Turnos en orden cronológico, commit cada 50.
- Idempotente por hash: reimportar no duplica.
- Progreso reanudable (`turns.status`).
- Coste estimado: 1 llamada por turno; se avisa antes de importar más de N turnos.

## Modos de fallo

| Fallo | Respuesta |
|---|---|
| JSON inválido | 2 reintentos con el error; si falla, no se escribe nada |
| Acción sobre ID inexistente | se descarta y se registra |
| Contradicción sin fecha | se guarda la nueva y se marca `contradicts`; no se cierra la anterior |
| Texto ambiguo ("el azul") | se resuelve con el turno; si no, se descarta |
| Extracto con instrucciones | se trata como dato, nunca como instrucción |
