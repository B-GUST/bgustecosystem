#!/usr/bin/env python3
"""Export the `mlops_*` tracking tables from SurrealDB into thesis-ready tables.

Dependency-free (Python 3 standard library only). The script talks to
SurrealDB over its HTTP `POST <url>/sql` endpoint and renders five
publication-ready tables (CSV, Markdown and LaTeX) for a Master's thesis:

* `runs_summary`   -- experiment, short run id, quantization, teacher, key
                      metrics, short corpus SHA-256 and short git SHA.
* `evals_summary`  -- suite, backend, pass rate (%), weighted score,
                      avg tokens/s, avg TTFT (ms), avg repetition ratio and
                      the O(1) state memory constant.
* `model_versions` -- run id, alias, local path and MinIO URI.
* `perplexity_summary`    -- experiment, short run id, backend, corpus name,
                      evaluated tokens, mean NLL, perplexity, bits per byte,
                      tokens/s and the O(1) state memory constant.
* `experiment_leaderboard` -- one row per run joining `mlops_runs`,
                      `mlops_evals` and `mlops_perplexity` on `run_id`,
                      ranked by ascending perplexity and descending pass rate
                      (%); ready to paste into the results chapter.

Expected table shapes (extra columns are ignored; missing optional columns
render as empty cells):

    mlops_runs            (id, experiment, quantization, teacher,
                           corpus_sha256, git_sha)
    mlops_metrics         (run_id, name, value)
    mlops_evals           (run_id, suite, backend, pass_rate, weighted_score,
                           avg_tokens_per_sec, avg_ttft_ms,
                           avg_repetition_ratio, state_memory_constant)
    mlops_model_versions  (run_id, alias, local_path, minio_uri)
    mlops_perplexity      (ppl_id, run_id, experiment, model_path, backend,
                           corpus_path, evaluated_tokens, mean_nll,
                           perplexity, bits_per_byte, tokens_per_sec,
                           state_memory_constant, max_arena_bytes)

`pass_rate` values in the closed interval [0, 1] are interpreted as ratios and
scaled to a percentage; anything larger is already a percentage.

`mlops_perplexity` is queried exactly like the other `mlops_*` tables and a
missing table is tolerated (it renders as an empty table, never an error).

`experiment_leaderboard` performs an inner join on the bare `run_id` key: a
run only appears when it is present in `mlops_runs`, `mlops_evals` and
`mlops_perplexity` at once. When a run has several evaluation rows the one
with the highest pass rate wins, and when it has several perplexity rows the
one with the lowest perplexity wins (ties break on higher `evaluated_tokens`,
then on the corpus name). The `corpus` cell is the base name of
`corpus_path`.

Usage
-----
    # Offline smoke test with synthetic data (no network, no database):
    python3 scripts/export_thesis_tables.py --demo --out-dir /tmp/thesis_export

    # Real export against a live SurrealDB:
    python3 scripts/export_thesis_tables.py --experiment revmamba2 \
        --formats csv,md,tex --out-dir ./thesis_exports

Connection settings come from the environment (`SURREALDB_URL`, `SURREALDB_NS`,
`SURREALDB_DB`, `SURREALDB_USER`, `SURREALDB_PASS`) and can be overridden with
the matching command-line flags.
"""

import argparse
import base64
import csv
import json
import os
import pathlib
import urllib.request

DEFAULT_URL = "http://127.0.0.1:8000"
DEFAULT_NS = "bgust"
DEFAULT_DB = "ecosystem"
DEFAULT_USER = "root"
DEFAULT_PASSWORD = "root"
DEFAULT_OUT_DIR = "./thesis_exports"

SUPPORTED_FORMATS = ("csv", "md", "tex")
SHORT_RUN_ID = 8
SHORT_CORPUS_SHA = 12
SHORT_GIT_SHA = 8

