# Local-First Policy

Approved in `D003` and reinforced in `D006`, the ecosystem is governed by four non-negotiable
premises:

1. **Physical isolation of models.** Each microservice ships with its own `models/` directory. No
   cross-service model sharing at runtime.
2. **100% local execution.** No Hugging Face API calls, no remote inference. `bgustscraper`,
   `bgustengineer`, and `bgustcrawler` are explicitly blocked from making outbound model calls.
3. **Rust-first.** New code is Rust. The desktop console uses Dioxus 0.5.
4. **Memory discipline.** No massive SDKs (S3, full PyTorch). Local equivalents like `ort`,
   `candle`, and `polars` are preferred.

## Operational checks

- The connectors catalogue (`GET /api/v1/connectors`) advertises `local_only: true` and
  `all_connections_localhost: true` for every entry.
- Forge recipes cannot be planned with `runtime_downloads: true` (the field is always `false` in
  `list_recipes()`).
- SurrealDB queries operate on the schema declared per service (`bgust-common` namespace) — there
  is no shared public endpoint by default.

## Breaking the policy

A change that violates any of the four premises requires a new decision entry in `.GCC/index.yaml`
with `status: APPROVED`. Until then, the policy holds.
