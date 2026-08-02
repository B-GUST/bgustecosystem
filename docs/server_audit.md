# Auditoría de Arquitectura: Puntos de Mejora en `bgustserver` 🏛️🔍

Este documento detalla el estado actual del servicio **bgustserver** (el orquestador y backend API del ecosistema) y enumera los puntos críticos de mejora y las brechas técnicas con respecto a la nueva arquitectura modular LEGO.

---

## 📊 1. Estado Actual de `bgustserver`

Actualmente, [bgustserver/src/main.rs](file:///home/august/code/bgustforge/bgustserver/src/main.rs) es un servidor web minimalista basado en Axum que únicamente:
1.  Expone una ruta `POST /crawl` para enviar una tarea cruda al topic `crawl_tasks` en Redpanda/Kafka.
2.  Ignora la biblioteca de orquestación de grafos ([orchestrator.rs](file:///home/august/code/bgustforge/bgustserver/src/orchestrator.rs)) basada en `petgraph`.
3.  Carece de conexión a la base de datos central SurrealDB.

---

## 🚦 2. Puntos de Mejora Críticos (Brechas Técnicas)

Para consolidar el control unificado de **bgustforge**, `bgustserver` debe evolucionar en los siguientes frentes:

### A. Integración y Enrutamiento en SurrealDB
*   **Brecha:** No existen rutas para gestionar (crear, leer, actualizar) las configuraciones de los proyectos de los clientes en SurrealDB (`project_modules`).
*   **Mejora:** Implementar endpoints `/projects` para configurar dinámicamente las llaves de enrutamiento y los módulos LEGO asignados (por ejemplo, definir que el proyecto `bertlegal` tiene activos los módulos `BERT`, `SentimentAnalysis` y `MonteCarlo`).

### B. Orquestación Activa de Grafos (DAG) con `petgraph`
*   **Brecha:** El archivo [orchestrator.rs](file:///home/august/code/bgustforge/bgustserver/src/orchestrator.rs) define dependencias entre tareas (ingesta -> limpieza -> entrenamiento) pero no es consumido por la API de Axum.
*   **Mejora:** Exponer rutas `/workflows` para diseñar, instanciar y lanzar flujos de trabajo con dependencias. Por ejemplo, lanzar un flujo que primero ejecute `bgustcrawler` (ingesta), luego `bgustengineer` (limpieza) y finalmente `bgusttrainer` (entrenamiento LEGO).

### C. Centro de Telemetría y Monitorización Consolidada
*   **Brecha:** No hay forma de monitorizar las ejecuciones concurrentes de los proyectos de forma unificada desde el frontend o landing page.
*   **Mejora:** Integrar soporte para WebSockets (`/ws/telemetry`) o SSE (Server-Sent Events) en `bgustserver`. Esto le permitirá recibir el progreso de época de `bgusttrainer` o las iteraciones de la simulación Monte Carlo, y retransmitir los datos en vivo a la consola interactiva del frontend.

### D. Disparo y Predicción de Simulaciones Monte Carlo
*   **Brecha:** La simulación Monte Carlo se ejecuta como un bloque offline dentro del entrenamiento, pero no se puede lanzar de manera aislada como fase previa de diagnóstico.
*   **Mejora:** Implementar la ruta `POST /simulate/montecarlo` para lanzar simulaciones estocásticas rápidas directo en el backend y estimar la viabilidad del crawling sin contaminar colas de datos.

### E. Integración REST con MLflow
*   **Brecha:** Para auditar los modelos, dependemos de acceder directo a la UI externa de MLflow en el puerto 5000.
*   **Mejora:** Exponer la ruta `/runs` para que `bgustserver` actúe como un proxy de auditoría, devolviendo los parámetros de linaje (`sha256_hash`, `url`, `pointer`) de manera unificada y estructurada.

---

## 📅 3. Plan de Acción Propuesto

1.  **Conexión SurrealDB en `bgustserver`:** Inicializar la base de datos al inicio de Axum y compartir el cliente mediante `State` de Axum.
2.  **API de Gestión de Proyectos LEGO:** Crear las rutas `POST /projects` y `GET /projects/:id` para configurar el diccionario de SurrealDB.
3.  **Endpoint Monte Carlo:** Implementar el módulo Monte Carlo y exponer `POST /simulate/montecarlo`.
4.  **DAG de Trabajo:** Conectar `petgraph` con Axum para reportar el grafo de dependencias de tareas activas.
