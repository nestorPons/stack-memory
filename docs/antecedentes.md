# Antecedentes · qué se toma de Argus

Referencia analizada: `quarqlabs/argus` v0.5.0 (Python, LangGraph, FAISS).

## Qué es Argus

Agente con memoria local en 3 capas, recuperación híbrida (FAISS + keyword por substring), planner tipo HyDE, protocolo temporal/numérico por prompt y segunda pasada `REQUIRED_DATA`.

## Diagnóstico

| Lo que dice el README | Lo que hace el código |
|---|---|
| Hybrid retrieval | Unión de candidatos de dos fuentes |
| Fusión / ranking | No hay: el score solo filtra por umbral |
| Orden por relevancia | Orden final por fecha de almacenamiento |
| 3 capas | Real (semantic / episodic / procedural) |
| Extractores de artefactos | Código muerto (`structured_artifact_memories = []`) |
| Broad episodic | Definido y nunca invocado |

## Qué se conserva

| Pieza | Motivo |
|---|---|
| 3 capas tipadas | Evita duplicar el mismo hecho en 3 formas |
| Planner de probes + keywords | Buen recall en agregaciones y entidades |
| `ADD/UPDATE/DELETE` con contexto cruzado | Ciclo de vida correcto |
| Fecha de evento ≠ fecha de almacenamiento | Error clásico de memoria larga |
| `REQUIRED_DATA` + segunda pasada | Evita alucinar; se sustituye por cobertura en código |
| Reglas procedurales con tags/scope | No meter todas las reglas en cada prompt |

## Qué se sustituye

| Argus | stack-memory |
|---|---|
| Unión vector+keyword | RRF normalizado + prior de recencia |
| Keyword `substring` | FTS5 + BM25 |
| 3 llamadas de extracción por turno | 1 llamada validada en código |
| Fechas en prosa | `valid_from` / `valid_to` / `occurred_at` en SQL |
| FAISS + JSON completo | SQLite + vectores BLOB |
| Cap de 70 líneas por recencia | MMR + presupuesto de tokens |
| Sin entidades | `entities` + `memory_entities` + `memory_links` |

## Modos de fallo que se atacan

| Fallo | Respuesta |
|---|---|
| Recuperar el recuerdo equivocado | Probes múltiples + RRF |
| Atribuir el hecho a la entidad equivocada | Tabla de entidades y roles |
| Confundir fecha de almacenamiento con la del evento | Columnas separadas |
| Calcular con números de otro contexto | `subject/property/value` + ledger |
| Inventar cuando falta evidencia | `coverage` + `insufficient_evidence` |

## Qué no se porta

- Extractores de artefactos estructurados y broad episodic (código muerto).
- Router LLM de tags procedurales (se sustituye por tags + scope).
- Dependencia de FAISS y de reescritura completa del JSON.
