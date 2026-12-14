# Recuperación

Objetivo: recuperar **lo que responde la pregunta**, no lo más reciente ni lo más parecido.

## Pipeline

```
query
  → planner (1 llamada)            probes[3-5], entities[], ventana, modo
  → candidatos                      vector top-20/probe + FTS5 top-20/probe + entidad
  → RRF normalizado + recencia      fusión
  → MMR + presupuesto               selección
  → Context { block, citations, coverage }
```

## Planner

Salida JSON:

```json
{
  "needs_memory": true,
  "mode": "aggregate",
  "probes": [
    "User's driving hours and road trips",
    "User's vehicles and travel records",
    "hours, total, driving"
  ],
  "entities": [{"name": "Seat León", "type": "item"}],
  "time_window": {"from": "2025-01-01", "to": null}
}
```

- Fallback sin LLM: probes = query literal + entidades detectadas + keywords; `mode=point`.
- El planner nunca ve memorias, solo la pregunta y los últimos 2 turnos.

## Fusión

```
rrf(d)      = Σ_s  w_s / (k + rank_s(d))      k=60
w_vector    = 1.0
w_fts       = 0.8
rrf_norm    = rrf / max(rrf)

score(d)    = rrf_norm
            + 0.15 · exp(-edad_dias / 180)
            + 0.10 · (match exacto de entidad)
```

- Sin umbral duro en candidatos: el corte lo hace el presupuesto.
- La recencia es un **prior**, no un criterio de orden. Un recuerdo antiguo y relevante gana a uno nuevo e irrelevante.

## Selección

| Paso | Regla |
|---|---|
| Dedupe | por `memory.id` |
| MMR | `λ=0.7`, similitud coseno entre embeddings |
| Presupuesto | 1200 tokens por defecto (`chars/4`) |
| Corte | se para al llenar; nunca se parte una memoria |

MMR evita 8 variantes del mismo hecho. Sin él, el bloque se llena de duplicados cercanos.

## Modos

| Modo | Probes | top_k | Orden de salida | Cobertura |
|---|---|---|---|---|
| `point` | 3 | 10 | vigencia | sí |
| `aggregate` | 5 | 20 | vigencia + fecha | sí (2 rondas) |
| `timeline` | 5 | 20 | cronológico | sí (2 rondas) |
| `preference` | 4 | 15 | vigencia | no |

## Bloque para el prompt

```
HECHOS (vigentes a 2026-12-10)
- [F1] El usuario vive en Valencia.
- [F2] El usuario trabaja en Argus Labs.

EVENTOS (cronológico)
- [E3] 2023-03-04 · Recibió un candelabro de su tía.
- [E7] 2024-06-12 · Viajó a Oporto.

REGLAS
- [R2] (global) No usar emojis.
```

- Los IDs son internos; el bloque puede mostrarlos o no según configuración.
- `citations` mapea `F1 → memory.id` para trazabilidad.
- Nunca se inyectan timestamps de almacenamiento: confunden fecha de evento con fecha de guardado.

## Cobertura

`Context.coverage`:

```json
{"covered": false, "missing": ["propiedad: horario", "entidad: gimnasio"]}
```

- Se comprueba: entidad pedida presente, propiedad/tipo presente, ventana temporal solapada.
- Si falta y el modo lo exige → 1 ronda extra de probes (máx. 2 intentos).
- Si sigue faltando → `covered=false`. El cliente debe responder "no consta", no improvisar.

## Presupuesto de latencia

| Etapa | Objetivo (10k memorias) |
|---|---|
| Planner | 300-800 ms (red) |
| Vector (5 probes) | < 30 ms |
| FTS5 | < 10 ms |
| Fusión + MMR | < 5 ms |
| **Total sin planner** | **< 150 ms p95** |