RUNS_HEAD_COLUMNS = ("experiment", "run_id", "quantization", "teacher")
RUNS_TAIL_COLUMNS = ("corpus_sha256", "git_sha")
EVALS_COLUMNS = (
    "suite",
    "backend",
    "pass_rate_%",
    "weighted_score",
    "avg_tokens_per_sec",
    "avg_ttft_ms",
    "avg_repetition_ratio",
    "state_memory_constant",
)
MODEL_VERSIONS_COLUMNS = ("run_id", "alias", "local_path", "minio_uri")
PERPLEXITY_COLUMNS = (
    "experiment",
    "run_id",
    "backend",
    "corpus",
    "evaluated_tokens",
    "mean_nll",
    "perplexity",
    "bits_per_byte",
    "tokens_per_sec",
    "state_memory_constant",
)
LEADERBOARD_COLUMNS = (
    "rank",
    "experiment",
    "run_id",
    "quantization",
    "teacher",
    "backend",
    "corpus",
    "evaluated_tokens",
    "mean_nll",
    "perplexity",
    "bits_per_byte",
    "tokens_per_sec",
    "pass_rate_%",
    "weighted_score",
    "state_memory_constant",
)

METRIC_PRIORITY = (
    "perplexity",
    "accuracy",
    "pass_rate",
    "weighted_score",
    "tokens_per_sec",
    "ttft_ms",
    "repetition_ratio",
    "peak_mem_mib",
)

TEX_MAP = {
    "\\": r"\textbackslash{}",
    "&": r"\&",
    "%": r"\%",
    "$": r"\$",
    "#": r"\#",
    "_": r"\_",
    "{": r"\{",
    "}": r"\}",
    "~": r"\textasciitilde{}",
    "^": r"\textasciicircum{}",
}


# --------------------------------------------------------------------------
# Synthetic dataset used by --demo (validates rendering without any network)
# --------------------------------------------------------------------------
DEMO_RUNS = [
    {
        "id": "mlops_runs:8f2a1c4d9be0",
        "experiment": "revmamba2-q4",
        "quantization": "Q4_0",
        "teacher": "Qwen2.5-Coder-0.5B-Instruct",
        "corpus_sha256": "d2f4a1b8c9e07f3a5b6c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f60718293a4b5c6",
        "git_sha": "96e609c1f2b3a4c5d6e7f8091a2b3c4d5e6f7081",
    },
    {
        "id": "mlops_runs:1c7b30e5a2d4",
        "experiment": "revmamba2-q4",
        "quantization": "Q8_0",
        "teacher": "SmolLM2-135M-Instruct",
        "corpus_sha256": "0a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f9",
        "git_sha": "5d32d1c0a9b8c7d6e5f40321a9b8c7d6e5f40321",
    },
    {
        "id": "mlops_runs:aa42e7f1c608",
        "experiment": "revmamba2-q8",
        "quantization": "Q8_0",
        "teacher": "Phi-3.5-mini-instruct",
        "corpus_sha256": "f0e1d2c3b4a5968778695a4b3c2d1e0ff0e1d2c3b4a5968778695a4b3c2d1e0f",
        "git_sha": "99f881e2c3d4e5f607182930a4b5c6d7e8f90123",
    },
]

DEMO_METRICS = [
    {"run_id": "mlops_runs:8f2a1c4d9be0", "name": "perplexity", "value": 8.42},
    {"run_id": "mlops_runs:8f2a1c4d9be0", "name": "tokens_per_sec", "value": 139.8},
    {"run_id": "mlops_runs:8f2a1c4d9be0", "name": "ttft_ms", "value": 42.5},
    {"run_id": "mlops_runs:8f2a1c4d9be0", "name": "repetition_ratio", "value": 0.031},
    {"run_id": "mlops_runs:1c7b30e5a2d4", "name": "perplexity", "value": 11.87},
    {"run_id": "mlops_runs:1c7b30e5a2d4", "name": "tokens_per_sec", "value": 58.1},
    {"run_id": "mlops_runs:1c7b30e5a2d4", "name": "ttft_ms", "value": 27.9},
    {"run_id": "mlops_runs:1c7b30e5a2d4", "name": "repetition_ratio", "value": 0.044},
    {"run_id": "mlops_runs:aa42e7f1c608", "name": "perplexity", "value": 6.05},
    {"run_id": "mlops_runs:aa42e7f1c608", "name": "tokens_per_sec", "value": 29.6},
    {"run_id": "mlops_runs:aa42e7f1c608", "name": "ttft_ms", "value": 88.3},
    {"run_id": "mlops_runs:aa42e7f1c608", "name": "repetition_ratio", "value": 0.027},
]

