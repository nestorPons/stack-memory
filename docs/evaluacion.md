# Evaluación

Sin números medidos no hay memoria fiable. El harness es parte del producto, no un extra.

## Set de preguntas

`eval/set-v1.jsonl`, 80-100 casos propios (no LongMemEval):

```json
{"id":"q001","type":"point","query":"¿Dónde vivo?",
 "expected_memory_ids":["m_123"],"expected_answer":"Valencia"}
{"id":"q002","type":"aggregate","query":"¿Cuántas horas conduje en total?",
 "expected_answer":"37","must_include":["37"]}
{"id":"q003","type":"temporal","query":"¿Qué hice antes de la boda?",
 "expected_answer":"Recogí el traje"}
{"id":"q004","type":"update","query":"¿Cuál es mi gimnasio actual?",
 "expected_answer":"El de Ruzafa","must_not_include":["el de Benimaclet"]}
{"id":"q005","type":"negative","query":"¿Cuál es el nombre de mi perro?",
 "expected_answer":null,"expect_insufficient":true}
```

Tipos: `point`, `aggregate`, `temporal`, `update`, `preference`, `negative`.

## Métricas

| Métrica | Definición | Objetivo |
|---|---|---|
| `recall@10` | memoria correcta entre las 10 primeras | ≥ 0.90 point / ≥ 0.80 aggregate |
| `context_precision` | proporción del bloque que es evidencia útil | ≥ 0.70 |
| `answer_correct` | juicio binario con rúbrica | ≥ 0.90 |
| `insufficient_ok` | dice "no consta" cuando toca | 10/10 |
| `budget_ok` | bloque ≤ presupuesto | 100 % |
| `dedupe_ok` | reimportar no duplica | 100 % |

## A/B

| Experimento | Variantes | Decide |
|---|---|---|
| Fusión | unión+recencia (Argus) vs RRF+MMR | calidad de contexto |
| Extracción | 1 llamada vs 3 (sem/epi/proc) | coste/calidad |
| Embedder | fp16 vs fp32 vs int8 | RAM vs recall |
| Presupuesto | 800 / 1200 / 1600 tokens | coste vs recall |

Cada variante se ejecuta sobre el mismo set y se registra en `reports/`.

## Ejecución

```bash
mem eval --set eval/set-v1.jsonl --report reports/eval-$(date +%F).json
mem eval --set eval/set-v1.jsonl --variant no-rrf --compare reports/base.json
```

## Registro

- Un JSON por corrida en `reports/` (no se borra).
- Resumen legible en `docs/logs/` cuando cambie una decisión.
- Toda afirmación de calidad debe citar el fichero de reporte.

## Criterios de aceptación (v1)

1. `recall@10` ≥ 0.90 puntual y ≥ 0.80 agregado.
2. Bloque nunca supera presupuesto.
3. Reimportar el mismo turno → 0 duplicados.
4. 10 casos de actualización: solo el valor vigente activo, historial consultable.
5. 10 preguntas sin evidencia → "no consta".
6. Cambio de `vec_model` + `reindex` deja la búsqueda operativa.
7. p95 búsqueda < 150 ms con 10k memorias; extracción < 8 s.
8. Daemon en reposo < 400 MB RSS; arranque en frío < 3 s; embedding < 30 ms.
