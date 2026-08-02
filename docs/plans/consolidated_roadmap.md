# 🗺️ Hoja de Ruta Consolidada y Plan de Ejecución
## bgustforge: Ecosistema de Ingesta, Procesamiento, Modelado, Simulación y Flujos Multi-Agente

Este documento consolida los planes técnicos de los módulos de la Forja, el motor de flujos `bgustflow`, el simulador `bgustsimulator` y la estrategia de integración de mercado. Define los nuevos servicios, sus mecanismos de comunicación, la estructura de directorios y la lista de tareas específicas por fases.

---

## 🏛️ 1. Nuevos Servicios en el Ecosistema

Para mantener la arquitectura modular de microservicios autónomos e independientes, se incorporan dos nuevos servicios al monorrepo:

1. **`bgustflow`:** Orquestador de flujos de trabajo asíncronos mediante DAGs y coordinación multi-agente local en Rust.
2. **`bgustsimulator`:** Servicio de simulaciones Monte Carlo, modelos de decisión tradicionales (árboles, regresiones) y diagnósticos preventivos de coste/riesgo antes de ingestas pesadas.

---

## 📡 2. Arquitectura de Comunicación y Desencadenamiento (Event-Driven)

Para que la finalización de una rutina de un servicio despierte o desencadene otra de forma automática e indirecta, utilizaremos un patrón de **Arquitectura Orientada a Eventos (EDA)** guiada por **Redpanda (Kafka)** y persistencia transaccional en **SurrealDB**.

```
 ┌───────────────┐                  Publica Evento                  ┌───────────────┐
 │ bgustcrawler  ├─────────────────────────────────────────────────►│   Redpanda    │
 │ (Crawl Done)  │          Topic: crawl_results                    │   (Broker)    │
 └───────────────┘                                                  └───────┬───────┘
                                                                            │ Consume Evento
                                                                            ▼
 ┌───────────────┐                  Publica Evento                  ┌───────────────┐
 │ bgustengineer ├─────────────────────────────────────────────────►│ bgustengineer │
 │ (ETL Done)    │          Topic: etl_results                      │ (Procesa ETL) │
 └───────┬───────┘                                                  └───────────────┘
         │
         │  Notifica vía SurrealDB
         ▼
 ┌───────────────┐                  Orquesta DAG                    ┌───────────────┐
 │   SurrealDB   │◄─────────────────────────────────────────────────┤   bgustflow   │
 │ (flow_state)  │          (Guarda checkpoints y dispara nodos)    │ (Orquestador) │
 └───────────────┘                                                  └───────────────┘
```

### Protocolo de Mensajería (Topics en Redpanda):
* **`crawl_commands` / `crawl_results`:** Orquestación de ingesta. La finalización de una descarga publica en `crawl_results`, lo que despierta automáticamente a `bgustengineer`.
* **`etl_tasks` / `etl_results`:** Orquestación de procesamiento. Cuando `bgustengineer` termina la tokenización y exporta a Parquet, publica en `etl_results`.
* **`training_tasks` / `training_results`:** Orquestación de modelado. `bgusttrainer` consume de `training_tasks` para iniciar el entrenamiento de BERT/Mamba/ISA y, al finalizar, notifica en `training_results`.
* **`flow_events`:** Eventos genéricos para transiciones complejas en `bgustflow` (ej. disparadores de emails, webhooks externos).

### Sincronización de Estado (SurrealDB Live Queries):
* `bgustflow` y `bgustserver` se suscriben a tablas específicas (como `delivery_embeddings` o `project_modules`) usando **Live Queries** por WebSockets. Si un servicio escribe o actualiza un registro, los demás reaccionan en tiempo real sin necesidad de realizar polling.

---

## 📂 3. Estructura de Directorios del Monorrepo

Estructuramos los directorios en el espacio de trabajo para registrar y aislar los nuevos servicios:

```
bgustforge/ (Raíz)
├── Cargo.toml (Workspace config)
├── bgustcrawler/ (Existente)
├── bgustengineer/ (Existente)
├── bgusttrainer/ (Existente - La Forja)
├── bgustserver/ (Existente - Secure API Gateway)
├── bgustui/ (Existente - Consola Desktop)
│
├── bgustflow/ (NUEVO)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs (Punto de entrada asíncrono)
│       ├── dag/ (Planificador petgraph y cargador YAML)
│       ├── tools/ (Email, Webhooks, Polars local ETL)
│       └── agent/ (Router de intenciones legal-BERT)
│
├── bgustsimulator/ (NUEVO)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs (Cálculos de Monte Carlo y algoritmos)
│       └── stats/ (Modelos de decisión, simulación de costos)
│
└── docs/
    └── plans/
        ├── forge_vision_proposal.md
        ├── forge_orchestrator_agent_plan.md
        └── consolidated_roadmap.md
```

---

## 📅 4. Lista Precisa de Tareas por Fases

### Fase 1: Creación de Estructuras y Workspace (Inmediato)
* [ ] Crear el directorio `/bgustflow` con su respectiva estructura de ficheros Rust y `Cargo.toml`.
* [ ] Crear el directorio `/bgustsimulator` con su respectiva estructura de ficheros Rust y `Cargo.toml`.
* [ ] Modificar el `Cargo.toml` raíz para incluir `"bgustflow"` y `"bgustsimulator"` en la lista de `members` del workspace.
* [ ] Ejecutar compilación de verificación inicial (`cargo check`) para asegurar consistencia de dependencias.

### Fase 2: Modularización "Atómica" de la Forja (`bgusttrainer`)
* [ ] Refactorizar [bgusttrainer/src/model.rs](file:///home/august/code/bgustforge/bgusttrainer/src/model.rs) para separar los backbones de los heads, abstrayendo el trait `ForgedBackbone`.
* [ ] Implementar el bloque de arquitectura **ISA (Attention-Free)** como un backbone adicional.
* [ ] Configurar el cargador dinámico de pesos desde MinIO usando la crate `safetensors` en `bgusttrainer/src/lego.rs`.

### Fase 3: Motor de Ejecución de Flujos (`bgustflow`)
* [ ] Implementar el motor asíncrono de grafos directos acíclicos (DAG) en `bgustflow/src/dag` utilizando `petgraph` y `tokio`.
* [ ] Diseñar el parser de archivos de configuración YAML para flujos de trabajo.
* [ ] Crear la tabla `flow_executions` en SurrealDB para el almacenamiento de checkpoints y contextos de ejecución.
* [ ] Desarrollar los nodos conectores básicos: `SMTPAction`, `APIAction` (HTTP/REST) y `StorageAction` (MinIO).

### Fase 4: Integración del Agente de Enrutamiento y Simulación
* [ ] Implementar el clasificador BERT local en `bgustflow/src/agent` para actuar como el *Intention Router* del empleado.
* [ ] Implementar las simulaciones de coste de tokens y tasa de éxito de scraping en `bgustsimulator/src/stats` mediante simulaciones de Monte Carlo.
* [ ] Configurar la API gRPC/HTTP interna para que `bgustflow` consulte predicciones a `bgustsimulator` antes de activar flujos costosos.

### Fase 5: Consola de Control Unificada (`bgustui`)
* [ ] Diseñar y programar la vista "Gestión de Flujos" y "Simulador" en la interfaz Dioxus 0.5.
* [ ] Conectar la UI con SurrealDB por WebSockets para visualizar en tiempo real las transiciones de los nodos del DAG.
* [ ] Validar los flujos de integración E2E del sistema multi-inquilino.

---
*Hoja de ruta consolidada guardada en `docs/plans/consolidated_roadmap.md`.*