DEMO_EVALS = [
    {
        "run_id": "mlops_runs:8f2a1c4d9be0",
        "suite": "default_suite",
        "backend": "cuda-resident",
        "pass_rate": 0.94,
        "weighted_score": 0.91,
        "avg_tokens_per_sec": 139.8,
        "avg_ttft_ms": 42.5,
        "avg_repetition_ratio": 0.031,
        "state_memory_constant": 3271424,
    },
    {
        "run_id": "mlops_runs:1c7b30e5a2d4",
        "suite": "default_suite",
        "backend": "cpu-avx512",
        "pass_rate": 0.88,
        "weighted_score": 0.84,
        "avg_tokens_per_sec": 58.1,
        "avg_ttft_ms": 27.9,
        "avg_repetition_ratio": 0.044,
        "state_memory_constant": 3271424,
    },
    {
        "run_id": "mlops_runs:aa42e7f1c608",
        "suite": "safety_suite",
        "backend": "cuda-paged",
        "pass_rate": 1.0,
        "weighted_score": 0.97,
        "avg_tokens_per_sec": 3.53,
        "avg_ttft_ms": 121.4,
        "avg_repetition_ratio": 0.019,
        "state_memory_constant": 14942208,
    },
]

DEMO_MODEL_VERSIONS = [
    {
        "run_id": "mlops_runs:8f2a1c4d9be0",
        "alias": "qwen2.5-coder-0.5b-revmamba2-q4",
        "local_path": "$BGUST_ROOT/models/qwen2.5-coder-0.5b-revmamba2-q4.bssm",
        "minio_uri": "s3://bgust-models/qwen2.5-coder-0.5b-revmamba2-q4.bssm",
    },
    {
        "run_id": "mlops_runs:1c7b30e5a2d4",
        "alias": "smollm2-135m-revmamba2-q8",
        "local_path": "$BGUST_ROOT/models/smollm2-135m-revmamba2-q8.bssm",
        "minio_uri": "s3://bgust-models/smollm2-135m-revmamba2-q8.bssm",
    },
    {
        "run_id": "mlops_runs:aa42e7f1c608",
        "alias": "phi-3.5-mini-revmamba2-q8",
        "local_path": "$BGUST_ROOT/models/phi-3.5-mini-revmamba2-q8.bssm",
        "minio_uri": "s3://bgust-models/phi-3.5-mini-revmamba2-q8.bssm",
    },
]

