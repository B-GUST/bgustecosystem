#!/usr/bin/env bash
# Reproducible benchmark harness: bgustssm (CPU AVX-512 / CUDA sm_89 / Split)
# vs. llama.cpp (`llama-bench`, optional when installed in $PATH).
#
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

set -euo pipefail

BSSM_MODEL=""
GGUF_MODEL=""
STEPS=200
GPU_LAYERS=""
OUT_JSON=""
OUT_MD=""
BGUSTSSM_BIN="${BGUSTSSM_BIN:-./target/release/bgustssm}"

usage() {
    cat <<'EOF'
Usage: bench_vs_llamacpp.sh --bssm <MODEL.bssm> [options]

Options:
  --bssm <PATH>        Path to .bssm model (required)
  --gguf <PATH>        Optional .gguf model to benchmark with llama-bench
  --steps <N>          Generation steps per run (default: 200)
  --gpu-layers <N>     Optional split GPU layers for bgustssm heterogeneous split
  --out-json <PATH>    Write combined JSON benchmark report
  --out-md <PATH>      Write Markdown summary table
  -h, --help           Show this help
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --bssm) BSSM_MODEL="$2"; shift 2 ;;
        --gguf) GGUF_MODEL="$2"; shift 2 ;;
        --steps) STEPS="$2"; shift 2 ;;
        --gpu-layers) GPU_LAYERS="$2"; shift 2 ;;
        --out-json) OUT_JSON="$2"; shift 2 ;;
        --out-md) OUT_MD="$2"; shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) echo "Unknown argument: $1" >&2; usage; exit 2 ;;
    esac
done

if [[ -z "$BSSM_MODEL" || ! -f "$BSSM_MODEL" ]]; then
    echo "Error: --bssm must point to an existing .bssm file" >&2
    exit 1
fi

if [[ ! -x "$BGUSTSSM_BIN" ]]; then
    echo "Error: bgustssm binary not found at $BGUSTSSM_BIN (build with: cargo build --release -p bgustssm --features cuda)" >&2
    exit 1
fi

CPU_JSON="$("$BGUSTSSM_BIN" bench --model "$BSSM_MODEL" --steps "$STEPS" --device cpu)"
CUDA_JSON="null"
SPLIT_JSON="null"
LLAMA_TPS="n/a"

if "$BGUSTSSM_BIN" bench --model "$BSSM_MODEL" --steps 4 --device cuda >/dev/null 2>&1; then
    CUDA_JSON="$("$BGUSTSSM_BIN" bench --model "$BSSM_MODEL" --steps "$STEPS" --device cuda)"
    if [[ -n "$GPU_LAYERS" ]]; then
        SPLIT_JSON="$("$BGUSTSSM_BIN" bench --model "$BSSM_MODEL" --steps "$STEPS" --device cuda --gpu-layers "$GPU_LAYERS")"
    fi
fi

if [[ -n "$GGUF_MODEL" && -f "$GGUF_MODEL" ]] && command -v llama-bench >/dev/null 2>&1; then
    LLAMA_OUT="$(llama-bench -m "$GGUF_MODEL" -p 0 -n "$STEPS" -o json 2>/dev/null || true)"
    if [[ -n "$LLAMA_OUT" ]]; then
        LLAMA_TPS="$(python3 -c 'import json,sys; d=json.loads(sys.stdin.read()); print(f"{d[0].get(\"avg_ts\",0):.2f}")' <<<"$LLAMA_OUT" 2>/dev/null || echo "n/a")"
    fi
fi

python3 - "$BSSM_MODEL" "$STEPS" "$LLAMA_TPS" "$OUT_JSON" "$OUT_MD" <<PYEOF
import json, os, platform, sys
from datetime import datetime, timezone

bssm_model, steps, llama_tps, out_json, out_md = sys.argv[1:6]
cpu = json.loads("""$CPU_JSON""")
cuda = json.loads("""$CUDA_JSON""")
split = json.loads("""$SPLIT_JSON""")

rows = [
    {
        "engine": "bgustssm (CPU)",
        "backend": cpu.get("backend", "cpu"),
        "quant": cpu.get("quant", "?"),
        "tokens_per_sec": round(float(cpu.get("tokens_per_sec", 0.0)), 2),
        "o1_arena_mib": round(float(cpu.get("o1_state_arena_bytes_after", 0)) / (1024 * 1024), 2),
        "constant_o1": bool(cpu.get("state_memory_constant", False)),
    }
]
if isinstance(cuda, dict):
    rows.append({
        "engine": "bgustssm (CUDA Resident)",
        "backend": cuda.get("backend", "cuda"),
        "quant": cuda.get("quant", "?"),
        "tokens_per_sec": round(float(cuda.get("tokens_per_sec", 0.0)), 2),
        "o1_arena_mib": round(float(cuda.get("o1_state_arena_bytes_after", 0)) / (1024 * 1024), 2),
        "constant_o1": bool(cuda.get("state_memory_constant", False)),
    })
if isinstance(split, dict):
    rows.append({
        "engine": f"bgustssm (Split {split.get('gpu_layers')}/{split.get('cpu_layers')})",
        "backend": split.get("backend", "split"),
        "quant": split.get("quant", "?"),
        "tokens_per_sec": round(float(split.get("tokens_per_sec", 0.0)), 2),
        "o1_arena_mib": round(float(split.get("o1_state_arena_bytes_after", 0)) / (1024 * 1024), 2),
        "constant_o1": bool(split.get("state_memory_constant", False)),
    })

rows.append({
    "engine": "llama.cpp (llama-bench)",
    "backend": "external" if llama_tps != "n/a" else "not installed / no --gguf",
    "quant": "gguf",
    "tokens_per_sec": llama_tps,
    "o1_arena_mib": "O(N) KV",
    "constant_o1": False,
})

report = {
    "timestamp_utc": datetime.now(timezone.utc).isoformat(),
    "host": platform.platform(),
    "model": os.path.basename(bssm_model),
    "steps": int(steps),
    "rows": rows,
}

md_lines = [
    f"### Reproducible Benchmark — \`{report['model']}\` ({steps} steps)",
    "",
    "| Engine | Backend | Quant | Throughput (tok/s) | State Arena (MiB) | O(1) Constant |",
    "|---|---|---|---:|---:|:---:|",
]
for r in rows:
    md_lines.append(
        f"| {r['engine']} | {r['backend']} | {r['quant']} | {r['tokens_per_sec']} | {r['o1_arena_mib']} | {r['constant_o1']} |"
    )
md = "\n".join(md_lines) + "\n"

if out_json:
    with open(out_json, "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2)
if out_md:
    with open(out_md, "w", encoding="utf-8") as f:
        f.write(md)

print(md)
PYEOF
