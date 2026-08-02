# Microservices

All services share the `bgust-common` crate for configuration, auth, types, telemetry, and the
new `ForgedBackbone` traits.

## bgustserver — Secure Delivery API (`bgustserver v0.2.0`)

- Port `3000`
- Encrypted inference (`/api/v1/execute` — AES-256-GCM)
- Projects CRUD (`/api/v1/projects`)
- DAG persistence (`/api/v1/dag/*`)
- Monte Carlo (`/api/v1/simulate/montecarlo`)
- **Connectors catalogue** (`/api/v1/connectors` · `/api/v1/connectors/health` · `/api/v1/connectors/{name}/invoke`) — Fase 5
- OpenAPI v0.4.0

## bgustflow — Workflow & Agent Orchestrator (`bgustflow v0.2.0`)

- Port `5005`
- DAG registration (`POST /v1/flows`) with SurrealDB persistence
- Per-node status timeline (`GET /v1/threads/:id/nodes`)
- Hydration of in-memory flow registry from SurrealDB at startup
- OpenAPI v0.2.0

## bgustsimulator — Simulation & Diagnostic

- Monte Carlo + Nash equilibrium + binarization prediction
- OpenAPI v0.2.0

## bgustforge — Ecosystem API Gateway & Forge (`bgustforge v0.2.0`)

- Port `8080`
- Docker container jobs (`/v1/jobs/containers`)
- **Forge recipes** (`/v1/forge/recipes` · `/v1/forge/adapters` · `/v1/forge/recipes/plan`) — Fase 4
- **Dashboard UI** (`/` · `/dashboard`) — Fase 5
- OpenAPI v0.2.0

## bgustcommon — shared crate (`bgust-common v0.2.0`)

- `auth` · `config` · `telemetry` · `types`
- **ForgedBackbone traits** (Fase 3): `ForgedBackbone`, `BackboneAdapter`, `HybridSequencer`, `DistillationRecipe`

## bgustscraper / bgustcrawler / bgustengineer / bgusttrainer

Ingestion, ETL, training, and serving are unchanged; their OpenAPI was added in S1.
