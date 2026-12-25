#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# End-to-End verification of D019 Fase 6 Local-First MLOps pipeline:
#   bgustcli init -> bgustcli bench -> bgustcli perplexity -> bgustcli eval
#   -> bgustforge Quality Gate (422 reject weak, 200 promote strong)
#   -> bgustinfer zero-downtime POST /v1/models/swap
#   -> Neural State Git (/v1/state/commit bf16, /branches, /checkout)
#   -> Prometheus GET /metrics
#   -> bgustcli models rollback + hot-swap restore
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="${ROOT_DIR}/target/release:${PATH}"
if [[ -d /opt/cuda/lib64 ]]; then
  export LD_LIBRARY_PATH="/opt/cuda/lib64:${LD_LIBRARY_PATH:-}"
fi

BGUSTCLI="${ROOT_DIR}/target/release/bgustcli"
BGUSTSSM="${ROOT_DIR}/target/release/bgustssm"
BGUSTFORGE="${ROOT_DIR}/target/release/bgustforge"
BGUSTINFER="${ROOT_DIR}/target/release/bgustinfer"

for bin in "$BGUSTCLI" "$BGUSTSSM" "$BGUSTFORGE" "$BGUSTINFER"; do
  if [[ ! -x "$bin" ]]; then
    echo "ERROR: missing release binary $bin" >&2
    exit 1
  fi
done

MODEL_V1="${E2E_MODEL_V1:-${ROOT_DIR}/models/qwen2.5-0.5b-hybrid12-q8.bssm}"
MODEL_V2="${E2E_MODEL_V2:-${ROOT_DIR}/models/qwen2.5-0.5b-hybrid12-iq4xs.bssm}"
TOKENIZER="${E2E_TOKENIZER:-${ROOT_DIR}/models/Qwen2.5-0.5B-Instruct/tokenizer.json}"
SUITE="${E2E_SUITE:-${ROOT_DIR}/bgustssm/evals/default_suite.json}"
SURREAL_URL="${SURREALDB_ENDPOINT:-http://127.0.0.1:8000}"
SURREAL_USER="${SURREALDB_USER:-root}"
SURREAL_PASS="${SURREALDB_PASS:-root}"
SURREAL_NS="${SURREALDB_NS:-bgust}"
SURREAL_E2E_DB="${E2E_SURREAL_DB:-e2e_phase6}"
DEVICE="${E2E_DEVICE:-cpu}"

FORGE_PORT="${E2E_FORGE_PORT:-18080}"
INFER_PORT="${E2E_INFER_PORT:-18000}"
FORGE_URL="http://127.0.0.1:${FORGE_PORT}"
INFER_URL="http://127.0.0.1:${INFER_PORT}"

TMP_DIR="$(mktemp -d -t bgust-e2e-phase6-XXXXXX)"
FORGE_PID=""
INFER_PID=""

cleanup() {
  local rc=$?
  [[ -n "$FORGE_PID" ]] && kill "$FORGE_PID" 2>/dev/null || true
  [[ -n "$INFER_PID" ]] && kill "$INFER_PID" 2>/dev/null || true
  wait "$FORGE_PID" 2>/dev/null || true
  wait "$INFER_PID" 2>/dev/null || true
  rm -rf "$TMP_DIR"
  exit $rc
}
trap cleanup EXIT

echo "=== [1/8] bgustcli init (portable bgust.toml) ==="
"$BGUSTCLI" init --out "${TMP_DIR}/bgust.toml" --force
grep -q '^\[profile\]' "${TMP_DIR}/bgust.toml"

echo "=== [2/8] bgustcli bench (O(1) arena verification) ==="
BENCH_JSON="$("$BGUSTCLI" bench --config "${TMP_DIR}/bgust.toml" --model "$MODEL_V2" --device "$DEVICE" --steps 16)"
echo "$BENCH_JSON"
echo "$BENCH_JSON" | grep -q '"state_memory_constant": true'

echo "=== [3/8] bgustcli perplexity (bounded corpus) ==="
cat > "${TMP_DIR}/corpus.txt" <<'EOF'
State space models like Mamba-2 maintain constant O(1) recurrent memory regardless of sequence length.
Hybrid architectures combining sliding-window attention and SSM layers preserve high recall with low VRAM.
B-GUST Ecosystem provides local-first distillation, quantization, evaluation, and zero-downtime hot-swap in Rust.
EOF
PPL_OUT="${TMP_DIR}/ppl.json"
SURREALDB_NS="$SURREAL_NS" SURREALDB_DB="$SURREAL_E2E_DB" \
  "$BGUSTCLI" perplexity \
  --config "${TMP_DIR}/bgust.toml" \
  --model "$MODEL_V2" \
  --tokenizer "$TOKENIZER" \
  --corpus "${TMP_DIR}/corpus.txt" \
  --device "$DEVICE" \
  --max-tokens 64 \
  --surrealdb-url "$SURREAL_URL" \
  --experiment "e2e-phase6" \
  --out "$PPL_OUT"
