# CREDITS.md — Atribuciones y licencias de terceros

`bgustecosystem` se construye sobre software de código abierto y sobre
referencias de diseño publicadas. Este archivo consolida las atribuciones
y sus licencias; el aviso normativo completo está en [`NOTICE`](./NOTICE)
y cada componente conserva su propia licencia y copyright.

El propio ecosistema se distribuye bajo licencia dual **AGPL-3.0 /
B-GUST Commercial License** (ver [`LICENSE`](./LICENSE) y
[`COMMERCIAL_LICENSE.md`](./COMMERCIAL_LICENSE.md)); mantener `NOTICE` y
`CREDITS.md` es obligatorio en todas las opciones de licencia.

## Tabla consolidada de atribuciones

| Componente | Repositorio / referencia | Licencia | Uso en el ecosistema |
|---|---|---|---|
| ik_llama.cpp | https://github.com/ikawrakow/ik_llama.cpp | MIT | Referencia de cuantización IQ4_XS/IQ4_KS, kernels SIMD AVX-512 y línea base de benchmarks (`bgustssm`, `bgustforge`). Sin código copiado. |
| Colibri (JustVugg) | https://github.com/JustVugg/colibri | Apache-2.0 | Inspiración del `WeightPager` de `bgustssm`: paginación 3-tier VRAM/RAM/NVMe (`mmap`), layout Int4 y núcleo C minimalista. |
| MOHAWK | https://github.com/goombalab/MOHAWK (arXiv:2408.10189) | Apache-2.0 | Receta de destilación progresiva en 3 etapas (Matrix → Hidden State → E2E KL) del pipeline `bgust_distill` (`bgusttrainer`). |
| MambaInLlama | https://github.com/jxiw/MambaInLlama | Apache-2.0 | Receta de transferencia (Q,K,V) → (C,B,X) y destilación híbrida (Fase 3) del pipeline de destilación. |
| state-spaces/mamba | https://github.com/state-spaces/mamba | Apache-2.0 / BSD-like | Referencia matemática de Mamba-1/Mamba-2 (S6/SSD) y pesos preentrenados para la validación de `bgustssm` y las evals. |
| SGLang | https://github.com/sgl-project/sglang | Apache-2.0 | Inspiración de RadixAttention (`radix_attention.rs`): índice Radix del KV-Cache para compartir prefijos entre agentes de `bgustswarm`. |
| vLLM | https://github.com/vllm-project/vllm | Apache-2.0 | Inspiración de PagedAttention (`paged_kv_cache.rs`) en el servidor `bgustinfer`; línea base de benchmarks. |
| Burn | https://github.com/tracel-ai/burn | MIT OR Apache-2.0 | Framework de tensores / Deep Learning en Rust del NLP Core. |
| PaddleOCR | https://github.com/PaddlePaddle/PaddleOCR | Apache-2.0 | Modelos PP-OCRv5 (vía ONNX Runtime) del OCR estructurado de `bgustreadimg`. |
| SurrealDB | https://github.com/surrealdb/surrealdb | BSL-1.1 (core) / Apache-2.0 y MIT (SDKs) | Datastore multi-modelo de las tablas `mlops_*` y del exportador `scripts/export_thesis_tables.py`. |
| MinIO | https://github.com/minio/minio | AGPL-3.0 (servidor) / Apache-2.0 (SDKs) | Object store S3-compatible de pesos y artefactos `.bssm` (`minio_uri` en `mlops_model_versions`). |

## Notas de licencias

-   **SurrealDB:** el núcleo de `surrealdb/surrealdb` está bajo **BSL-1.1**
    (con *Additional Use Grant*: no usarlo como *Database Service*) y
    cambia automáticamente a Apache-2.0 el **2030-01-01**; los SDKs son
    Apache-2.0/MIT. `NOTICE` lo cita como Apache-2.0 (licencia de los
    SDKs). Evalúa esta restricción si despliegas el ecosistema como
    servicio de base de datos para terceros.
-   **MinIO:** el servidor es **AGPL-3.0** (copyleft fuerte): al usarse
    como dependencia de servicio no afecta al código de este repositorio,
    pero quien modifique y distribuya el servidor MinIO debe publicar esos
    cambios. Los SDKs de cliente son Apache-2.0.
-   **Sin código copiado:** `bgustssm` y el resto del ecosistema no
    incluyen código de ik_llama.cpp, Colibri, MOHAWK, MambaInLlama,
    state-spaces/mamba ni PaddleOCR; son referencias de diseño, recetas y
    pesos de validación (ver `NOTICE`).
-   Cada componente conserva su licencia y copyright; esta tabla es un
    resumen de atribución y no modifica ninguna licencia.

## Otras dependencias e inspiraciones

Detalle completo en [`NOTICE`](./NOTICE) y en los `Cargo.toml` /
`requirements.txt` del workspace:

| Componente | Licencia | Uso |
|---|---|---|
| tokenizers (Hugging Face) | Apache-2.0 | Tokenización BPE del CLI `bgustssm` y del harness de evals. |
| Promptfoo | MIT | Inspiración de los suites declarativos `bgustssm eval`. |
| Redpanda | BSL-1.1 | Backbone de streaming del pipeline de eventos (`bgust up`). |
| Crates Rust (memmap2, cc, crc32fast, tokio, reqwest, scraper, clap, serde, anyhow, thiserror, tracing, tempfile, …) | MIT / Apache-2.0 dual, salvo indicación | Árbol de dependencias runtime/dev de los miembros del workspace. |
| Playwright, Puppeteer-Extra-Plugin-Stealth, Cloudscraper, Turndown, Node.js | Licencias propias upstream | Navegación dinámica, evasión y conversión HTML→Markdown del pipeline de ingesta. |
| SmolLM2-135M-Instruct, Qwen | Licencias de modelo upstream | Modelo ligero de análisis de cumplimiento y referencia arquitectónica del NLP Core. |
| Unsloth | Apache-2.0 | Inspiración de QLoRA NF4, *manual backward pass* y offloading del optimizador AdamW. |
| Gemini CLI, GCC (aiyou-invest/gcc) | Licencias propias upstream | Herramientas de desarrollo asistido por IA (no se redistribuyen con el ecosistema). |

---

Agradecemos a los mantenedores y contribuidores de estas tecnologías por
proporcionar las bases de este ecosistema.
