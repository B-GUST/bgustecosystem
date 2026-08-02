# Architecture

The ecosystem follows a **layered orchestration pattern**:

```
┌─────────────────────────────────────────────────────┐
│                  bgustforge (gateway)               │
│   /v1/forge/recipes · Docker jobs · proxy pass     │
└────────┬───────────────┬───────────────┬────────────┘
         │               │               │
   ┌─────▼─────┐   ┌─────▼─────┐   ┌─────▼─────┐
   │ bgustserver│   │ bgustflow │   │ bgustsimu │
   │  :3000     │   │  :5005    │   │  :5001    │
   └─────┬──────┘   └─────┬─────┘   └───────────┘
         │                │
   ┌─────▼──────┐   ┌─────▼───────────┐
   │bgustengineer│  │  bgusttrainer    │
   │  ETL        │  │  multi-task BERT │
   └─────┬───────┘  └────────┬─────────┘
         │                   │
   ┌─────▼───────────────────▼─────────┐
   │   bgustcrawler / bgustscraper     │
   │   scheduled distributed ingestion │
   └───────────────────────────────────┘
```

## Storage and messaging

- **SurrealDB** — multi-tenant metadata, DAG definitions, node status timeline, run history.
- **Redpanda** (Kafka API) — task queues (`crawl_tasks`, `training_tasks`, `crawl_results`).
- **LakeFS** — versioned data lineage on top of object storage.
- **MLflow** — model registry, experiment tracking.
- **MinIO** — S3-compatible local object storage.

## Lifecycle hooks

Every flow execution goes through these checkpoints:

1. `Started` — registered in SurrealDB and the in-memory thread map.
2. `Running` per node — each node's transition is persisted to `flow_node_status`.
3. `Completed` or `Failed` — final terminal state is recorded.

Use `GET /v1/threads/:id/nodes` (bgustflow) to inspect the full per-node timeline.
