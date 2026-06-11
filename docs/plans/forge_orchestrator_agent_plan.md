# 🗺️ Plan de Acción: Orquestador de Flujos y Agentes Autónomos (bgustflow)
## Infraestructura Local, Extensible y de Bajo Consumo para Automatización Multi-Agente

Este documento define el roadmap técnico y la arquitectura para **bgustflow**, un servicio de orquestación de flujos de trabajo basados en DAGs (*Directed Acyclic Graphs*) e IA local ("La Forja") para automatización empresarial. El sistema está diseñado en Rust para ofrecer escalabilidad masiva a coste operativo fijo (Cero licencias API/Nube), ideal para implementaciones con cientos de usuarios concurrentes.

---

## 🏛️ 1. Concepto y Filosofía de Diseño

El objetivo es construir un motor de orquestación estilo **n8n / LangGraph / Apache Airflow** en Rust, pero optimizado para **modelos de inferencia de la Forja (BERT, Mamba, ISA, Modelos Clásicos)** y tareas programadas sin la necesidad de utilizar LLMs comerciales de miles de millones de parámetros para tareas sencillas.

```
                  ┌────────────────────────────────────────┐
                  │          [ YAML / SurrealDB ]          │
                  │       Definición de Receta DAG         │
                  └───────────────────┬────────────────────┘
                                      │
                                      ▼
                  ┌────────────────────────────────────────┐
                  │       [ bgustflow Engine (Rust) ]      │
                  │   Planificación de Tareas (Petgraph)   │
                  └──────┬──────────────────────────┬──────┘
                         │                          │
                         ▼ (Datos Arrow/JSON)       ▼ (Herramientas)
                  ┌──────────────┐          ┌──────────────┐
                  │ Modelos LEGO │          │ Tools Core   │
                  │ - BERT Legal │          │ - Send Email │
                  │ - Mamba Seq. │          │ - Webhooks   │
                  │ - ISA Model  │          │ - MinIO Sync │
                  └──────────────┘          └──────────────┘
```

### Principios Fundamentales:
1. **Definición Declarativa (YAML + SurrealQL):** Los flujos se declaran en YAML y se guardan en SurrealDB. Cada nodo representa una acción (un bloque de inferencia o una herramienta del sistema).
2. **Eficiencia en Borde (Edge-Native):** En lugar de agentes Python de alta latencia, el motor de ejecución corre sobre hilos asíncronos nativos de `tokio` y las transformaciones pesadas se procesan con `Polars` (estilo Spark local).
3. **Extensibilidad de Modelos (Registry Pattern):** Los modelos se registran mediante configuración; añadir una nueva arquitectura (como `ISA` o pesos de MinIO) se realiza registrando el tipo en la base de datos sin alterar la base del código.

---

## 🛠️ 2. Arquitectura de Nodos y Gestión de Estado

Cada flujo de trabajo se compone de **Nodos** conectados por **Bordes** que transfieren un contexto de ejecución.

### A. Tipos de Nodos
* **Nodes de Entrada/Disparadores (Triggers):**
  * `WebhookTrigger`: Expone un endpoint HTTP seguro en `bgustserver`.
  * `CronTrigger`: Ejecuta tareas periódicas usando `tokio-cron-scheduler` (estilo Airflow).
  * `RedpandaTrigger`: Reacciona a eventos en colas de mensajería.
* **Nodes de Procesamiento / IA Local:**
  * `ForgeModelNode`: Ejecuta inferencia sobre BERT (ej. traducción de terminología legal, clasificación de artículos, análisis de sentimientos) o Mamba/ISA (procesamiento secuencial).
  * `ETLNode`: Ejecuta filtrado o agregación de datos vectoriales en memoria mediante `Polars`.
* **Nodes de Acción (System Tools):**
  * `SMTPAction`: Envío de correos automáticos.
  * `APIAction`: Petición a APIs externas (REST/GraphQL).
  * `StorageAction`: Guardar/descargar archivos en MinIO/S3 locales.

### B. Persistencia del Contexto y Transición de Estados
Para garantizar la tolerancia a fallos y auditoría de ejecución:
* El estado del flujo se almacena en la tabla `flow_executions` de SurrealDB.
* Cada transición de nodo escribe un *checkpoint* del contexto actual. Si el servicio se apaga inesperadamente, el planificador puede reanudar la ejecución desde el último nodo exitoso (mecanismo similar a Apache Airflow).

---

## 🤖 3. Coordinación Multi-Agente (El Super-Agente)

