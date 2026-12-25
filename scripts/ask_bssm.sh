#!/usr/bin/env bash
# Interactive & one-shot terminal Q&A runner for distilled `.bssm` models
# powered by the native Rust + C11 AVX-512 + CUDA sm_89 `bgustssm` engine.
#
# Examples:
#   ./scripts/ask_bssm.sh "What is Rust and why is it memory safe?"
#   ./scripts/ask_bssm.sh --chat
#   ./scripts/ask_bssm.sh --model models/qwen2.5-0.5b-revmamba2-q4.bssm --max-tokens 96 "Explain Mamba-2"
#   ./scripts/ask_bssm.sh --model models/phi-3.5-mini-revmamba2-q4.bssm --gpu-layers 24 "Explain gravity"
#
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BGUSTSSM_BIN="${BGUSTSSM_BIN:-$ROOT_DIR/target/release/bgustssm}"

MODEL=""
TOKENIZER=""
DEVICE="cuda"
GPU_LAYERS=""
MAX_TOKENS=96
TEMPERATURE="0.4"
TOP_P="0.9"
REPEAT_PENALTY="1.15"
TEMPLATE="auto"
SEED="42"
RAW_PROMPT=0
CHAT_MODE=0
PROMPT_PARTS=()

usage() {
    cat <<'EOF'
Usage: ask_bssm.sh [options] ["your question in natural language"]

Options:
  --model <PATH>          Path to distilled .bssm file (auto-selects latest distilled model if omitted)
  --tokenizer <PATH>      Path to tokenizer.json (auto-detected from model family if omitted)
  --device <cuda|cpu>     Execution backend (default: cuda)
  --gpu-layers <N>        Heterogeneous GPU+CPU AVX-512 split layer count (0..=n_layers on CUDA)
  --max-tokens <N>        Maximum tokens to generate per answer (default: 96)
  --temperature <F>       Sampling temperature; 0.0 = deterministic greedy (default: 0.4)
  --top-p <F>             Nucleus top-p sampling threshold (default: 0.9)
  --repeat-penalty <F>    Repetition penalty over recent tokens (default: 1.15)
  --template <auto|chatml|plain|raw>
                          Prompt format (default: auto -> ChatML for SmolLM2/Qwen2.5)
  --seed <N>              PRNG seed (default: 42)
  --raw                   Shortcut for --template raw
  --chat                  Start an interactive terminal Q&A loop
  -h, --help              Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --model) MODEL="$2"; shift 2 ;;
        --tokenizer) TOKENIZER="$2"; shift 2 ;;
        --device) DEVICE="$2"; shift 2 ;;
        --gpu-layers) GPU_LAYERS="$2"; shift 2 ;;
        --max-tokens) MAX_TOKENS="$2"; shift 2 ;;
        --temperature) TEMPERATURE="$2"; shift 2 ;;
        --top-p) TOP_P="$2"; shift 2 ;;
        --repeat-penalty) REPEAT_PENALTY="$2"; shift 2 ;;
        --template) TEMPLATE="$2"; shift 2 ;;
        --seed) SEED="$2"; shift 2 ;;
        --raw) RAW_PROMPT=1; TEMPLATE="raw"; shift ;;
        --chat) CHAT_MODE=1; shift ;;
        -h|--help) usage; exit 0 ;;
        --) shift; PROMPT_PARTS+=("$@"); break ;;
        -*) echo "Unknown option: $1" >&2; usage; exit 2 ;;
        *) PROMPT_PARTS+=("$1"); shift ;;
    esac
done

if [[ ! -x "$BGUSTSSM_BIN" ]]; then
    echo "Error: bgustssm release binary not found at $BGUSTSSM_BIN" >&2
    echo "Build it with: cargo build --release -p bgustssm --features cuda" >&2
    exit 1
fi

# Auto-select the best available distilled model if --model was omitted
if [[ -z "$MODEL" ]]; then
    for candidate in \
        "$ROOT_DIR/models/qwen2.5-0.5b-hybrid12-q8.bssm" \
        "$ROOT_DIR/models/qwen2.5-0.5b-hybrid12-iq4xs.bssm" \
        "/tmp/smollm2-135m-hybrid18-iq4xs-imatrix.bssm" \
        "/tmp/smollm2-135m-mohawk-hybrid18-q8.bssm" \
        "$ROOT_DIR/models/qwen2.5-0.5b-revmamba2-q4.bssm" \
        "$ROOT_DIR/models/smollm2-135m-revmamba2-q4.bssm"; do
        if [[ -f "$candidate" ]]; then
            MODEL="$candidate"
            break
        fi
    done