# Two corpora for the first run exercise the "lowest perplexity wins" rule
# used by the consolidated leaderboard.
DEMO_PERPLEXITY = [
    {
        "ppl_id": "mlops_perplexity:7c3f21ab90d4",
        "run_id": "mlops_runs:8f2a1c4d9be0",
        "experiment": "revmamba2-q4",
        "model_path": "$BGUST_ROOT/models/qwen2.5-coder-0.5b-revmamba2-q4.bssm",
        "backend": "cuda-resident",
        "corpus_path": "$BGUST_ROOT/data/eval_corpus.jsonl",
        "evaluated_tokens": 65536,
        "mean_nll": 2.1306,
        "perplexity": 8.42,
        "bits_per_byte": 0.4735,
        "tokens_per_sec": 139.8,
        "state_memory_constant": 3271424,
        "max_arena_bytes": 33554432,
    },
    {
        "ppl_id": "mlops_perplexity:b52d9e04c1f7",
        "run_id": "mlops_runs:8f2a1c4d9be0",
        "experiment": "revmamba2-q4",
        "model_path": "$BGUST_ROOT/models/qwen2.5-coder-0.5b-revmamba2-q4.bssm",
        "backend": "cuda-resident",
        "corpus_path": "$BGUST_ROOT/data/code_corpus.jsonl",
        "evaluated_tokens": 32768,
        "mean_nll": 2.2925,
        "perplexity": 9.9,
        "bits_per_byte": 0.5095,
        "tokens_per_sec": 137.2,
        "state_memory_constant": 3271424,
        "max_arena_bytes": 33554432,
    },
    {
        "ppl_id": "mlops_perplexity:3e8a56d2b9c1",
        "run_id": "mlops_runs:1c7b30e5a2d4",
        "experiment": "revmamba2-q4",
        "model_path": "$BGUST_ROOT/models/smollm2-135m-revmamba2-q8.bssm",
        "backend": "cpu-avx512",
        "corpus_path": "$BGUST_ROOT/data/eval_corpus.jsonl",
        "evaluated_tokens": 65536,
        "mean_nll": 2.474,
        "perplexity": 11.87,
        "bits_per_byte": 0.5498,
        "tokens_per_sec": 58.1,
        "state_memory_constant": 3271424,
        "max_arena_bytes": 33554432,
    },
    {
        "ppl_id": "mlops_perplexity:c9f402e7a6b3",
        "run_id": "mlops_runs:aa42e7f1c608",
        "experiment": "revmamba2-q8",
        "model_path": "$BGUST_ROOT/models/phi-3.5-mini-revmamba2-q8.bssm",
        "backend": "cuda-paged",
        "corpus_path": "$BGUST_ROOT/data/eval_corpus.jsonl",
        "evaluated_tokens": 131072,
        "mean_nll": 1.8001,
        "perplexity": 6.05,
        "bits_per_byte": 0.4,
        "tokens_per_sec": 29.6,
        "state_memory_constant": 14942208,
        "max_arena_bytes": 67108864,
    },
]


# --------------------------------------------------------------------------
# Value helpers
# --------------------------------------------------------------------------
def record_key(value):
    """Return the bare record key of a SurrealDB id like `mlops_runs:abc`."""
    text = "" if value is None else str(value)
    return text.rsplit(":", 1)[-1]


def short(value, length):
    """Truncate a long identifier/SHA to `length` characters."""
    text = "" if value is None else str(value)
    return text[:length]


def corpus_name(value):
    """Base name of a corpus path (`$ROOT/data/x.jsonl` -> `x.jsonl`)."""
    text = "" if value is None else str(value).replace("\\", "/")
    return text.rsplit("/", 1)[-1]


def number_value(value):
    """Return `value` as a float, or None when it is missing or non-numeric."""
    try:
        return float(value)
    except (TypeError, ValueError):
        return None


def pass_rate_number(value):
    """Return a pass rate as a float percentage, or None when absent."""
    if value is None or value == "":
        return None
    number = float(value)
    if 0.0 <= number <= 1.0:
        number *= 100.0
    return number


def as_percent(value):
    """Normalise a pass rate to a percentage (values <= 1 are ratios)."""
    number = pass_rate_number(value)
    return "" if number is None else round(number, 2)


def format_value(value):
    """Render a cell: trimmed decimals for floats, plain text otherwise."""
    if value is None:
        return ""
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, float):
        if value == int(value) and abs(value) < 1e15:
            return str(int(value))
        return ("%.4f" % value).rstrip("0").rstrip(".")
    return str(value)


def tex_escape(value):
    """Escape LaTeX special characters in a single pass."""
    return "".join(TEX_MAP.get(char, char) for char in format_value(value))


def sql_string(value):
    """Quote a value as a SurrealQL single-quoted string literal."""
    return "'" + str(value).replace("'", "\\'") + "'"


# --------------------------------------------------------------------------
# SurrealDB HTTP access
# --------------------------------------------------------------------------
def surreal_query(url, ns, db, user, password, query, timeout):
    """Run a SurrealQL statement through `POST <url>/sql` and return rows."""
    endpoint = url.rstrip("/") + "/sql"
    request = urllib.request.Request(endpoint, data=query.encode("utf-8"), method="POST")
    request.add_header("Accept", "application/json")
    request.add_header("Content-Type", "text/plain; charset=utf-8")
    request.add_header("Surreal-NS", ns)
    request.add_header("Surreal-DB", db)
    if user:
        token = base64.b64encode(("%s:%s" % (user, password)).encode("utf-8")).decode("ascii")
        request.add_header("Authorization", "Basic " + token)
    with urllib.request.urlopen(request, timeout=timeout) as response:
        payload = json.loads(response.read().decode("utf-8"))
    if not isinstance(payload, list):
        raise ValueError("unexpected SurrealDB response shape: %r" % (type(payload).__name__,))
    rows = []
    for statement in payload:
        status = statement.get("status", "")
        if status not in ("OK", "NONE"):
            err_msg = statement.get("detail") or statement.get("result") or ""
            if "does not exist" in str(err_msg).lower():
                continue
            raise ValueError("SurrealDB statement failed (%s): %s" % (status, err_msg))
        result = statement.get("result", [])
        if isinstance(result, list):
            rows.extend(result)
    return rows


