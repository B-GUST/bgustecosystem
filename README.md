# B-GUST Ecosystem

[![License](https://img.shields.io/badge/license-AGPL--3.0%20%7C%20Apache--2.0%20%7C%20Commercial-orange.svg)](./LICENSE) [![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org) [![GitHub](https://img.shields.io/badge/github-B--GUST%2Fbgustecosystem-181717.svg)](https://github.com/B-GUST/bgustecosystem) [![Docs](https://img.shields.io/badge/docs-mdBook-blue.svg)](https://bgustops.com/docs)

**Local-First, Zero-Python AI Engineering Ecosystem built in 100% Rust, C11 AVX-512, and CUDA.**

B-GUST Ecosystem is a modular suite of open-source Rust crates for distilling Transformer models into constant-$O(1)$-memory Hybrid Mamba-2 / Reversible SSM models (`bgusttrainer`), running high-throughput quantized `IQ4_XS` inference (`bgustssm` + `bgustinfer`), orchestrating multi-agent DAG workflows (`bgustflow`, `bgustswarm`), and managing local MLOps pipelines (`bgustforge`, `bgustcli`, `bgustui`) on consumer hardware (6 GiB VRAM GPUs + AVX-512 CPUs).

---

## Verified Benchmarks (RTX 4050 6 GiB + Ryzen 5 8645HS AVX-512)

| Metric | Engine / Module | Verified Result |
|---|---|---|
| **Hybrid-12 `IQ4_XS` Inference** | `bgustssm` (`qwen2.5-0.5b-hybrid12-iq4xs.bssm`) | **206.7 tok/s** (CUDA `sm_89`) · **171.6 tok/s** (AVX-512) · **305 MB** footprint |
| **O(1) Layer-Wise Distillation RAM** | `bgusttrainer` (`SmolLM2-135M`, Burn 0.14 Wgpu) | **147.8 MiB** peak `RssShmem` (-55.1× vs unstreamed) · **1.33 GiB** VRAM |
| **Neural State Hot-Swap & Suspension** | `bgustinfer` (BF16/FP16 snapshots + CRC32) | Zero-downtime model swap · Automatic idle-session disk suspension |
| **Static VRAM Allocation** | `bgustssm` (`StaticVramArena`) | Fixed pre-allocated slabs with zero mid-inference fragmentation |

See [`docs/BENCHMARKS_PAPER.md`](./docs/BENCHMARKS_PAPER.md) and the bilingual documentation at [bgustops.com/docs](https://bgustops.com/docs).

---

## Core Crates & Repositories

| Crate | Purpose | License | Showcase |
|---|---|---|---|
| [`bgustssm`](https://github.com/B-GUST/bgustssm) | Rust + C11 AVX-512 + CUDA `sm_89` inference engine for Hybrid Mamba-2, GQA-SWA, Reversible SSM & `IQ4_XS` | Apache-2.0 | [Showcase](https://bgustops.com/portfolio/bgustssm) |
| [`bgusttrainer`](https://github.com/B-GUST/bgusttrainer) | Zero-Python MOHAWK distillation, `IQ4_XS` export, GRPO RL & Orthogonal Procrustes alignment on Burn Wgpu | AGPL-3.0 + Commercial | [Showcase](https://bgustops.com/portfolio/bgusttrainer) |
| [`bgustinfer`](https://github.com/B-GUST/bgustinfer) | OpenAI/Ollama-compatible inference server with hot-swap, neural state snapshots, and dynamic context profiling | AGPL-3.0 + Commercial | [Showcase](https://bgustops.com/portfolio/bgustinfer) |
| [`bgustcli`](https://github.com/B-GUST/bgustcli) | Unified CLI orchestrator, MLOps runner, and encrypted secrets vault | Apache-2.0 | [Showcase](https://bgustops.com/portfolio/bgustcli-ui) |
| [`bgustui`](https://github.com/B-GUST/bgustui) | Pure Rust (Dioxus) local-first MLOps management console | AGPL-3.0 + Commercial | [Showcase](https://bgustops.com/portfolio/bgustcli-ui) |
| [`bgustforge`](https://github.com/B-GUST/bgustforge) | API Gateway, Docker orchestrator (Bollard), and MLOps quality-gate control plane | AGPL-3.0 + Commercial | [Showcase](https://bgustops.com/portfolio/bgustforge) |
| [`bgustflow`](https://github.com/B-GUST/bgustflow) | Declarative YAML DAG workflow engine for asynchronous AI pipelines | AGPL-3.0 + Commercial | [Showcase](https://bgustops.com/portfolio/bgustflow-swarm) |
| [`bgustswarm`](https://github.com/B-GUST/bgustswarm) | Metacognitive multi-agent swarm microservice & MCP server | AGPL-3.0 + Commercial | [Showcase](https://bgustops.com/portfolio/bgustflow-swarm) |
| [`bgust-common`](https://github.com/B-GUST/bgust-common) | Shared domain types, JWT auth middleware, config helpers, and OpenTelemetry tracing | Apache-2.0 | [Portfolio](https://bgustops.com/portfolio) |
| [`bgustalgorithms`](https://github.com/B-GUST/bgustalgorithms) | Parallel Rayon statistical & optimization algorithm microservice | AGPL-3.0 + Commercial | [Portfolio](https://bgustops.com/portfolio) |
| [`bgustengineer`](https://github.com/B-GUST/bgustengineer) | Native Rust Polars ETL, zero-copy normalization, and Parquet pipeline | AGPL-3.0 + Commercial | [Portfolio](https://bgustops.com/portfolio) |
| [`bgustserver`](https://github.com/B-GUST/bgustserver) | Central DAG task-graph orchestrator and event pipeline coordinator | AGPL-3.0 + Commercial | [Portfolio](https://bgustops.com/portfolio) |
| [`bgustsimulator`](https://github.com/B-GUST/bgustsimulator) | Monte Carlo token-cost and pipeline risk simulation microservice | AGPL-3.0 + Commercial | [Portfolio](https://bgustops.com/portfolio) |

---

## Quickstart

```bash
# Install the inference engine or CLI directly from crates.io
cargo install bgustssm
cargo install bgustinfer
cargo install bgustcli

# Build the bilingual mdBook documentation locally
./scripts/build-docs.sh
```

---

## Attributions & Third-Party Credits

B-GUST Ecosystem builds on open-source libraries and published research. All upstream projects retain their original copyrights and licenses (see [`CREDITS.md`](./CREDITS.md) and [`NOTICE`](./NOTICE) for the full registry):

- **Mamba & Mamba-2 (S6 / SSD)** — Tri Dao & Albert Gu ([state-spaces/mamba](https://github.com/state-spaces/mamba), Apache-2.0)
- **MOHAWK Progressive Distillation** — Bick et al. ([goombalab/MOHAWK](https://github.com/goombalab/MOHAWK), arXiv:2408.10189, Apache-2.0)
- **MambaInLlama** — Wang et al. ([jxiw/MambaInLlama](https://github.com/jxiw/MambaInLlama), Apache-2.0)
- **IQ4_XS Quantization & SIMD Design Reference** — Iwan Kawrakow ([ik_llama.cpp](https://github.com/ikawrakow/ik_llama.cpp), MIT — clean-room Rust/C11/CUDA implementation)
- **Colibri 3-Tier Weight Paging Inspiration** — ([JustVugg/colibri](https://github.com/JustVugg/colibri), Apache-2.0)
- **SGLang RadixAttention & vLLM PagedAttention** — ([sgl-project/sglang](https://github.com/sgl-project/sglang), [vllm-project/vllm](https://github.com/vllm-project/vllm), Apache-2.0)
- **DeepSeek-R1 GRPO** — Group Relative Policy Optimization reference (MIT)
- **Unsloth** — QLoRA NF4 & paged AdamW optimization inspiration ([unslothai/unsloth](https://github.com/unslothai/unsloth), Apache-2.0)
- **Burn, Hugging Face Tokenizers, Axum, Dioxus, Polars, SurrealDB** — Core Rust ecosystem dependencies (MIT / Apache-2.0 / BSL-1.1)

---

## Contributing

Contributions from the open-source community are warmly welcome!

1. Fork this repository and create a branch (`git checkout -b feat/your-improvement`).
2. Run formatting, linting, and tests before opening a PR:
   ```bash
   cargo fmt --check
   CARGO_BUILD_JOBS=2 cargo clippy -j 2 --all-targets
   CARGO_BUILD_JOBS=2 cargo test -j 2
   ```
3. Follow the guidelines in [`CONTRIBUTING.md`](./CONTRIBUTING.md) and never commit `.env` files, credentials, or binary model weights.
4. Open a Pull Request describing **why** the change matters, **what** changed, and **how** it was tested.

---

## License

Dual-licensed under **AGPL-3.0-only** (core services) / **Apache-2.0** (`bgustssm`, `bgust-common`, `bgustcli`) with an optional **B-GUST Commercial License** for proprietary deployments. See [`LICENSE`](./LICENSE), [`COMMERCIAL_LICENSE.md`](./COMMERCIAL_LICENSE.md), and [`CREDITS.md`](./CREDITS.md).
