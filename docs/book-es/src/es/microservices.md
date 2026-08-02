# Microservicios

Todos los servicios comparten el crate `bgust-common` para configuración, auth, types, telemetría y
los nuevos traits `ForgedBackbone`.

## bgustserver — API de Entrega Segura (`bgustserver v0.2.0`)

- Puerto `3000`
- Inferencia cifrada (`/api/v1/execute` — AES-256-GCM)
- CRUD de proyectos (`/api/v1/projects`)
- Persistencia DAG (`/api/v1/dag/*`)
- Monte Carlo (`/api/v1/simulate/montecarlo`)
- **Catálogo de conectores** (`/api/v1/connectors` · `/api/v1/connectors/health` · `/api/v1/connectors/{name}/invoke`) — Fase 5
- OpenAPI v0.4.0

## bgustflow — Orquestador de Workflows y Agentes (`bgustflow v0.2.0`)

- Puerto `5005`
- Registro de DAG (`POST /v1/flows`) con persistencia en SurrealDB
- Línea de tiempo por nodo (`GET /v1/threads/:id/nodes`)
- Hidratación del registro en memoria desde SurrealDB al arrancar
- OpenAPI v0.2.0

## bgustsimulator — Simulación y Diagnóstico

- Monte Carlo + equilibrio de Nash + predicción de binarización
- OpenAPI v0.2.0

## bgustforge — API Gateway del Ecosistema y Forge (`bgustforge v0.2.0`)

- Puerto `8080`
- Jobs de contenedores Docker (`/v1/jobs/containers`)
- **Recetas Forge** (`/v1/forge/recipes` · `/v1/forge/adapters` · `/v1/forge/recipes/plan`) — Fase 4
- **UI Dashboard** (`/` · `/dashboard`) — Fase 5
- OpenAPI v0.2.0

## bgustcommon — crate compartido (`bgust-common v0.2.0`)

- `auth` · `config` · `telemetry` · `types`
- **Traits ForgedBackbone** (Fase 3): `ForgedBackbone`, `BackboneAdapter`, `HybridSequencer`, `DistillationRecipe`

## bgustscraper / bgustcrawler / bgustengineer / bgusttrainer

Ingesta, ETL, entrenamiento y serving se mantienen sin cambios; su OpenAPI se añadió en S1.
