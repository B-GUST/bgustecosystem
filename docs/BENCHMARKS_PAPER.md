# B-GUST Ecosystem — Paper & Thesis Benchmark Ledger

> **Purpose**: Single reproducible source of truth for academic publications, thesis tables, and engineering regression gates covering `bgusttrainer` (MOHAWK Rust/Burn distiller), `bgustssm` (Rust + C11 AVX-512 + CUDA `sm_89` inference engine), and `bgustinfer` (O(1) neural state & hot-swap serving).
>
> Live SurrealDB tables (`mlops_runs`, `mlops_metrics`, `mlops_evals`, `mlops_perplexity`) can be exported directly to Markdown/LaTeX via [`scripts/export_thesis_tables.py`](../scripts/export_thesis_tables.py).

---

## 1. Reference Hardware & Environment

| Component | Specification |
|---|---|
| **CPU** | AMD Ryzen 5 8645HS (6C/12T, AVX-512F / VNNI / BF16, ~70–80 GB/s DDR5) |
| **Host RAM** | 14 GiB DDR5 (Linux) |
| **dGPU** | NVIDIA GeForce RTX 4050 Laptop (`sm_89`, 6,141 MiB GDDR6, ~192 GB/s, CUDA 13.5) |
| **iGPU** | AMD Radeon 760M (unified DDR5) |
| **Runtime** | 100% local offline-first Rust + C11 + CUDA (zero Python runtime dependencies) |

---

## 2. Distillation Memory Efficiency (Burn 0.14 Wgpu O(1) Layer-Wise Streaming)

Commit `bgusttrainer@83f5020` eliminated Burn `Autodiff<Wgpu>` graph retention and deferred Vulkan buffer accumulation during 30-layer `SmolLM2-135M-Instruct` distillation via `.valid()` evaluation forwards, CPU `BinBytesRecorder` best-layer snapshots, deferred `FrozenSwiGluMlp` upload, and `<Wgpu as Backend>::sync(SyncType::Wait)`.

| Configuration (`SmolLM2-135M-Instruct`, 30 layers + Stage 2) | Peak `RssShmem` | Peak `RssAnon` | Peak GPU VRAM | Status |
|---|---:|---:|---:|---|
| Baseline before Wgpu sync/valid fix | 8,150.0 MiB | — | OOM (`NV_ERR_NO_MEMORY`) | Crashed |
| **Fixed (`bgusttrainer@83f5020`)** | **147.8 MiB (-55.1×)** | **286.8 MiB** | **1,334.0 MiB** | Completed in 36.5 s |

---

## 3. Architecture A/B: Pure Mamba-2 vs. Hybrid 1:8 GQA-SWA (`FLAG_HAS_HYBRID_ATTN`)

Distilled from `SmolLM2-135M-Instruct` (`Q8_0`, 32 × 64 balanced corpus, SurrealDB `NS=bgust DB=ecosystem`), evaluated on `/tmp/mohawk_corpus_balanced/0000_general_prose.txt` with `bgustssm perplexity --device cuda` (`bgustssm@939470f`, `bgusttrainer@ca27f69`).

| Architecture | SurrealDB `run_id` | PPL ↓ | Top-1 Agree ↑ | Top-5 Agree ↑ | O(1) Arena | Throughput (RTX 4050) | CPU vs CUDA `mean_nll` Δ |
|---|---|---:|---:|---:|---:|---:|---:|
| Pure Mamba-2 (`SmolLM2-135M v3`) | `51b86ddb` | 504.93 | 31.7% | 58.5% | 2.50 MiB | 350.6 tok/s | — |
| Hybrid 1:8 GQA-SWA (`SmolLM2-135M`, no L0 anchor) | `3820a06d` | 358.57 (-29.0%) | 35.2% | 62.1% | 4.75 MiB | 327–433 tok/s | `2.6e-7` |
| **Hybrid 1:2 GQA-SWA (`Qwen2.5-0.5B`, L0 anchor + NL corpus, `Q8_0`)** | **`26699fa0`** | **13.45 (-96.2%)** | **74.1%** | **95.7%** | **8.62 MiB** | **133.7 tok/s** | — |
| **Hybrid 1:2 GQA-SWA (`Qwen2.5-0.5B`, `IQ4_XS + imatrix`, 290.9 MiB)** | **`26699fa0`** | **16.72** | **74.1%** | **95.7%** | **8.62 MiB** | **109.3 tok/s** (`61.5 tok/s` Split 16/8) | — |

*Note*: Both models passed `bgustssm eval` `100%` (`5/5`) with strict constant O(1) state memory (`state_memory_constant = true`).

