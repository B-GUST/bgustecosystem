# Arquitectura

El ecosistema sigue un **patrón de orquestación por capas**:

```
┌─────────────────────────────────────────────────────┐
│                  bgustforge (gateway)               │
│   /v1/forge/recipes · jobs Docker · proxy pass     │
└────────┬───────────────┬───────────────┬────────────┘
         │               │               │
   ┌─────▼─────┐   ┌─────▼─────┐   ┌─────▼─────┐
   │ bgustserver│   │ bgustflow │   │ bgustsimu │
   │  :3000     │   │  :5005    │   │  :5001    │
   └─────┬──────┘   └─────┬─────┘   └───────────┘
         │                │
   ┌─────▼──────┐   ┌─────▼───────────┐
   │bgustengineer│  │  bgusttrainer    │
   │  ETL        │  │  BERT multi-task │
   └─────┬───────┘  └────────┬─────────┘
         │                   │
   ┌─────▼───────────────────▼─────────┐
   │   bgustcrawler / bgustscraper     │
   │   ingesta distribuida programada │
   └───────────────────────────────────┘
```

## Almacenamiento y mensajería

- **SurrealDB** — metadatos multi-inquilino, definiciones DAG, línea de tiempo por nodo, historial.
- **Redpanda** (API Kafka) — colas de tareas (`crawl_tasks`, `training_tasks`, `crawl_results`).
- **LakeFS** — linaje de datos versionado sobre almacenamiento de objetos.
- **MLflow** — registro de modelos, tracking de experimentos.
- **MinIO** — almacenamiento de objetos local compatible con S3.

## Hooks de ciclo de vida

Cada ejecución de flujo pasa por estos checkpoints:

1. `Started` — registrada en SurrealDB y en el mapa de hilos en memoria.
2. `Running` por nodo — la transición de cada nodo se persiste en `flow_node_status`.
3. `Completed` o `Failed` — estado terminal final registrado.

Usa `GET /v1/threads/:id/nodes` (bgustflow) para inspeccionar la línea de tiempo completa por nodo.