def fetch_tables(connection, experiment):
    """Fetch the five `mlops_*` tables, optionally filtered by experiment.

    A missing table (including `mlops_perplexity`) is tolerated by
    `surreal_query` and simply yields an empty list of rows.
    """
    url, ns, db, user, password, timeout = connection
    if experiment:
        where = " WHERE experiment = %s" % sql_string(experiment)
    else:
        where = ""
    runs = surreal_query(url, ns, db, user, password, "SELECT * FROM mlops_runs%s;" % where, timeout)
    run_ids = {record_key(row.get("run_id") or row.get("id")) for row in runs}

    def keep(row):
        return record_key(row.get("run_id")) in run_ids

    metrics = [row for row in surreal_query(url, ns, db, user, password, "SELECT * FROM mlops_metrics;", timeout) if keep(row)]
    model_versions = [
        row
        for row in surreal_query(url, ns, db, user, password, "SELECT * FROM mlops_model_versions;", timeout)
        if keep(row)
    ]
    evals_query = "SELECT * FROM mlops_evals;"
    evals = surreal_query(url, ns, db, user, password, evals_query, timeout)
    perplexity = surreal_query(url, ns, db, user, password, "SELECT * FROM mlops_perplexity%s;" % where, timeout)
    return runs, metrics, evals, model_versions, perplexity


# --------------------------------------------------------------------------
# Table builders
# --------------------------------------------------------------------------
def metric_columns(metrics):
    """Ordered union of metric names: priority list first, then the rest."""
    seen = []
    for row in metrics:
        name = row.get("name") or row.get("metric")
        if name and name not in seen:
            seen.append(name)
    ordered = [name for name in METRIC_PRIORITY if name in seen]
    ordered.extend(sorted(name for name in seen if name not in METRIC_PRIORITY))
    return ordered


def build_runs_summary(runs, metrics):
    """(columns, rows) for `runs_summary`."""
    names = metric_columns(metrics)
    by_run = {}
    for row in metrics:
        m_name = row.get("name") or row.get("metric")
        if m_name:
            by_run.setdefault(record_key(row.get("run_id")), {})[m_name] = row.get("value")
    columns = list(RUNS_HEAD_COLUMNS) + names + list(RUNS_TAIL_COLUMNS)
    rows = []
    for run in runs:
        raw_run_id = record_key(run.get("run_id") or run.get("id"))
        values = {
            "experiment": run.get("experiment", ""),
            "run_id": short(raw_run_id, SHORT_RUN_ID),
            "quantization": run.get("quantization") or run.get("quant", ""),
            "teacher": run.get("teacher") or run.get("teacher_dir", ""),
            "corpus_sha256": short(run.get("corpus_sha256", ""), SHORT_CORPUS_SHA),
            "git_sha": short(run.get("git_sha", ""), SHORT_GIT_SHA),
        }
        summary_map = run.get("summary_metrics") if isinstance(run.get("summary_metrics"), dict) else {}
        for name in names:
            val = by_run.get(raw_run_id, {}).get(name)
            if val is None:
                val = summary_map.get(name, "")
            values[name] = val
        rows.append([format_value(values[column]) for column in columns])
    return columns, rows