MEASURED_PPL="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(round(float(d["perplexity"]), 4))' "$PPL_OUT")"
echo "Measured perplexity: ${MEASURED_PPL}"

echo "=== [4/8] bgustcli eval (evaluation suite + SurrealDB sink) ==="
EVAL_OUT="${TMP_DIR}/eval.json"
SURREALDB_NS="$SURREAL_NS" SURREALDB_DB="$SURREAL_E2E_DB" \
  "$BGUSTCLI" eval \
  --config "${TMP_DIR}/bgust.toml" \
  --suite "$SUITE" \
  --model "$MODEL_V2" \
  --tokenizer "$TOKENIZER" \
  --device "$DEVICE" \
  --surrealdb-url "$SURREAL_URL" \
  --experiment "e2e-phase6" \
  --out "$EVAL_OUT"
MEASURED_PASS="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(round(float(d["pass_rate"]), 4))' "$EVAL_OUT")"
echo "Measured eval pass_rate: ${MEASURED_PASS}"

echo "=== [5/8] Verify SurrealDB & mint ephemeral HS256 JWT ==="
if ! curl -sf "${SURREAL_URL}/health" >/dev/null 2>&1; then
  echo "ERROR: SurrealDB is not reachable at ${SURREAL_URL}" >&2
  exit 1
fi

export JWT_SECRET="e2e-phase6-ephemeral-secret-32bytes-$(date +%s)"
export BGUST_API_TOKEN="$(python3 - "$JWT_SECRET" <<'PY'
import base64, hashlib, hmac, json, sys, time, uuid
secret = sys.argv[1].encode()
now = int(time.time())
def b64(obj):
    return base64.urlsafe_b64encode(json.dumps(obj, separators=(",", ":")).encode()).rstrip(b"=").decode()
header = b64({"alg": "HS256", "typ": "JWT"})
payload = b64({
    "sub": "e2e-phase6",
    "iat": now,
    "exp": now + 3600,
    "jti": str(uuid.uuid4()),
    "client_id": "bgust-e2e",
    "project_id": "phase6",
    "scope": ["admin"],
})
sig = base64.urlsafe_b64encode(hmac.new(secret, f"{header}.{payload}".encode(), hashlib.sha256).digest()).rstrip(b"=").decode()
print(f"{header}.{payload}.{sig}")
PY
)"

# Seed isolated E2E SurrealDB database with v1 baseline, weak challenger, and measured strong challenger
BASELINE_PASS="$(python3 -c "print(round(max(0.0, ${MEASURED_PASS} - 0.05), 4))")"
BASELINE_PPL="$(python3 -c "print(round(${MEASURED_PPL} + 5.0, 4))")"
WEAK_PASS="$(python3 -c "print(round(max(0.0, ${BASELINE_PASS} - 0.25), 4))")"
WEAK_PPL="$(python3 -c "print(round(${BASELINE_PPL} + 25.0, 4))")"

SQL_SEED="DEFINE NAMESPACE IF NOT EXISTS ${SURREAL_NS}; USE NS ${SURREAL_NS}; DEFINE DATABASE IF NOT EXISTS ${SURREAL_E2E_DB}; USE DB ${SURREAL_E2E_DB};
DELETE mlops_champion; DELETE mlops_champion_history; DELETE mlops_eval; DELETE mlops_run;
CREATE mlops_run SET run_id = 'e2e-run-01', model = 'qwen2.5-0.5b-hybrid12-iq4xs', started_at = time::now();
CREATE mlops_eval SET model = 'qwen2.5-0.5b-v1', eval_pass_rate = ${BASELINE_PASS}, perplexity = ${BASELINE_PPL}, created_at = time::now();
CREATE mlops_eval SET model = 'qwen2.5-0.5b-weak', eval_pass_rate = ${WEAK_PASS}, perplexity = ${WEAK_PPL}, created_at = time::now();
CREATE mlops_eval SET model = 'qwen2.5-0.5b-hybrid12-iq4xs', eval_pass_rate = ${MEASURED_PASS}, perplexity = ${MEASURED_PPL}, created_at = time::now();"

curl -sf -X POST "${SURREAL_URL}/sql" \
  -u "${SURREAL_USER}:${SURREAL_PASS}" \
  -H "Accept: application/json" \
  --data-binary "$SQL_SEED" >/dev/null

echo "=== [6/8] Start isolated bgustforge (:${FORGE_PORT}) + bgustinfer (:${INFER_PORT}) ==="
BGUST_FORGE_PORT="$FORGE_PORT" \
SURREALDB_ENDPOINT="$SURREAL_URL" \
SURREAL_NAMESPACE="$SURREAL_NS" \
SURREAL_DATABASE="$SURREAL_E2E_DB" \
SURREALDB_USER="$SURREAL_USER" \
SURREALDB_PASS="$SURREAL_PASS" \
JWT_SECRET="$JWT_SECRET" \
  "$BGUSTFORGE" > "${TMP_DIR}/forge.log" 2>&1 &