Para unificar múltiples flujos de trabajo (ej. agendar llamadas, contestar correos y redactar documentos) bajo un único asistente interactivo para 200 empleados:

```
                         ┌─────────────────────────┐
                         │   [ Empleado / Chat ]   │
                         └────────────┬────────────┘
                                      │ Petición Natural
                                      ▼
                         ┌─────────────────────────┐
                         │    [ Router Agent ]     │ (BERT Classifier de 110M)
                         └──────┬──────┬──────┬────┘
                                │      │      │
           ┌────────────────────┘      │      └────────────────────┐
           ▼                           ▼                           ▼
   [ Flujo: Agenda ]            [ Flujo: Email ]           [ Flujo: Redacción ]
   - Llamada de voz             - Respuesta automática     - Plantillas legales
```

1. **Router Agent (Local-first):** Un modelo BERT clasificador liviano entrenado localmente procesa la petición del empleado y detecta la intención (ej. *"necesito enviar el reporte legal"*).
2. **Despacho al DAG correspondiente:** En lugar de dejar que una IA generativa costosa decida libremente los pasos de ejecución (lo que introduce alucinaciones y altos costes de API), el Router dispara el flujo de trabajo (`bgustflow`) estructurado y determinista correspondiente.
3. **Consolidación de Respuestas:** El flujo retorna los resultados encriptados a la consola de administración `bgustui` o al chat del empleado.

---

## ⚡ 4. Extensibilidad Estricta (Añadir Modelos / Arquitecturas sin Refactorizar)

Para permitir que la adición de nuevas arquitecturas (como **ISA** - *Attention-Free* u otros modelos legales de MinIO) sea trivial:

### A. Dynamic Loader Pattern en Rust
Se implementará una factoría de modelos en `bgusttrainer/src/model.rs` que cargue configuraciones de manera dinámica. Las arquitecturas se registran en una interfaz común:

```rust
pub trait ForgedBackbone<B: Backend> {
    fn forward(&self, input: Tensor<B, 2, Int>) -> Tensor<B, 2>;
    fn load_weights(&mut self, reader: &mut safetensors::SafeTensors) -> Result<(), String>;
}
```

Para incluir una arquitectura como **ISA**:
1. Se crea la estructura `IsaModel` que implementa `ForgedBackbone`.
2. Se registra en el macro de factoría `register_architecture!("ISA", IsaModel)`.
3. El motor de orquestación lee la receta desde SurrealDB y sabe que debe buscar el cargador `"ISA"` y descargar los pesos automáticamente de MinIO al inicializar el nodo de inferencia sin alterar el código de los flujos de trabajo.

---

## 📅 5. Plan de Acción Real (Roadmap de Implementación)

### 🚀 Fase 1: Creación del Microservicio `bgustflow` (Semana 1)
* Crear el nuevo paquete en el espacio de trabajo de Cargo: `bgustflow`.
* Definir la estructura base de datos en SurrealDB para las tablas: `flow_definitions`, `flow_executions` y `tool_registry`.
* Implementar el planificador de grafos asíncrono utilizando la crate `petgraph` y tareas de Tokio.

### 🔌 Fase 2: Implementación de Herramientas del Sistema (Semana 2)
* Crear los conectores básicos: `APIAction` (HTTP client), `SMTPAction` (correo local) y `StorageAction` (MinIO SDK).
* Integrar `Polars` para transformaciones vectoriales de datos locales sin dependencias externas.
* Crear los esquemas de validación YAML para asegurar que las conexiones entre nodos tengan tipos compatibles.

### 🧠 Fase 3: Integración con la Forja y Dynamic Loading (Semana 3)
* Modificar `bgusttrainer` y `bgustserver` para soportar la interfaz común `ForgedBackbone`.
* Implementar el descargador automático de artefactos desde MinIO para inicialización perezosa (*lazy loading*) de modelos locales.
* Integrar el nodo `ForgeModelNode` en `bgustflow` para consumir BERT/Mamba/ISA en medio de las transiciones de estado del flujo.

### 🖥️ Fase 4: Consola de Visualización en Dioxus (Semana 4)
* Expandir `bgustui` ([bgustui/src/main.rs](file:///home/august/code/bgustforge/bgustui/src/main.rs)) añadiendo una nueva vista interactiva: **"Gestor de Flujos"**.
* Visualizar el estado de salud de las ejecuciones, visualizar el grafo DAG en ejecución, inspeccionar logs de cada nodo y depurar fallos en tiempo real.

---
*Plan de acción y arquitectura de flujo de trabajo guardados en `docs/plans/forge_orchestrator_agent_plan.md`.*
