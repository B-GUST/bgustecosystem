# B-GUST Ecosystem

[![License](https://img.shields.io/badge/license-AGPL--3.0%20%7C%20Apache--2.0%20%7C%20Commercial-orange.svg)](./LICENSE) [![Hugging Face Space](https://img.shields.io/badge/%F0%9F%A4%97%20Live%20Playground-BGUST%2Fbgustssm--playground-orange.svg)](https://huggingface.co/spaces/BGUST/bgustssm-playground) [![Hugging Face Model](https://img.shields.io/badge/%F0%9F%A4%97%20Model-BGUST%2Fqwen2.5--0.5b--hybrid12--iq4xs--bssm-yellow.svg)](https://huggingface.co/BGUST/qwen2.5-0.5b-hybrid12-iq4xs-bssm) [![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org) [![GitHub](https://img.shields.io/badge/github-B--GUST%2Fbgustecosystem-181717.svg)](https://github.com/B-GUST/bgustecosystem) [![Docs](https://img.shields.io/badge/docs-mdBook-blue.svg)](https://bgustops.com/docs)

**Local-First, Zero-Python AI Engineering Ecosystem built in 100% Rust, C11 AVX-512, and CUDA.**

B-GUST Ecosystem is a modular suite of open-source Rust crates for distilling Transformer models into constant-$O(1)$-memory Hybrid Mamba-2 / Reversible SSM models (`bgusttrainer`), running high-throughput quantized `IQ4_XS` inference (`bgustssm` + `bgustinfer`), orchestrating multi-agent DAG workflows (`bgustflow`, `bgustswarm`), and managing local MLOps pipelines (`bgustforge`, `bgustcli`, `bgustui`) on consumer hardware (6 GiB VRAM GPUs + AVX-512 CPUs).

---

## Verified Benchmarks & Charts (RTX 4050 6 GiB + Ryzen 5 8645HS AVX-512)

> **Try on Hugging Face:** Explore the interactive [**`BGUST/bgustssm-playground` Space**](https://huggingface.co/spaces/BGUST/bgustssm-playground) or download [`BGUST/qwen2.5-0.5b-hybrid12-iq4xs-bssm`](https://huggingface.co/BGUST/qwen2.5-0.5b-hybrid12-iq4xs-bssm) (`290.9 MiB`, `IQ4_XS` + `imatrix`, Apache-2.0) and run it locally with `cargo install bgustssm`.

![bgustssm Inference Benchmarks — Execution Time, Throughput & Heterogeneous Split](https://huggingface.co/BGUST/qwen2.5-0.5b-hybrid12-iq4xs-bssm/resolve/main/assets/benchmark_execution.png)

![MOHAWK Pure-Rust Distillation Quality, IQ4_XS Quantization & O(1) Memory Efficiency](https://huggingface.co/BGUST/qwen2.5-0.5b-hybrid12-iq4xs-bssm/resolve/main/assets/benchmark_quality_memory.png)

| Metric | Engine / Module | Verified Result |
|---|---|---|
| **Hybrid 1:2 `IQ4_XS` Execution (128 tok)** | `bgustssm` ([`qwen2.5-0.5b-hybrid12-iq4xs.bssm`](https://huggingface.co/BGUST/qwen2.5-0.5b-hybrid12-iq4xs-bssm)) | **0.877 s / 145.9 tok/s** (CUDA `sm_89`) · **1.468 s / 87.2 tok/s** (Split 16G/8C) · **1.984 s / 64.5 tok/s** (AVX-512) · **290.9 MiB** · **8.62 MiB** $O(1)$ arena |
| **Distillation Quality (Hybrid 1:2)** | `bgusttrainer` (`Qwen2.5-0.5B`) | **PPL 13.45 (`Q8_0`) / 16.72 (`IQ4_XS`)** (-96.2% vs Pure Mamba-2) · **74.1% Top-1 / 95.7% Top-5** teacher agreement |
| **Heterogeneous Split (3.8B `Q4_0`)** | `bgustssm` (`Phi-3.5-mini`, 2.38 GiB) | **18.17 tok/s** Split 24G/8C (**37.2×** vs PCIe pager, 12 KB/tok bridge) · **29.56 tok/s** CUDA Resident (**60.3×**) |
| **O(1) Layer-Wise Distillation RAM** | `bgusttrainer` (`SmolLM2-135M`, Burn 0.14 Wgpu) | **147.8 MiB** peak `RssShmem` (-55.1× vs unstreamed) · **1.33 GiB** VRAM |
| **Neural State Hot-Swap & Suspension** | `bgustinfer` (BF16/FP16 snapshots + CRC32) | Zero-downtime model swap · Automatic idle-session disk suspension |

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
# 1. Install the inference engine directly from crates.io
cargo install bgustssm

# 2. Download our distilled Hybrid Mamba-2 model from Hugging Face (290.9 MiB)
hf download BGUST/qwen2.5-0.5b-hybrid12-iq4xs-bssm \
  qwen2.5-0.5b-hybrid12-iq4xs.bssm tokenizer.json \
  --local-dir ./bssm-demo

# 3. Benchmark execution time & generate text locally (zero Python)
bgustssm bench --model ./bssm-demo/qwen2.5-0.5b-hybrid12-iq4xs.bssm --steps 128 --device cpu
bgustssm generate --model ./bssm-demo/qwen2.5-0.5b-hybrid12-iq4xs.bssm --tokenizer ./bssm-demo/tokenizer.json --prompt "Explain Mamba-2 SSM:" --max-tokens 64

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
