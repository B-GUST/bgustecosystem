# B-GUST Ecosystem (`bgustecosystem`)

**Local-First AI Engineering, Hybrid SSM Distillation, Quantized Inference & MLOps Platform in Pure Rust + C11/CUDA.**

`bgustecosystem` is a modular, zero-Python AI forge designed to run the entire model lifecycle on consumer hardware (tested on AMD Ryzen 5 8645HS + NVIDIA RTX 4050 6 GiB VRAM, 14 GiB RAM): from semantic ingestion and OCR, through streaming MOHAWK Transformer→Mamba-2 distillation and GRPO RL fine-tuning, to constant-$O(1)$-memory quantized inference, automated Quality Gates, and zero-downtime hot-swap.

Every microservice is decoupled and can be deployed independently (`bgustcli up --only bgustssm,bgustinfer`) or orchestrated as a unified local-first platform via portable `bgust.toml` hardware profiles (`bgustcli init`).

---

## Core Technical Capabilities (Verified in Code & Tests)

| Capability | Implementation | Status |
|---|---|---|
| **Static VRAM & $O(1)$ Recurrent Arena** | Pre-allocated fixed `SsmStateArena` (`state_memory_constant: true`, 8.62 MiB on Qwen2.5-0.5B) + rigid `vram_budget_bytes` / `auto_gpu_layers` (`bgustssm`) | Verified (`79/79` tests) |
| **Dynamic 3-Tier Paging** | `WeightPager` (`VRAM ↔ Pinned RAM ↔ NVMe mmap`, LRU eviction, pinned hot tensors, `cudaMemcpyAsync`) + `PagedAttention` / `RadixAttentionTree` (`bgustinfer`) + `PagedOptimizerStore` (`bgusttrainer`) | Verified |
| **Reversible & Isomorphic Blocks** | Exact bijective Reversible Mamba-2 coupling (`FLAG_REVERSIBLE_COUPLING`, C11/CUDA/Burn parity `< 1e-4`) + Orthogonal Procrustes translator (`ProcrustesTranslator`, `||W^T W - I||_F < 1e-4`) | Verified |
| **Hybrid Attention + SSM (`FLAG_HAS_HYBRID_ATTN`)** | Bounded-window GQA Sliding-Window Attention + RoPE NeoX interleaved with Mamba-2 + Layer 0 anchor protection + **mini-PostNAS** (`--hybrid-selection postnas`) | Verified (`PPL 13.45`, `95.7% Top-5`) |
| **Low-Bit Non-Linear Quantization (`IQ4_XS`)** | 4.25 bpw Gaussian codebook + native `imatrix` calibration in C11 AVX-512/AVX2 and CUDA `sm_89` | Verified (`5.5e-8` CPU/CUDA parity) |
| **Heterogeneous GPU+CPU Split Engine** | `--gpu-layers N` over `cudaHostAllocMapped` 16 KB zero-copy bridge + multi-core AVX-512 pool (`37.2×` faster than PCIe pager on 3.8B) | Verified |
| **Sparse MoE Execution (`FLAG_HAS_MOE`)** | Top-K softmax router, LFU hot-expert tiering (`HotVram`/`WarmRam`/`ColdNvme`), speculative `madvise(MADV_WILLNEED)` prefetch | CPU/Split validated; real-teacher MoE exporter & CUDA HotVram kernel planned |
| **Memory Compression & Idle Page Tuning** | BF16/FP16 stochastic-rounding SSM state snapshots (`2.0×` RAM reduction) + `madvise(MADV_COLD / MADV_DONTNEED)` idle page release | Verified |
| **Dynamic Context Profiling & Selective Suspension** | Live Shannon-entropy/repetition `DynamicContextProfiler` (`/v1/context/profile`) + background reaper (`/v1/state/reap`) suspending idle branches to CRC32-verified disk files with transparent auto-resume | Verified (`33/33` tests) |
| **Mamba RL Fine-Tuning (GRPO)** | Burn `Autodiff` GRPO (`train_mamba_grpo`) with clipped surrogate + Schulman `k3` KL penalty + `LegalRubricReward` (BertLegal-ready) | Verified (`79/79` tests) |
| **Local-First MLOps Control Plane** | SurrealDB v3 experiment tracking, automated Quality Gate (`422` weak / `200` strong), zero-downtime `POST /v1/models/swap`, Prometheus `/metrics`, instant rollback | Verified E2E (`8/8 PASS`) |

---

## Verified Hardware Benchmarks (Ryzen 5 8645HS + RTX 4050 6 GiB)

Full reproducible ledger in [docs/BENCHMARKS_PAPER.md](./docs/BENCHMARKS_PAPER.md) (generated via [scripts/bench_vs_llamacpp.sh](./scripts/bench_vs_llamacpp.sh) and [scripts/e2e_phase6_mlops.sh](./scripts/e2e_phase6_mlops.sh)):