fi

if [[ -z "$MODEL" || ! -f "$MODEL" ]]; then
    echo "Error: no .bssm model found. Pass --model <PATH>." >&2
    exit 1
fi

# Auto-detect tokenizer.json matching the model family when --tokenizer was omitted
if [[ -z "$TOKENIZER" ]]; then
    base_lower="$(basename "$MODEL" | tr '[:upper:]' '[:lower:]')"
    if [[ "$base_lower" == *smollm2* ]] && [[ -f "$ROOT_DIR/models/SmolLM2-135M-Instruct/tokenizer.json" ]]; then
        TOKENIZER="$ROOT_DIR/models/SmolLM2-135M-Instruct/tokenizer.json"
    elif [[ "$base_lower" == *qwen*coder* ]] && [[ -f "$ROOT_DIR/models/Qwen2.5-Coder-0.5B-Instruct/tokenizer.json" ]]; then
        TOKENIZER="$ROOT_DIR/models/Qwen2.5-Coder-0.5B-Instruct/tokenizer.json"
    elif [[ "$base_lower" == *qwen* ]] && [[ -f "$ROOT_DIR/models/Qwen2.5-0.5B-Instruct/tokenizer.json" ]]; then
        TOKENIZER="$ROOT_DIR/models/Qwen2.5-0.5B-Instruct/tokenizer.json"
    elif [[ -f "$(dirname "$MODEL")/tokenizer.json" ]]; then
        TOKENIZER="$(dirname "$MODEL")/tokenizer.json"
    fi
fi

if [[ -z "$TOKENIZER" || ! -f "$TOKENIZER" ]]; then
    echo "Error: could not auto-detect tokenizer.json for $MODEL. Pass --tokenizer <PATH>." >&2
    exit 1
fi

run_question() {
    local question="$1"
    local eff_template="$TEMPLATE"
    if [[ "$RAW_PROMPT" -eq 1 ]]; then
        eff_template="raw"
    elif [[ "$eff_template" == "auto" ]]; then
        local m_lower
        m_lower="$(basename "$MODEL" | tr '[:upper:]' '[:lower:]')"
        if [[ "$m_lower" == *smollm2* || "$m_lower" == *qwen* ]]; then
            eff_template="chatml"
        else
            eff_template="plain"
        fi
    fi

    local formatted="$question"
    case "$eff_template" in
        chatml)
            formatted="<|im_start|>user
${question}<|im_end|>
<|im_start|>assistant
"
            ;;
        plain)
            formatted="User: ${question}
Assistant:"
            ;;
        raw)
            formatted="$question"
            ;;
        *)
            echo "Unknown --template '$eff_template' (expected auto|chatml|plain|raw)" >&2
            exit 2
            ;;
    esac

    local args=(
        generate
        --model "$MODEL"
        --tokenizer "$TOKENIZER"
        --prompt "$formatted"
        --max-tokens "$MAX_TOKENS"
        --temperature "$TEMPERATURE"
        --top-p "$TOP_P"
        --repeat-penalty "$REPEAT_PENALTY"
        --seed "$SEED"
        --device "$DEVICE"
        --only-response
    )
    if [[ -n "$GPU_LAYERS" ]]; then
        args+=(--gpu-layers "$GPU_LAYERS")
    fi

    "$BGUSTSSM_BIN" "${args[@]}"
}

if [[ "$CHAT_MODE" -eq 1 || "${#PROMPT_PARTS[@]}" -eq 0 ]]; then
    echo "============================================================"
    echo " B-GUST SSM Terminal Q&A (O(1) Arena | Zero-Python)"
    echo " Model    : $MODEL"
    echo " Tokenizer: $TOKENIZER"
    echo " Device   : $DEVICE${GPU_LAYERS:+ (split gpu_layers=$GPU_LAYERS)}"
    echo " Type 'exit' or 'quit' to stop."
    echo "============================================================"
    while true; do
        printf "\nTu > "
        IFS= read -r line || break
        line="${line#"${line%%[![:space:]]*}"}"
        [[ -z "$line" ]] && continue
        if [[ "$line" == "exit" || "$line" == "quit" ]]; then
            break
        fi
        printf "Modelo > "
        run_question "$line"
    done
else
    QUESTION="${PROMPT_PARTS[*]}"
    run_question "$QUESTION"
fi
