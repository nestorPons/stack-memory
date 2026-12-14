# 0001 · Documentación inicial

- **Fecha**: 2026-12-10
- **Estado**: proyecto documentado, sin código.
- **Autor**: agente (OpenCode)

## Contexto

El directorio `~/Proyectos/stack-memory` estaba vacío. Se parte del análisis de `quarqlabs/argus` v0.5.0 y de las decisiones tomadas con el usuario.

## Decisiones registradas

| # | Decisión | ADR |
|---|---|---|
| 1 | Rust | ADR-001 |
| 2 | Proyecto independiente | ADR-002 |
| 3 | Extractor remoto (OpenAI-compatible) | ADR-003 |
| 4 | SQLite + FTS5 + vectores BLOB | ADR-004 |
| 5 | 3 tipos con ciclo de vida | ADR-005 |
| 6 | RRF + recencia + MMR | ADR-006 |
| 7 | Embedder fp16 por defecto | ADR-007 |
| 8 | 1 llamada de extracción por turno | ADR-008 |
| 9 | Import en F6 | ADR-009 |
| 10 | Vigencia explícita | ADR-010 |

## Ficheros creados

```
README.md
docs/antecedentes.md
docs/arquitectura.md
docs/modelo-datos.md
docs/recuperacion.md
docs/aprendizaje.md
docs/proveedores.md
docs/operacion.md
docs/evaluacion.md
docs/plan.md
docs/decisiones.md
docs/logs/0001-documentacion-inicial.md
```

## Verificación

- [x] Coherencia con el plan aprobado (Rust, independiente, extractor remoto, fp16).
- [x] Sin contradicciones entre documentos (rutas, parámetros, esquema).
- [ ] Pendiente: validar el esquema al implementar F0.

## Siguiente paso

F0: workspace Rust, spike de embeddings y `mem doctor`. Gate: RSS < 400 MB, embedding < 30 ms, arranque en frío < 3 s.