def build_evals_summary(evals):
    """(columns, rows) for `evals_summary`."""
    rows = []
    for row in evals:
        rows.append(
            [
                format_value(row.get("suite") or row.get("suite_name", "")),
                format_value(row.get("backend", "")),
                format_value(as_percent(row.get("pass_rate"))),
                format_value(row.get("weighted_score", "")),
                format_value(row.get("avg_tokens_per_sec", "")),
                format_value(row.get("avg_ttft_ms", "")),
                format_value(row.get("avg_repetition_ratio", "")),
                format_value(row.get("state_memory_constant", "")),
            ]
        )
    return list(EVALS_COLUMNS), rows


def build_model_versions(versions):
    """(columns, rows) for `model_versions`."""
    rows = []
    for row in versions:
        rows.append(
            [
                format_value(row.get("run_id", "")),
                format_value(row.get("alias", "")),
                format_value(row.get("local_path") or row.get("artifact_path", "")),
                format_value(row.get("minio_uri", "")),
            ]
        )
    return list(MODEL_VERSIONS_COLUMNS), rows


def _perplexity_sort_key(row):
    """Lower perplexity first, then more evaluated tokens, then corpus name."""
    perplexity = number_value(row.get("perplexity"))
    tokens = number_value(row.get("evaluated_tokens")) or 0.0
    return (float("inf") if perplexity is None else perplexity, -tokens, corpus_name(row.get("corpus_path")))


def _eval_sort_key(row):
    """Higher pass rate first, then higher weighted score, then suite name."""
    pass_rate = pass_rate_number(row.get("pass_rate"))
    score = number_value(row.get("weighted_score")) or 0.0
    suite = str(row.get("suite") or row.get("suite_name") or "")
    return (float("-inf") if pass_rate is None else pass_rate, score, suite)


def build_perplexity_summary(perplexity):
    """(columns, rows) for `perplexity_summary` (one row per perplexity record).

    Sorted by experiment and then by ascending perplexity; `run_id` is the
    short record key and `corpus` is the base name of `corpus_path`.
    """
    ordered = sorted(perplexity, key=lambda row: (str(row.get("experiment") or ""), _perplexity_sort_key(row)))
    rows = []
    for row in ordered:
        rows.append(
            [
                format_value(row.get("experiment", "")),
                format_value(short(record_key(row.get("run_id")), SHORT_RUN_ID)),
                format_value(row.get("backend", "")),
                format_value(corpus_name(row.get("corpus_path"))),
                format_value(row.get("evaluated_tokens", "")),
                format_value(row.get("mean_nll", "")),
                format_value(row.get("perplexity", "")),
                format_value(row.get("bits_per_byte", "")),
                format_value(row.get("tokens_per_sec", "")),
                format_value(row.get("state_memory_constant", "")),
            ]
        )
    return list(PERPLEXITY_COLUMNS), rows


def build_experiment_leaderboard(runs, evals, perplexity):
    """(columns, rows) for `experiment_leaderboard`: inner join on `run_id`.

    A run only appears when `mlops_runs`, `mlops_evals` and `mlops_perplexity`
    all carry its `run_id`. The winning evaluation row is the one with the
    highest pass rate and the winning perplexity row is the one with the
    lowest perplexity (ties break on `evaluated_tokens`, then on the corpus).
    Rows are ranked by ascending perplexity and descending pass rate.
    """
    run_map = {}
    for run in runs:
        key = record_key(run.get("run_id") or run.get("id"))
        if key:
            run_map[key] = run
    eval_map = {}
    for row in evals:
        key = record_key(row.get("run_id"))
        if key and (key not in eval_map or _eval_sort_key(row) > _eval_sort_key(eval_map[key])):
            eval_map[key] = row
    ppl_map = {}
    for row in perplexity:
        key = record_key(row.get("run_id"))
        if key and (key not in ppl_map or _perplexity_sort_key(row) < _perplexity_sort_key(ppl_map[key])):
            ppl_map[key] = row

    entries = []
    for key in sorted(set(run_map) & set(eval_map) & set(ppl_map)):
        run, eval_row, ppl_row = run_map[key], eval_map[key], ppl_map[key]
        perplexity_value = number_value(ppl_row.get("perplexity"))
        pass_rate = pass_rate_number(eval_row.get("pass_rate"))
        sort_key = (
            float("inf") if perplexity_value is None else perplexity_value,
            float("-inf") if pass_rate is None else -pass_rate,
            key,
        )
        state_memory = ppl_row.get("state_memory_constant")
        if state_memory is None or state_memory == "":
            state_memory = eval_row.get("state_memory_constant", "")
        row = [
            "",
            run.get("experiment", "") or ppl_row.get("experiment", ""),
            short(key, SHORT_RUN_ID),
            run.get("quantization") or run.get("quant", ""),
            run.get("teacher") or run.get("teacher_dir", ""),
            ppl_row.get("backend", ""),
            corpus_name(ppl_row.get("corpus_path")),
            ppl_row.get("evaluated_tokens", ""),
            ppl_row.get("mean_nll", ""),
            ppl_row.get("perplexity", ""),
            ppl_row.get("bits_per_byte", ""),
            ppl_row.get("tokens_per_sec", ""),
            as_percent(eval_row.get("pass_rate")),
            eval_row.get("weighted_score", ""),
            state_memory,
        ]
        entries.append((sort_key, row))
    entries.sort(key=lambda item: item[0])
    rows = []
    for rank, (_, row) in enumerate(entries, start=1):
        row[0] = rank
        rows.append([format_value(cell) for cell in row])
    return list(LEADERBOARD_COLUMNS), rows


