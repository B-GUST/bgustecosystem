# Resumen Documental — Historia de Construcción del Ecosistema B-GUST

**Estado**: ENTREGABLE de la auditoría de planes (2026-08-03)
**Fuente**: auditoría de los 20 planes en `docs/plans/` + timeline/decisiones en `.GCC/index.yaml`
**Relación con otros docs**: complementa a `master_documentation_plan.md` (plan hacia delante); este documento es la mirada hacia atrás (qué se construyó y cómo).

---

## 1. Propósito

Recopilar, con evidencia y trazabilidad GCC (`D0XX` / `C0XX`), la historia de construcción del ecosistema: qué decisiones de arquitectura se tomaron, en qué orden se implementó, y qué queda planeado vs. implementado. Sirve de base factual para la documentación investor-grade (Fase 4 del plan maestro).

## 2. Línea de tiempo de construcción

### Fase A — Nacimiento del scraper (mayo 2026, C001-C016)
- **bgustdown**: CLI de scraping y descargas con búsqueda DuckDuckGo, worker Playwright stealth (anti-bot/CAPTCHA), motor triple (Markdown/Proxy/Stealth), cumplimiento legal con LLM local (SmolLM2-135M) y UX con indicatif.
- Planes fuente: `analysis_and_plan.md`, `clean_and_eval_plan.md` (limpieza y evaluación de calidad del código).

### Fase B — Consenso de arquitectura de ecosistema (C017)
- **Orquestador DAG** (Petgraph + Tokio) con data pointers: Redpanda+Arrow como transporte, SurrealDB como metadatos/punteros, MinIO como almacén, LakeFS para versionado de datos (Data Lineage) y MLflow para modelos.
- Plan fuente: `orchestrator_floci_design.md` (origen del diseño "forja").

### Fase C — Ingestion pipeline (junio 2026, C018-C022, D001)
- **bgustcrawler** → orquestador de ingesta distribuida: scheduler (tokio-cron) con tareas desde SurrealDB, dedup con filtro Bloom, SHA-256, publicación a `crawl_results` en Redpanda (C020).
- **bgustengineer** → servicio ETL multi-tenant: consume `crawl_results`, preprocesamiento por proyecto, tokenización dinámica (SmolLM2-135M), exportación Parquet, notificación a `training_tasks` (C021).
- **bgusttrainer** → trainer BERT multifunción (MLM/Classification/NER) con lineage MLflow y early stopping por perplejidad (C022).
- **bgustdown** y **bgustscraper** quedaron como **librerías core** dentro de la ingesta (D001).
- Planes fuente: `consolidated_ingestion_and_etl_plan.md`, `bgusttrainer_and_forge_plan.md`.

