# Motor `bgustssm`, Destilación Híbrida MOHAWK, `IQ4_XS` y Memoria Unificada Heterogénea

Esta sección documenta la pila de destilación e inferencia **100% Rust + C11 AVX-512 + CUDA `sm_89` (cero Python)** diseñada para entrenar y servir modelos híbridos Mamba-2 + Atención en hardware de consumo (6 GiB VRAM + 14 GiB RAM).

## 1. Arquitectura Híbrida 1:8 (`FLAG_HAS_HYBRID_ATTN`)

- Combina capas recurrentes **Mamba-2 S6 / Reversible** (estado O(1) constante) con capas ancla de **Grouped-Query Sliding-Window Attention (GQA-SWA)** + **RoPE NeoX exacto** cada `N` capas (`--hybrid-attn-every 8 --attn-window 512`).
- El buffer KV de cada capa híbrida es un anillo circular acotado O(1) dentro de `SsmStateArena`.
- **Resultado A/B real** (`SmolLM2-135M-Instruct`, RTX 4050): reducción de perplejidad del **-29.0%** (`504.93 → 358.57`), mejora de acuerdo Top-1 (`31.7% → 35.2%`) y Top-5 (`58.5% → 62.1%`), con paridad CPU AVX-512 vs CUDA `sm_89` de **`2.6e-7`** en `mean_nll`.

## 2. Cuantización No-Lineal `IQ4_XS` (4.25 bpw) + `imatrix` Nativo

- Super-bloques de **256 pesos = 136 bytes (4.25 bpw)** usando la rejilla gaussiana `KVALUES_IQ4NL` (atribución a `ik_llama.cpp`, MIT).
- Optimización conjunta `(d, ls[0..8])` ponderada por importancia (`sigma2 + x^2` o matriz de importancia real `MambaModel::collect_imatrix`).
- Kernels SIMD en C11 con lookup `PSHUFB` (`_mm_shuffle_epi8`) en 1 ciclo AVX-512/AVX2 + kernel CUDA `sm_89` warp-per-row en registros.
- **Resultado real**: menor tamaño en disco/VRAM que `Q4_0`, **-23% RMSE** en `down_proj`, mejora de **-23.8% PPL** con calibración `imatrix` zero-leakage y paridad CPU vs CUDA de **`5.5e-8`**.

## 3. Motor Heterogéneo GPU + CPU AVX-512 (`--gpu-layers N`)

- Puente zero-copy **`cudaHostAllocMapped`** que transfiere únicamente el vector de activación `h[d_model]` (**12–16 KB por token**) entre las capas prefijo residentes en VRAM (`0..N`) y las capas cola ejecutadas *in-place* sobre DDR5 por un pool persistente multi-core AVX-512 (`BGUST_CPU_CORES`).
- **Benchmark Phi-3.5-mini 3.8B `Q4_0`** (32 capas, 2.38 GiB): de `0.49 tok/s` (`WeightPager` PCIe) a **`11.88 tok/s` (24.3×)** en Split 16/16 (`1.16 GiB` VRAM) y **`18.17 tok/s` (37.2×)** en Split 24/8 (`1.75 GiB` VRAM).

## 4. Destilación Reanudable y MLOps Local-First

- **`bgust_distill`**: streaming O(1) capa-por-capa en Burn 0.14 Wgpu (`peak_shmem = 147.8 MiB`, **-55.1×** menos memoria), checkpointing atómico SHA-256 (`--resume-dir`), acumulación de gradientes (`--grad-accum`) y currículo progresivo Stage 2 (`--stage2-curriculum`).
- **MLOps en SurrealDB + `bgustinfer`**: trazabilidad en `mlops_runs`/`mlops_evals`/`mlops_perplexity`, Quality Gate en `bgustforge` (con bootstrap automático SurrealDB v3), exportación LaTeX (`scripts/export_thesis_tables.py`), **hot-swap atómico** (`POST /v1/models/swap`), **"Git para Estados Neuronales"** con compresión **BF16/FP16 + stochastic rounding** (`POST /v1/state/commit`, `/checkout`, `GET /v1/state/branches`), **perfilado dinámico de contexto** (`GET /v1/context/profile`), **suspensión selectiva en segundo plano a disco con auto-resume CRC32** (`POST /v1/state/reap`), ajuste de páginas inactivas (`madvise(MADV_COLD/MADV_DONTNEED)`), **Colibri-MoE** (`FLAG_HAS_MOE`), **mini-PostNAS** (`--hybrid-selection postnas`) y **ajuste fino RL (GRPO) para Mamba + Procrustes ortogonal** (`bgusttrainer::mamba_rl`) listo para proyectos especializados como LegalBERT/BertLegal. Validado end-to-end mediante `scripts/e2e_phase6_mlops.sh`.