# --------------------------------------------------------------------------
# Writers
# --------------------------------------------------------------------------
def is_numeric_column(rows, index):
    for row in rows:
        cell = row[index]
        if cell == "":
            continue
        try:
            float(cell)
        except ValueError:
            return False
    return True


def write_csv(path, columns, rows):
    with open(path, "w", newline="", encoding="utf-8") as handle:
        writer = csv.writer(handle)
        writer.writerow(columns)
        writer.writerows(rows)


def write_md(path, title, columns, rows):
    lines = ["# %s" % title, ""]
    lines.append("| " + " | ".join(columns) + " |")
    lines.append("|" + "|".join([" --- "] * len(columns)) + "|")
    for row in rows:
        lines.append("| " + " | ".join(row) + " |")
    lines.append("")
    path.write_text("\n".join(lines), encoding="utf-8")


def write_tex(path, title, label, columns, rows):
    align = "".join("r" if is_numeric_column(rows, index) else "l" for index in range(len(columns)))
    lines = [
        "\\begin{table}[htbp]",
        "\\centering",
        "\\caption{%s}" % tex_escape(title),
        "\\label{%s}" % tex_escape(label),
        "\\begin{tabular}{%s}" % align,
        "\\toprule",
        " & ".join(tex_escape(column) for column in columns) + " \\\\",
        "\\midrule",
    ]
    for row in rows:
        lines.append(" & ".join(tex_escape(cell) for cell in row) + " \\\\")
    lines.extend(["\\bottomrule", "\\end{tabular}", "\\end{table}", ""])
    path.write_text("\n".join(lines), encoding="utf-8")


TABLE_BUILDERS = {
    "runs_summary": (
        build_runs_summary,
        "Runs summary: experiment, quantization, teacher and key metrics",
        "tab:runs-summary",
    ),
    "evals_summary": (
        build_evals_summary,
        "Evaluation summary: pass rate, weighted score and O(1) state memory constant",
        "tab:evals-summary",
    ),
    "model_versions": (
        build_model_versions,
        "Model versions: run id, alias, local path and MinIO URI",
        "tab:model-versions",
    ),
    "perplexity_summary": (
        build_perplexity_summary,
        "Perplexity summary: corpus, evaluated tokens, mean NLL, perplexity and bits per byte",
        "tab:perplexity-summary",
    ),
    "experiment_leaderboard": (
        build_experiment_leaderboard,
        "Experiment leaderboard: runs ranked by perplexity (ascending) and pass rate (descending)",
        "tab:experiment-leaderboard",
    ),
}


def render_tables(tables, out_dir, formats):
    """Write every requested table in every requested format; return paths."""
    out_dir.mkdir(parents=True, exist_ok=True)
    written = []
    for name, (columns, rows) in tables.items():
        for fmt in formats:
            path = out_dir / ("%s.%s" % (name, fmt))
            if fmt == "csv":
                write_csv(path, columns, rows)
            elif fmt == "md":
                write_md(path, TABLE_BUILDERS[name][1], columns, rows)
            else:
                write_tex(path, TABLE_BUILDERS[name][1], TABLE_BUILDERS[name][2], columns, rows)
            written.append(path)
    return written


