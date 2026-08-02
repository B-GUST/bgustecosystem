# API Reference (cross-cutting)

The API surface is generated from Rust source via `utoipa`. Each microservice exposes its
`/api/openapi.json` and serves Swagger UI at `/docs`.

## Ecosystem endpoints (most-used)

| Method | Path | Service | Purpose |
|--------|------|---------|---------|
| GET | `/api/v1/connectors` | bgustserver | List ecosystem connectors |
| GET | `/api/v1/connectors/health` | bgustserver | Health-check every connector |
| POST | `/api/v1/connectors/{name}/invoke` | bgustserver | Proxy a JSON payload to a connector |
| POST | `/v1/forge/recipes/plan` | bgustforge | Validate & plan a distillation recipe |
| GET | `/v1/forge/adapters` | bgustforge | Adapter catalogue |
| POST | `/v1/flows` | bgustflow | Register a flow blueprint (persisted in SurrealDB) |
| GET | `/v1/flows/{id}` | bgustflow | Retrieve a flow blueprint |
| GET | `/v1/flows/{id}/graph` | bgustflow | Flow graph + metadata |
| POST | `/v1/threads` | bgustflow | Start a thread run |
| GET | `/v1/threads/{id}/state` | bgustflow | Last-known execution state |
| GET | `/v1/threads/{id}/nodes` | bgustflow | Per-node status timeline |

## Authentication

- **JWT bearer** for inference and project mutations.
- **AES-256-GCM** wrapping of the JSON payload at `/api/v1/execute`.

## Rustdoc

Run `cargo doc --workspace --no-deps --open` from the repository root to generate per-crate
HTML docs locally.