### Fase D — Arquitectura 100% local y Rust-first (D003, C023)
- Modelos movidos a `models/` por microservicio; prohibición de APIs HF en runtime; Rust como lenguaje principal; optimización de memoria (ort/candle en vez de SDKs pesados).
- **bgustreadimg** (C025): OCR con Sauvola (ICDAR '97 DOI) + Surya ONNX / Table Transformer.

### Fase E — Seguridad y delivery de inferencia (D004/D006, C024-C034)
- **bgustui** (Dioxus 0.5 + Tailwind): consola con playground criptográfico AES-256-GCM/JWT (C024).
- **bgust-common** (C026-C027): crate compartido (auth JWT, config por env, telemetría tracing, types con `ToSchema`).
- **S0/S1** (C028-C029): hardening `.gitignore` + OpenAPI/utoipa + Swagger UI `/docs` en 5 servicios HTTP.
- **Fases 0-1 bgustserver/bgustsimulator** (C030-C031): CRUD `/projects`, Monte Carlo, DAG en SurrealDB; Nash, forecast de volumen, predicción de binarización.
- **Unificación ForgedBackbone** (C032-C033): trait canónico en bgust-common + backbones Burn reales (Bert/Mamba/Isa) tras `BurnForgedBackbone`.
- **S2 mdBook bilingüe** (C034): `scripts/build-docs.sh` genera `docs/book-en` y `docs/book-es` (solo local).
- Planes fuente: `secure_delivery_api_plan.md` + `secure_api_delivery_results.md` (resultados de la implementación de seguridad), `mamba_and_classic_ml_plan.md`, `architecture_audit_and_mamba.md`.

### Fase F — Operación y CLI (D006/D007, C035-C036)
- **Registro cifrado** `~/.bgust/ecosystem.registry.enc` (BGST1, AES-256-GCM + Argon2id), puertos dinámicos `BGUST_<SERVICIO>_PORT`, catálogo dinámico en bgustserver (C035).
- **bgustcli**: subcomandos up/status/simulate/flow/crawl/e2e/stop/secrets (C035).
- Demo E2E 5/5 UP con servicios corriendo.
- **Brechas complejas diferidas a COMING_SOON** (D007): TUI Dioxus desktop, Intention Router BERT, StorageAction, adaptadores de embeddings, destilación Transformer-to-SSM, recetas SurrealDB de la forja, safetensors real, SMTP real, Rustdoc en mdBook.

### Fase G — Forja de algoritmos (D008/D009, C037-C045)
- **bgustalgorithms** (C037, D008): microservicio de piezas lego multi-tenant (catálogo `GET /algorithms`, configs JSON/YAML en SurrealDB, núcleo: BFS/DFS/greedy/PageRank/HMM/MDP/cosine/álgebra lineal/FFT/ODE/argmin).
- **Consolidación y separación estricta** (D009, C038-C039): 12 algoritmos puros en bgustalgorithms; bgusttrainer solo modelos pesados/neuronales; bgustsimulator consume bgustalgorithms.
- **Ingeniería inversa Unsloth & Colibri** (D010, C040-C045): MoE disk-streaming con mmap2 + INT4 + SIMD AVX2 (bgustalgorithms/bgustforge), QLoRA manual autograd (bgusttrainer), paged optimizer AdamW en RAM (bgusttrainer), integración CLI `bgustcli qlora` / `bgustcli moe-stream`.
- Planes fuente: `forge_vision_proposal.md`, `forge_orchestrator_agent_plan.md`, `algorithm_consolidation_and_service_separation_plan.md`, `reverse_engineering_unsloth_colibri_analysis_and_plan.md`.

### Fase H — Swarm metacognitivo y MCP (D011, C047-C053)
- **bgustswarm** (10º microservicio): perfil cognitivo de 5 dimensiones, DAG de 4 agentes (Analista → Estratega → Creador → Crítico), compilador de prompts, calibración shadow-run. API REST 5006 + 5 herramientas MCP nativas para aiyoucli (C047-C053).
- Planes fuente: `ecosystem_audit_and_metacognitive_agent_swarm_proposal.md`, `aiyoucli_bgustswarm_mcp_integration_spec.md`.

### Fase I — Negocio y salida al mercado (D012-D015, C054-C063)
- **Business model** (D012, C054): licenciamiento dual **MIT + BSL 1.1**, B2B SaaS + B2B2C OEM, 3 pilotos pagados ($2.5k/mes), vitrina B-GUST Studio.
- **Woodpecker CI + telemetría offline** (D013, C055): pipelines `.woodpecker/` (ingest, train, moe, swarm, e2e), OTel + Prometheus + Grafana.
- **Servidor de inferencia ultraligero** (D014, C056): ingeniería inversa de PagedAttention (vLLM) + RadixAttention (SGLang) como "Cuádruple Corona" en Rust (con D010).
- **GTM roadmap** (D015, C057): 6 fases.
- **Ejecución GTM** (C058-C063): inferencia paged/radix en bgustforge (C058), Woodpecker+OTel+Prometheus+Grafana en compose (C059), TUI bgustui con Ratatui (C060), empaquetado open core (install.sh + LICENSE-MIT/BSL) (C061), vitrina web `docs/studio/index.html` (C062), suite mdBook bilingüe y verificación `cargo check --workspace` + `cargo test` 100% (C063).
- Planes fuente: `go_to_market_and_execution_roadmap.md`, `woodpecker_pipeline_orchestration_and_telemetry_plan.md`, `vllm_sglang_reverse_engineering_inference_server_plan.md`, `business_model_and_monetization_blueprint.md`.

### Fase J — Plan maestro de documentación (D016, C064)
- `master_documentation_plan.md`: plan investor-grade en 7 fases; naming comercial DIFERIDO; taxonomía oficial (bgustforge = producto; 12 microservicios; capa visual fuera de la forja).
- `consolidated_roadmap.md` fue la hoja de ruta consolidada previa que maduró en el GTM (D015).

## 3. Arquitectura resultante

```
                 ┌─────────────────────  bgustforge (control plane candidato)  ─────────────────────┐
                 │  gateway proxy (2/12) · orquestador Docker · planner de recetas · inferencia   │
                 │  (radix_attention + paged_kv_cache, standalone)                                 │
                 └───────────────────────────────┬────────────────────────────────────────────────┘
                                                 │
   INGESTA ──► ETL ──► ENTRENAMIENTO ──► SERVING ──► ORQUESTACIÓN / SWARM
   crawler   engineer    trainer        server       flow · algorithms · simulator
   (down/     (Parquet)   (BERT/Mamba/   (AES-256-    swarm (MCP) · forge
   scraper    Redpanda)   ISA/QLoRA)     GCM+JWT)
   libs)
                                                 │
              ┌──────────────────────────────────┴──────────────────────────────────┐
              │  Capa visual (FUERA de la forja)                                     │
              │  bgustcli · bgustui (TUI Ratatui / Dioxus) · frontend Dioxus web ·  │
              │  landings (bgustdown, bgustreadimg) · B-GUST Studio (docs/studio)   │
              └───────────────────────────────────────────────────────────────────────┘
```

- **Infra**: Redpanda (mensajería), SurrealDB (metadatos/configs), MinIO (objetos), LakeFS (lineage), MLflow (modelos), Woodpecker (CI), Prometheus/Grafana/OTel (telemetría).
- **Persistencia**: registro compartido `~/.bgust/ecosystem.registry.enc`.

## 4. Estado real vs. planeado

| Área | Planeado (plan/GCC) | Estado real |
|---|---|---|
| Ingesta distribuida | D001 (crawler orquestador, down/scraper libs) | Implementado (C020-C021) |
| ETL multi-tenant | D001 | Implementado (C021) |
| Trainer BERT | — | Implementado (C022); +QLoRA/optimizadores (C042-C043) |
| Arquitectura 100% local | D003 | Implementado (C023) |
| Seguridad OpenAPI | D006 (S0/S1/Fases 0-1) | Implementado (C026-C033) |
| Forja de algoritmos | D008 | Implementado (C037-C039) |
| Inferencia ultraligera | D014 (vLLM/SGLang) | Parcial: PagedKvCache+RadixAttention implementados (C058), servidor de inferencia REST/gRPC/MCP no conectado aún |
| bgustswarm + MCP | D011 | Implementado (C049-C053) |
| Business model | D012 | Decidido; ejecución comercial pendiente (pilotos, vitrina hecha en C062) |
| CI + telemetría | D013 (PROPOSED) | Infra en compose (C059); pipelines/exportador OTel no verificados E2E |
| GTM | D015 | Fases 1-6 ejecutadas (C058-C063); distribución Crates.io pendiente |
| Documentación investor | D016 | Plan aprobado (C064); ejecución de fases 0-6 pendiente |

## 5. Decisiones estratégicas clave (resumen)

1. **Rust-first + 100% local/offline** (D003): premisa inquebrantable para cualquier implementación nueva.
2. **Forja como metáfora de producto** (D005/D008): algoritmos como piezas lego multi-tenant para N proyectos/orgs.
3. **Separación estricta por capas** (D009): puro/no-neuronal en bgustalgorithms vs. neuronal pesado en bgusttrainer.
4. **Open core MIT + BSL 1.1** (D012): core abierto, motor enterprise (swarm, SOC2, control plane) bajo BSL.
5. **Interoperabilidad industrial** (D011/D014): MCP, LangChain/AutoGen/CrewAI compatibles.
6. **Naming comercial diferido** (D016): documentar hechos con evidencia, decidir denominación tras auditoría formal.

## 6. Fuentes

20 planes auditados en `docs/plans/`: `analysis_and_plan`, `orchestrator_floci_design`, `forge_vision_proposal`, `forge_orchestrator_agent_plan`, `consolidated_ingestion_and_etl_plan`, `bgusttrainer_and_forge_plan`, `mamba_and_classic_ml_plan`, `architecture_audit_and_mamba`, `clean_and_eval_plan`, `secure_delivery_api_plan`, `secure_api_delivery_results`, `algorithm_consolidation_and_service_separation_plan`, `reverse_engineering_unsloth_colibri_analysis_and_plan`, `ecosystem_audit_and_metacognitive_agent_swarm_proposal`, `aiyoucli_bgustswarm_mcp_integration_spec`, `business_model_and_monetization_blueprint`, `woodpecker_pipeline_orchestration_and_telemetry_plan`, `vllm_sglang_reverse_engineering_inference_server_plan`, `go_to_market_and_execution_roadmap`, `master_documentation_plan`, `consolidated_roadmap`.