---

## 4. Heterogeneous Unified-Memory Split Engine (`cudaHostAllocMapped` + Multi-Core AVX-512)

Evaluated on `models/phi-3.5-mini-revmamba2-q4.bssm` (**3.8B parameters**, 32 layers, `d_model = 3072`, 2.38 GiB on disk, `bgustssm@49ed38d`). Instead of PCIe weight paging (~74 MB/layer), the split engine transfers only the **12 KB `h[3072]` activation vector** per token across zero-copy `cudaHostAllocMapped` DDR5 memory and executes tail layers in-place on a persistent 6-core AVX-512 `MatvecPool`.

| Execution Mode (`Phi-3.5-mini 3.8B Q4_0`) | GPU Layers | CPU Layers | VRAM Weights | PCIe Bridge / tok | Throughput ↑ | Speedup vs Pager |
|---|---:|---:|---:|---:|---:|---:|
| `WeightPager` (3-tier PCIe, `1024 MiB` budget) | Paged | 0 | ≤ 1.00 GiB | ~2.38 GiB | 0.49 tok/s | 1.0× |
| Pure CPU (`bgustssm` C11 AVX-512, 6 cores) | 0 | 32 | 0 MiB | 0 B | 5.12 tok/s | 10.4× |
| **Heterogeneous Split (`--gpu-layers 16`)** | **16** | **16** | **1.16 GiB** | **12 KB** | **11.88 tok/s** | **24.3×** |
| **Heterogeneous Split (`--gpu-layers 24`)** | **24** | **8** | **1.75 GiB** | **12 KB** | **18.17 tok/s** | **37.2×** |
| CUDA Resident (`--device cuda`) | 32 | 0 | 2.38 GiB | 0 B | 29.56 tok/s | 60.3× |

---

## 5. Non-Linear SOTA Quantization: `IQ4_XS` (4.25 bpw) + Native `imatrix`

Evaluated on `SmolLM2-135M-Hybrid-1:8` (30 layers, `bgustssm@7e4add9`) with zero-leakage `imatrix` calibration on Rust code (`0001_src_admin.rs`, 256 tokens) and perplexity measured on held-out English prose (`0000_general_prose.txt`, 775 evaluated tokens).

| Quantization | `.bssm` Disk Size | VRAM Weights | `down_proj` RMSE vs `Q8_0` | PPL (CUDA) ↓ | Throughput (RTX 4050) | CPU vs CUDA `mean_nll` Δ |
|---|---:|---:|---:|---:|---:|---:|
| `Q8_0` (8.50 bpw) | 193.2 MB | — | 0.0000 | 307.29 | 324.6 tok/s (ppl) | — |
| `Q4_0` (4.50 bpw) | 102.1 MB | 96.4 MiB | 0.0195 | 347.74 | 375.8 tok/s (`bench`) | — |
| `IQ4_XS` uniform (`w = 1`) | **101.2 MB** | **95.6 MiB** | 0.0152 (-22%) | 462.01 | — | — |
| `IQ4_XS` (`w = σ² + x²`) | **101.2 MB** | **95.6 MiB** | **0.0150 (-23%)** | 404.44 (-12.5%) | — | — |
| **`IQ4_XS` + `imatrix` (zero-leakage)** | **101.2 MB** | **95.6 MiB** | **-23%** | **351.93 (-23.8%)** | **342.7 tok/s** (`bench`) / **150.8 tok/s** (`Split 16/14`) | **`5.5e-8`** |

*Note*: On larger architectures with `d_model % 256 == 0` (`Qwen2.5-1.5B`, `Phi-3.5-mini`, `Llama-3-8B`), 100% of heavy 2D projections pack into `IQ4_XS` (4.25 bpw vs 4.50 bpw `Q4_0`), increasing both VRAM savings and quantization fidelity.

---

## 6. Reproducible Comparison vs. `llama.cpp`

Run the automated benchmark script to compare `bgustssm` (CPU AVX-512, CUDA `sm_89`, and Heterogeneous Split) against `llama-bench` on identical hardware:

```bash
./scripts/bench_vs_llamacpp.sh \
  --bssm models/phi-3.5-mini-revmamba2-q4.bssm \
  --steps 200 \
  --gpu-layers 24 \
  --out-md docs/benchmarks_latest.md
```

To export live SurrealDB thesis tables (Markdown & LaTeX):

```bash
python3 scripts/export_thesis_tables.py \
  --surrealdb-url http://127.0.0.1:8000 \
  --format latex \
  --out docs/thesis_tables.tex
```
