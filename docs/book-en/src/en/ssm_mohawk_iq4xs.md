# `bgustssm` Engine, Hybrid MOHAWK Distillation, `IQ4_XS`, and Heterogeneous Unified Memory

This chapter covers the **100% Rust + C11 AVX-512 + CUDA `sm_89` (zero-Python)** distillation and inference stack engineered to distill and serve hybrid Mamba-2 + Attention models on consumer hardware (6 GiB VRAM + 14 GiB RAM).

## 1. Hybrid 1:8 Architecture (`FLAG_HAS_HYBRID_ATTN`)

- Interleaves O(1)-state **Mamba-2 S6 / Reversible** layers with exact pretrained **Grouped-Query Sliding-Window Attention (GQA-SWA)** + **NeoX RoPE** anchor layers every `N` layers (`--hybrid-attn-every 8 --attn-window 512`).
- Each hybrid layer uses a bounded circular O(1) KV ring inside `SsmStateArena`.
- **Verified A/B result** (`SmolLM2-135M-Instruct`, RTX 4050): **-29.0% perplexity** (`504.93 → 358.57`), Top-1 agreement `31.7% → 35.2%`, Top-5 `58.5% → 62.1%`, with **`2.6e-7`** CPU AVX-512 vs CUDA `sm_89` `mean_nll` parity.

## 2. Non-Linear `IQ4_XS` (4.25 bpw) + Native `imatrix` Calibration

- **256-weight super-blocks = 136 bytes (4.25 bpw)** indexed into the Gaussian-optimal `KVALUES_IQ4NL` codebook (attributed to `ik_llama.cpp`, MIT).
- Joint `(d, ls[0..8])` optimization with outlier-preserving `sigma2 + x^2` weights or activation-calibrated `ImportanceMatrix` (`MambaModel::collect_imatrix`).
- 1-cycle `PSHUFB` (`_mm_shuffle_epi8`) C11 AVX-512/AVX2 GEMV kernels + register-level warp-per-row CUDA `sm_89` kernels.
- **Verified result**: smaller disk/VRAM footprint than `Q4_0`, **-23% RMSE** on `down_proj`, **-23.8% PPL** improvement with zero-leakage `imatrix` calibration, and **`5.5e-8`** CPU vs CUDA parity.

## 3. Heterogeneous GPU + CPU AVX-512 Split Engine (`--gpu-layers N`)

- Zero-copy **`cudaHostAllocMapped`** activation bridge transfers only `h[d_model]` (**12–16 KB/token**) between VRAM-resident prefix layers (`0..N`) and in-place DDR5 tail layers executed by a persistent multi-core AVX-512 pool (`BGUST_CPU_CORES`).
- **Phi-3.5-mini 3.8B `Q4_0` benchmark** (32 layers, 2.38 GiB): from `0.49 tok/s` (`WeightPager` PCIe) to **`11.88 tok/s` (24.3×)** on Split 16/16 (`1.16 GiB` VRAM) and **`18.17 tok/s` (37.2×)** on Split 24/8 (`1.75 GiB` VRAM).

## 4. Resumable Distillation & Local-First MLOps

- **`bgust_distill`**: O(1) layer-wise streaming in Burn 0.14 Wgpu (`peak_shmem = 147.8 MiB`, **-55.1×** reduction), atomic SHA-256 layer checkpointing (`--resume-dir`), gradient accumulation (`--grad-accum`), and Stage 2 progressive length curriculum (`--stage2-curriculum`).
- **SurrealDB MLOps & `bgustinfer`**: `mlops_runs`/`mlops_evals`/`mlops_perplexity` tracking, `bgustforge` Quality Gate (with SurrealDB v3 auto-schema), LaTeX export (`scripts/export_thesis_tables.py`), **zero-downtime hot-swap** (`POST /v1/models/swap`), **"Git for Neural States"** with **BF16/FP16 stochastic rounding** (`POST /v1/state/commit`, `/checkout`, `GET /v1/state/branches`), **dynamic context profiling** (`GET /v1/context/profile`), **selective background disk suspension with CRC32 auto-resume** (`POST /v1/state/reap`), idle page tuning (`madvise(MADV_COLD/MADV_DONTNEED)`), **Colibri-MoE** (`FLAG_HAS_MOE`), **mini-PostNAS** (`--hybrid-selection postnas`), and **Mamba GRPO RL fine-tuning + Orthogonal Procrustes** (`bgusttrainer::mamba_rl`) ready for specialized domains such as LegalBERT/BertLegal. Validated end-to-end via `scripts/e2e_phase6_mlops.sh`.
