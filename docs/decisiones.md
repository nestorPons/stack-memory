# Decisiones (ADR)

Formato: contexto → decisión → consecuencia. Estado: aceptada salvo indicación.

## ADR-001 · Rust

- **Contexto**: memoria local con ONNX, SQLite, MCP y un daemon; el código lo escribe el agente.
- **Decisión**: Rust.
- **Consecuencia**: `fastembed` activo (Go está archivado), tipado fuerte del dominio, un binario. Coste: empaquetar `libonnxruntime.so` y compilar en la máquina.

## ADR-002 · Proyecto independiente

- **Contexto**: `opencode-rag` ya indexa documentos.
- **Decisión**: repo, DB y daemon propios.
- **Consecuencia**: sin acoplamiento; una memoria puede citar un chunk del RAG en `source_json`. Dos daemons que vigilar.

## ADR-003 · Extractor remoto con contrato OpenAI

- **Contexto**: portátil con poca potencia; LLM local previsto en VPS.
- **Decisión**: `Extractor` HTTP compatible con OpenAI (`base_url`, `model`, `key`).
- **Consecuencia**: cero cambios al mover a VPS/Ollama. El turno sale del equipo: se minimiza el payload y se registra sin texto.

## ADR-004 · SQLite + FTS5 + vectores BLOB

- **Contexto**: FAISS + JSON completo de Argus no es transaccional ni consultable.
- **Decisión**: SQLite WAL, FTS5 y vectores `float32` en BLOB con coseno por fuerza bruta.
- **Consecuencia**: 10k memorias ≈ 15 MB y <10 ms; sin dependencias externas. ANN solo si >50k.

## ADR-005 · Tres tipos con ciclo de vida

- **Contexto**: Argus separa semantic/episodic/procedural pero lo resuelve con 3 prompts.
- **Decisión**: `fact` / `event` / `rule` con `ADD/UPDATE/DELETE`, vigencia y estado.
- **Consecuencia**: menos duplicación y contradicciones; el histórico es consultable.

## ADR-006 · RRF + recencia + MMR

- **Contexto**: Argus une vector y keyword y luego ordena por fecha de almacenamiento.
- **Decisión**: RRF normalizado (`k=60`), prior de recencia (0.15, semivida 180 d), MMR (`λ=0.7`) y presupuesto de tokens.
- **Consecuencia**: la relevancia manda; la recencia desempata. Se elimina el corte ciego a 70 líneas.

## ADR-007 · Embedder local fp16, con HTTP disponible

- **Contexto**: 118 M de pesos. Medido en el portátil (15 GB): fp16 ocupa 235 MB en disco y **913 MB de RSS**, 53 ms por frase y 3,4 s de arranque en frío.
- **Decisión**: fp16 (`ParaphraseMLMiniLML12V2Q`) como opción por defecto; `MEM_EMBEDDER=http` (OpenCode, 1536d) implementado como alternativa.
- **Consecuencia**: el umbral original de 400 MB no se cumple; se revisa a 1200 MB porque el equipo tiene 6,7 GB disponibles y el daemon se autoapaga. Si se exige el umbral estricto, se cambia a HTTP y se reindexa. `vec_model` impide mezclar proveedores.

## ADR-008 · Una llamada de extracción por turno

- **Contexto**: Argus hace 3 llamadas (sem/epi/proc) que pueden contradecirse.
- **Decisión**: una llamada con `{facts, events, rules}` y validación por tipo en código.
- **Consecuencia**: menos coste y una visión única del turno. Riesgo: prompts más largos; se mide en F5.

## ADR-009 · Import en F6

- **Contexto**: poblar la memoria con historial antiguo cuesta una llamada por turno.
- **Decisión**: v1 solo memoria viva; import al final.
- **Consecuencia**: se valida el ranking con datos limpios antes de gastar en backfill.

## ADR-010 · Vigencia explícita

- **Contexto**: Argus distingue fechas por prompt; los modelos fallan al respecto.
- **Decisión**: `valid_from/valid_to` para hechos, `occurred_at/reported_at` para eventos.
- **Consecuencia**: consultas `as_of` y contradicciones resueltas por datos, no por prosa.

## ADR-011 · Extractor en OpenCode Inference API

- **Contexto**: hay suscripción Go y clave ya guardada en OpenCode; se quiere un solo proveedor y evitar otra cuenta.
- **Decisión**: `base_url = https://opencode.ai/inference/openai/v1`, modelos servidos por Chat Completions (`deepseek-v4.1-flash`, escalada a `glm-5.3`), clave `oc_sk_…` en variable de entorno.
- **Consecuencia**: un único cliente HTTP compatible con OpenAI; `response_format` con cadena de fallback; dependencia de un servicio externo y de sus límites. Los modelos gratuitos no sirven desde fuera de OpenCode (403).