FORGE_PID=$!

JWT_SECRET="$JWT_SECRET" \
  "$BGUSTINFER" \
    --port "$INFER_PORT" \
    --backend bgustssm \
    --bssm-model "$MODEL_V1" \
    --tokenizer "$TOKENIZER" > "${TMP_DIR}/infer.log" 2>&1 &
INFER_PID=$!

for svc_url in "${FORGE_URL}/health" "${INFER_URL}/health"; do
  ready=0
  for _ in $(seq 1 40); do
    if curl -sf "$svc_url" >/dev/null 2>&1; then
      ready=1
      break
    fi
    sleep 0.25
  done
  if [[ "$ready" -ne 1 ]]; then
    echo "ERROR: service failed readiness at $svc_url" >&2
    cat "${TMP_DIR}/forge.log" "${TMP_DIR}/infer.log" >&2 || true
    exit 1
  fi
done
echo "Both bgustforge and bgustinfer are UP."

echo "=== [7/8] Quality Gate (promote v1 -> reject weak 422 -> promote v2 + hot-swap) ==="
"$BGUSTCLI" models runs --forge-url "$FORGE_URL"
"$BGUSTCLI" models promote qwen2.5-0.5b-v1 --forge-url "$FORGE_URL"

if "$BGUSTCLI" models promote qwen2.5-0.5b-weak --forge-url "$FORGE_URL" 2>"${TMP_DIR}/weak.err"; then
  echo "ERROR: weak challenger should have been rejected by Quality Gate!" >&2
  exit 1
else
  echo "✔ Quality Gate rejected weak challenger as expected:"
  cat "${TMP_DIR}/weak.err"
fi

"$BGUSTCLI" models compare --challenger qwen2.5-0.5b-hybrid12-iq4xs --forge-url "$FORGE_URL"
"$BGUSTCLI" models promote qwen2.5-0.5b-hybrid12-iq4xs \
  --forge-url "$FORGE_URL" \
  --swap "$MODEL_V2" \
  --tokenizer "$TOKENIZER" \
  --infer-url "$INFER_URL"

echo "=== [8/8] Neural State Git (BF16) + Prometheus /metrics + Rollback ==="
COMMIT_RESP="$(curl -sf -X POST "${INFER_URL}/v1/state/commit" \
  -H "Authorization: Bearer ${BGUST_API_TOKEN}" \
  -H "Content-Type: application/json" \
  -d '{"branch":"e2e-bf16","note":"phase6 e2e checkpoint","precision":"bf16","stochastic_seed":42}')"
echo "State commit: ${COMMIT_RESP}"
echo "$COMMIT_RESP" | grep -q '"compression_ratio":2.0'

BRANCHES_RESP="$(curl -sf "${INFER_URL}/v1/state/branches" \
  -H "Authorization: Bearer ${BGUST_API_TOKEN}")"
echo "State branches: ${BRANCHES_RESP}"
echo "$BRANCHES_RESP" | grep -q '"e2e-bf16"'

CHECKOUT_RESP="$(curl -sf -X POST "${INFER_URL}/v1/state/checkout" \
  -H "Authorization: Bearer ${BGUST_API_TOKEN}" \
  -H "Content-Type: application/json" \
  -d '{"branch":"e2e-bf16"}')"
echo "State checkout: ${CHECKOUT_RESP}"

PROFILE_RESP="$(curl -sf "${INFER_URL}/v1/context/profile" \
  -H "Authorization: Bearer ${BGUST_API_TOKEN}")"
echo "Context profile: ${PROFILE_RESP}"
echo "$PROFILE_RESP" | grep -q '"recommended_action"'

REAP_RESP="$(curl -sf -X POST "${INFER_URL}/v1/state/reap" \
  -H "Authorization: Bearer ${BGUST_API_TOKEN}" \
  -H "Content-Type: application/json" \
  -d '{"memory_pressure":0.70}')"
echo "State reap: ${REAP_RESP}"
echo "$REAP_RESP" | grep -q '"memory_pressure"'

METRICS_BODY="$(curl -sf "${INFER_URL}/metrics")"
echo "$METRICS_BODY" | head -n 12
echo "$METRICS_BODY" | grep -q '# TYPE '

"$BGUSTCLI" models rollback qwen2.5-0.5b-hybrid12-iq4xs \
  --forge-url "$FORGE_URL" \
  --swap "$MODEL_V1" \
  --tokenizer "$TOKENIZER" \
  --infer-url "$INFER_URL"

echo "=== ✔ E2E FASE 6 COMPLETADO AL 100% ==="