| Model / Engine Mode | Quant | Size | O(1) Arena | Throughput | Quality |
|---|---|---:|---:|---:|---|
| `SmolLM2-135M` Hybrid 1:8 (CUDA Resident) | `Q8_0` / `IQ4_XS` | 101 MiB | 4.75 MiB | **342.7–350.6 tok/s** | `5/5` eval, parity `5.5e-8` |
| `Qwen2.5-0.5B` Hybrid 1:2 (Layer 0 anchor, CUDA) | `Q8_0` | 549 MiB | 8.62 MiB | **133.7 tok/s** | **PPL 13.45**, **74.1% Top-1**, **95.7% Top-5** |
| `Qwen2.5-0.5B` Hybrid 1:2 (`IQ4_XS` + `imatrix`) | `IQ4_XS` | 291 MiB | 8.62 MiB | **134.9 tok/s** (CUDA) / **61.5 tok/s** (Split 16/8) | **PPL 16.72**, `5/5` eval (`146.1 tok/s`) |
| `Phi-3.5-mini` 3.8B (CUDA Resident / Split 24/8) | `Q4_0` | 2.38 GiB | 14.25 MiB | **29.56 tok/s** (CUDA) / **18.17 tok/s** (Split, 37.2× vs PCIe pager) | `state_memory_constant: true` |

---

## Architecture & Repositories

- **Core Runtime & CLI (`Apache-2.0` + `NOTICE`):**
  - [bgustssm](./bgustssm) — Rust + C11/SIMD + CUDA Hybrid Mamba-2 / Reversible / MoE `.bssm` engine, `eval` v2, `perplexity`, `DynamicContextProfiler`.
  - [bgust-common](./bgust-common) — Shared JWT/AES-256-GCM auth, portable `bgust.toml` hardware profiles, encrypted `RegistryStore`, canonical ports.
  - [bgustcli](./bgustcli) — Single-binary CLI orchestrator (`init`, `up --only`, `distill`, `eval`, `perplexity`, `bench`, `models promote/rollback/compare/runs/swap`, `e2e`).
- **Platform, MLOps & Microservices (`Dual AGPL-3.0 + Commercial`):**
  - [bgusttrainer](./bgusttrainer) — Zero-Python Burn Wgpu MOHAWK streaming distiller (`bgust_distill`), mini-PostNAS, SHA-256 resumable checkpoints, GRPO RL + Procrustes (`mamba_rl`).
  - [bgustinfer](./bgustinfer) — OpenAI/Ollama-compatible inference server (`--backend bgustssm` or `llama-http`), zero-downtime hot-swap, Neural State Git (BF16/FP16), selective background suspension reaper, Prometheus `/metrics`.
  - [bgustforge](./bgustforge) — API Gateway, Docker orchestrator, Forge recipe planner & Local-First MLOps Quality Gate (`/api/mlops/*`).
  - [bgustui](./bgustui) — Dioxus desktop/web console with MLOps dashboard, `bgust.toml` profile selector and hot-swap/rollback UI.
  - [bgustserver](./bgustserver), [bgustflow](./bgustflow), [bgustalgorithms](./bgustalgorithms), [bgustsimulator](./bgustsimulator), [bgustswarm](./bgustswarm), [bgustengineer](./bgustengineer).
- **Published Ingestion Tools (`BSL-1.1`, Change Date `2030-07-12` → `Apache-2.0`):**
  - [bgustdown](./bgustdown), [bgustreadimg](./bgustreadimg), [bgustcrawler](./bgustcrawler), [bgustscraper](./bgustscraper).

---

## Quickstart & Reproducible E2E Verification

```bash
# 1. Build core binaries (use -j 2 on <=16 GiB RAM laptops)
CARGO_BUILD_JOBS=2 cargo build -j 2 --release -p bgustssm --features cuda
CARGO_BUILD_JOBS=2 cargo build -j 2 --release -p bgustcli -p bgustinfer -p bgustforge

# 2. Auto-detect CPU/RAM/GPU and generate a portable bgust.toml profile
./target/release/bgustcli init

# 3. Run the complete 8-stage Fase 6 MLOps E2E test (init -> bench -> perplexity
#    -> eval -> SurrealDB -> Quality Gate 422/200 -> hot-swap -> BF16 State Git -> /metrics -> rollback)
E2E_DEVICE=cuda bash scripts/e2e_phase6_mlops.sh

# 4. Interactive terminal Q&A with a distilled Hybrid .bssm model
./scripts/ask_bssm.sh --device cuda "Explica qué es un modelo de espacio de estados (SSM)"

# 5. Repository hygiene audit (zero personal paths, valid licenses & configs)
python3 scripts/check_ecosystem_hygiene.py
```

---

## Licensing (Dual Open Source + Commercial)

- **Platform & services** (this repo and platform microservices): **Dual GNU AGPL-3.0** ([LICENSE](./LICENSE)) **+ B-GUST Commercial License** ([COMMERCIAL_LICENSE.md](./COMMERCIAL_LICENSE.md)) with mandatory attributions in [NOTICE](./NOTICE) and [CREDITS.md](./CREDITS.md).
- **Core libraries & CLI** (`bgustssm`, `bgust-common`, `bgustcli`): **Apache License 2.0 + NOTICE**.
- **Previously published crates/packages** (`bgustdown`, `bgustreadimg`, `bgustcrawler`, `bgustscraper`): **BSL-1.1** (Change Date `2030-07-12` → `Apache-2.0`).
- **Historical versions (`<= 0.1.x`)**: preserved under [LICENSE-MIT](./LICENSE-MIT).

Commercial licensing & enterprise support: **[bgustops.com](https://bgustops.com)** · **services@bgustops.com**
