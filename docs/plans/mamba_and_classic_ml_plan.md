# Plan de Integración: Mamba (SSM) y Aprendizaje Automático Híbrido 🧠🚀

Este plan define el roadmap técnico para expandir **bgustforge** más allá de la arquitectura Transformer, incorporando State Space Models (Mamba), algoritmos de Machine Learning tradicionales (Supervisados y No Supervisados), simulaciones y Aprendizaje por Refuerzo (RL), organizados bajo un patrón arquitectónico modular tipo "LEGO" y orquestados mediante SurrealDB.

---

## 🧱 1. Arquitectura Modular tipo "LEGO" (Bloques Bajo Demanda)

Para lograr máxima flexibilidad multi-tenant y eficiencia de recursos, cada algoritmo, modelo de entrenamiento o herramienta de simulación se estructurará como un **módulo independiente autogestionado**:

```
 ┌─────────────────────────────────────────────────────────────┐
 │                    [ Orquestador Central ]                  │
 └──────────────────────────────┬──────────────────────────────┘
                                │
               Instanciación Dinámica (Bloques LEGO)
                                │
       ┌────────────────────────┼────────────────────────┐
       ▼                        ▼                        ▼
 ┌───────────┐            ┌───────────┐            ┌───────────┐
 │   Block   │            │   Block   │            │   Block   │
 │   Mamba   │            │Linear Reg.│            │Monte Carlo│
 └───────────┘            └───────────┘            └───────────┘
```

*   **Bloques Independientes:** Cada modo de entrenamiento (Mamba, Random Forest, Regresión Lineal, Regresión Logística, Monte Carlo, etc.) expondrá una interfaz estándar de ejecución (un Trait en Rust o un Plugin).
*   **Instanciación Dinámica:** Los bloques solo se activarán y consumirán recursos de memoria/CPU cuando el flujo o un `project_id` específico lo requiera. Si no están en uso, permanecen en reposo ("en descanso").
*   **Clonabilidad de Bloques (Multi-instancia):** Si un flujo de trabajo requiere ejecutar múltiples tareas de simulación Monte Carlo en paralelo con distintas semillas o para distintos clientes, el sistema instanciará dinámicamente $N$ réplicas del mismo bloque LEGO.

---

## 🏛️ 2. Orquestación Dinámica con SurrealDB (LEGO Routing System)

Para permitir que múltiples empresas o proyectos ejecuten simultáneamente sus propios pipelines independientes sin interferirse entre sí, utilizaremos **SurrealDB** como el registro y gateway de enrutamiento dinámico.

### A. Estructura de Diccionario en SurrealDB (`project_modules`)
Cada proyecto tendrá un registro que actúa como una "llave" para declarar qué módulos LEGO se deben instanciar y qué configuración requiere cada uno:

```surrealql
// Definición del esquema de ejemplo para el proyecto 'bertlegal' de la empresa 'bugust'
CREATE project_modules:bertlegal CONTENT {
    project_id: "bertlegal",
    client_id: "bugust",
    active_blocks: [
        {
            block_type: "BERT",
            config: { n_layers: 6, n_heads: 6, d_model: 384 }
        },
        {
            block_type: "SentimentAnalysis",
            config: { algorithm: "SVM" }
        },
        {
            block_type: "MonteCarlo",
            config: { iterations: 10000, metrics: ["cost", "success_rate"] }
        }
    ]
};
```

### B. Flujo de Ejecución Paralelo
Cuando un mensaje de Kafka arriba a `bgustengineer` o `bgusttrainer`:
1.  **Resolución de Configuración:** Lee el `project_id` del payload y realiza un select rápido en SurrealDB a la tabla `project_modules`.
2.  **Instanciación Aislada:** Basándose en los bloques listados en `active_blocks`, inicializa dinámicamente los subprocesos de Tokio en Rust específicos de cada bloque LEGO para ese proyecto.
3.  **Etiquetado Estricto de Auditoría:** Cada bloque en ejecución recibe el tag `[client_id:project_id]` (ej. `bugust:bertlegal`), asignando logs de ejecución, métricas de MLflow y checkpoints de forma aislada. Esto permite que corran en simultáneo pipelines de diferentes clientes en el mismo hardware sin colisiones.
4.  **Monitorización Conjunta:** Todos los hilos informan sus estados a un canal centralizado de telemetría de `bgustserver`, que presenta una consola unificada para monitorizar la salud de todos los proyectos activos en tiempo real.

---

## 🏛️ 3. Arquitectura Mamba (State Space Models - SSM)

Mamba procesa datos de forma recurrente lineal en $O(L)$ de tiempo, ideal para secuencias legales muy extensas sin coste de atención cuadrático.

*   **ETL en `bgustengineer`:** Excluir embeddings posicionales y exportar tensores bidimensionales planos `[batch_size, sequence_length]` representados en Parquet.
*   **Entrenamiento en `bgusttrainer`:** Soporte híbrido Python (`mamba-ssm`) o nativo Rust/Burn implementando el scan paralelo asociativo.

---

## 📊 4. Incorporación de Modelos Clásicos y Simulación (Nuevos Bloques)

Implementaremos los siguientes bloques LEGO en la suite de `bgusttrainer` y los microservicios relacionados:

### A. Bloques de Aprendizaje Supervisado Primigenio
1.  **Regresión Lineal:** Bloque optimizado para predicción de métricas continuas (ej. tiempos estimados de ingesta, costes proyectados).
2.  **Regresión Logística:** Bloque para clasificación binaria ágil (ej. determinar si un texto es de índole legal o administrativa).
3.  **Análisis de Sentimiento (Sentiment Analysis):** Módulo especializado que utiliza clasificadores probabilísticos (Naive Bayes / SVM) o embeddings de BERT para clasificar el tono emocional o la polaridad de las opiniones contenidas en los documentos.

### B. Bloque de Simulación Monte Carlo
*   **Función:** Simulación estocástica para predicción de tasas de éxito en el scraping, probabilidad de bloqueos por IP y proyección de costes agregados de tokens a escala.
*   **Estructura:** Un bloque modular independiente consumible tanto por `bgustserver` como por `bgustcrawler`.

### C. Bloques No Supervisados y de Refuerzo (RL)
*   **K-Means / PCA:** Para agrupamiento semántico de chunks y reducción dimensional de embeddings densos.
*   **DQN (Deep Q-Network):** Optimización adaptativa de navegación para el scraper y evasión de bots.

---

## 📅 5. Roadmap de Ejecución por Fases

```mermaid
graph TD
  F1[Fase 1: Sincronización GitHub y Push de Commits Locales] --> F2[Fase 2: Diseño e Implementación de Mamba SSM]
  F2 --> F3[Fase 3: Hibridación con ML Tradicional linfa / smartcore]
  F3 --> F4[Fase 4: Módulos de Aprendizaje por Refuerzo RL Crawler & DQN]
```

### Fase 1: Sincronización y Pruebas
1.  Verificación de los resultados de estrés (Completado con éxito: 2.72 ms/archivo).
2.  Push estructurado a GitHub de los submódulos locales y el repositorio principal.

### Fase 2: Mamba (SSM) y Bloque Monte Carlo
1.  Modificación del serializador en `bgustengineer` para Mamba.
2.  Desarrollo del bloque LEGO de simulación Monte Carlo en `bgustserver`.

### Fase 3: Regresiones y Clasificación de Sentimientos
1.  Añadir los bloques de Regresión Lineal y Logística mediante `linfa` / `smartcore`.
2.  Implementar el bloque de Análisis de Sentimientos.