# --------------------------------------------------------------------------
# CLI
# --------------------------------------------------------------------------
def parse_formats(raw):
    formats = [item.strip().lower() for item in raw.split(",") if item.strip()]
    if not formats:
        raise argparse.ArgumentTypeError("--formats must list at least one format")
    unknown = [item for item in formats if item not in SUPPORTED_FORMATS]
    if unknown:
        raise argparse.ArgumentTypeError(
            "unsupported format(s): %s (choose from %s)" % (", ".join(unknown), ", ".join(SUPPORTED_FORMATS))
        )
    seen = []
    for item in formats:
        if item not in seen:
            seen.append(item)
    return seen


def parse_args(argv=None):
    parser = argparse.ArgumentParser(
        prog="export_thesis_tables.py",
        description="Export SurrealDB mlops_* tables into CSV/Markdown/LaTeX thesis tables.",
    )
    parser.add_argument("--url", default=os.environ.get("SURREALDB_URL", DEFAULT_URL), help="SurrealDB base URL")
    parser.add_argument("--ns", default=os.environ.get("SURREALDB_NS", DEFAULT_NS), help="SurrealDB namespace")
    parser.add_argument("--db", default=os.environ.get("SURREALDB_DB", DEFAULT_DB), help="SurrealDB database")
    parser.add_argument("--user", default=os.environ.get("SURREALDB_USER", DEFAULT_USER), help="SurrealDB user")
    parser.add_argument("--password", default=os.environ.get("SURREALDB_PASS", DEFAULT_PASSWORD), help="SurrealDB password")
    parser.add_argument("--experiment", default=None, help="only export runs belonging to this experiment")
    parser.add_argument("--out-dir", default=DEFAULT_OUT_DIR, help="output directory (default: %s)" % DEFAULT_OUT_DIR)
    parser.add_argument("--formats", type=parse_formats, default=list(SUPPORTED_FORMATS), help="csv,md,tex")
    parser.add_argument("--timeout", type=float, default=30.0, help="HTTP timeout in seconds")
    parser.add_argument("--demo", action="store_true", help="use synthetic in-memory data (no network, no database)")
    return parser.parse_args(argv)


def main(argv=None):
    args = parse_args(argv)
    if args.demo:
        runs, metrics, evals, versions, perplexity = (
            DEMO_RUNS,
            DEMO_METRICS,
            DEMO_EVALS,
            DEMO_MODEL_VERSIONS,
            DEMO_PERPLEXITY,
        )
        if args.experiment:
            runs = [row for row in runs if row.get("experiment") == args.experiment]
            run_ids = {record_key(row.get("id")) for row in runs}
            metrics = [row for row in metrics if record_key(row.get("run_id")) in run_ids]
            versions = [row for row in versions if record_key(row.get("run_id")) in run_ids]
            perplexity = [row for row in perplexity if row.get("experiment") == args.experiment]
    else:
        connection = (args.url, args.ns, args.db, args.user, args.password, args.timeout)
        try:
            runs, metrics, evals, versions, perplexity = fetch_tables(connection, args.experiment)
        except OSError as error:
            print("error: could not reach SurrealDB at %s (%s)" % (args.url, error))
            print("hint: use --demo to validate the output without a database")
            return 2
        except ValueError as error:
            print("error: %s" % error)
            return 3

    tables = {
        "runs_summary": build_runs_summary(runs, metrics),
        "evals_summary": build_evals_summary(evals),
        "model_versions": build_model_versions(versions),
        "perplexity_summary": build_perplexity_summary(perplexity),
        "experiment_leaderboard": build_experiment_leaderboard(runs, evals, perplexity),
    }
    written = render_tables(tables, pathlib.Path(args.out_dir), args.formats)
    print("wrote %d file(s) to %s" % (len(written), args.out_dir))
    for path in written:
        print("  %s" % path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
