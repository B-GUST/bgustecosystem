# Propuesta Académica de Maestría: Ecosistema IA Local `bgustecosystem` 🎓

Este documento presenta el **Diseño de Modelo del Proyecto** y define el marco académico (Líneas de Investigación y Unidades Curriculares) que respaldará tu tesis de maestría a partir del desarrollo del ecosistema `bgustecosystem`.

---

## 🏗️ 1. Diseño del Modelo del Proyecto (Arquitectura de Referencia)

El proyecto se modela bajo el patrón de **Arquitectura de Microservicios Descentralizados Orientados a Eventos (EDA)** y procesado local (*Edge AI*). Su filosofía principal es el procesamiento de datos y ejecución de modelos en local, evitando dependencias de APIs externas y garantizando soberanía de datos.

### Diagrama del Flujo de Datos y Servicios

El sistema se compone de varios microservicios especializados que colaboran a través de colas de mensajería (Redpanda/Kafka) y almacenamiento compartido:

```mermaid
graph TD
    %% Fuentes externas
    Web[Web / Documentos Legales] -->|1. Ingesta| Scraper[bgustscraper: Node/Playwright]
    
    %% Flujo ETL y Cola
    Scraper -->|2. Tareas de rastreo| Redpanda((Redpanda / Kafka))
    Redpanda -->|3. Eventos| Crawler[bgustcrawler: Ingesta Asíncrona]
    Crawler -->|4. Almacena crudo| MinIO[(MinIO / S3 Storage)]
    
    %% Procesado y Entrenamiento
    MinIO -->|5. ETL con Polars| Engineer[bgustengineer: Limpieza y Curación]
    Engineer -->|6. Datasets limpios| Trainer[bgusttrainer: Entrenamiento Local]
    Trainer -->|7. Modelos compilados| Server[bgustserver: Servidor Inferencia]
    
    %% Puerta de Enlace y Cliente
    Client[Cliente / Dashboard] -->|8. HTTP/REST| Gateway[bgustforge: API Gateway & Orquestador]
    Gateway -->|Enrutamiento| Server
    Gateway -->|Enrutamiento| Flow[bgustflow: Ejecutor de Workflows]
    Gateway -->|Control de Contenedores| DockerDaemon[(Docker Daemon)]
    
    %% Simulación y Flujo
    Flow -->|Ejecución DAG| Simulator[bgustsimulator: Simulador de Entornos]
```

---

## 🔬 2. Líneas de Investigación de la Maestría

Para dar soporte científico e investigativo a tu maestría, se definen cuatro líneas de investigación estratégicas:

### Línea A: Arquitecturas y Sistemas de Inferencia Eficientes en el Edge (Edge-AI)
*   **Enfoque:** Optimización del consumo de hardware y memoria para modelos de Deep Learning ejecutados a nivel local (por ejemplo, utilizando el framework *Burn* en Rust para compilación a GPU nativa de forma eficiente).
*   **Problema de investigación:** ¿Cómo maximizar el rendimiento de inferencia y entrenamiento en hardware restringido sin sacrificar la precisión del modelo?

### Línea B: Orquestación Micro-Mantenida y MLOps Descentralizado
*   **Enfoque:** Patrones de aprovisionamiento reactivo y balanceo de carga en ecosistemas locales de IA empleando interfaces nativas (Docker API/Bollard, Rust/Axum).
*   **Problema de investigación:** Estrategias dinámicas para la orquestación segura y multi-tenant de contenedores de tareas de IA bajo demanda.

### Línea C: Ingeniería de Pipelines de Datos de Alto Rendimiento
*   **Enfoque:** ETL asíncrono sobre arquitecturas dirigidas por eventos (EDA) usando colas persistentes (Redpanda) y procesadores en memoria optimizados (Polars).
*   **Problema de investigación:** Reducción de latencia en la ingesta y curación de texto no estructurado masivo a través de arquitecturas de almacenamiento híbridas (SurrealDB + MinIO).

### Línea D: Programación Declarativa y Ejecución de Grafos Acíclicos Dirigidos (DAG) en Agentes de IA
*   **Enfoque:** Diseño de compiladores y motores de ejecución YAML-to-DAG que automatizan procesos secuenciales de razonamiento y acción con LLMs locales.
*   **Problema de investigación:** Modelado de tolerancia a fallos y simulación estocástica de estados (con generadores de eventos sintéticos) para flujos de trabajo autónomos.

---

## 📚 3. Estructura de Unidades Curriculares (Programa de Estudios)

A continuación se detallan las **5 Unidades Curriculares** propuestas para respaldar la formación de la maestría, mapeadas directamente a los módulos desarrollados en el ecosistema:

### 📖 Unidad I: Ingeniería de Ingestión y Pipeline de Datos (ETL)
*   **Microservicios de referencia:** `bgustscraper`, `bgustcrawler`, `bgustengineer`.
*   **Temas principales:**
    1.  *Rastreo Dinámico de la Web:* Ingesta mediante Playwright y emuladores sin cabeza (headless).
    2.  *Arquitectura Dirigida por Eventos:* Publicación-suscripción (Pub/Sub) con colas Kafka/Redpanda.
    3.  *Ingeniería de Características en Memoria:* Procesamiento paralelo y vectorizado con Polars en Rust.
    4.  *Persistencia en Data Lakes locales:* Gestión de objetos no estructurados en MinIO (compatible con AWS S3) y bases de datos híbridas (SurrealDB).
*   **Competencia final:** Diseñar y construir pipelines de datos robustos capaces de extraer, limpiar y estructurar miles de documentos web por minuto de forma asíncrona.

### 📖 Unidad II: Desarrollo de Modelos de Deep Learning y Visión en Rust (Edge AI)
*   **Microservicios de referencia:** `bgusttrainer`, `bgustreadimg`.
*   **Temas principales:**
    1.  *Deep Learning sin Python:* Introducción al ecosistema de IA en Rust (framework Burn).
    2.  *Visión por Computadora Local:* Diseño de pipelines de OCR (Optical Character Recognition) y análisis estructural de imágenes de documentos.
    3.  *Diseño de Backbones Neurales:* Implementación de redes neuronales convolucionales y transformadores eficientes.
    4.  *Entrenamiento y Serialización:* Guardado de pesos y exportación de modelos entrenados hacia entornos de producción.
*   **Competencia final:** Programar, entrenar y evaluar modelos de visión e inferencia directamente en Rust aprovechando la aceleración de GPU local.

### 📖 Unidad III: MLOps Avanzado: API Gateways y Orquestación con Docker (Gateway & Proxy)
*   **Microservicios de referencia:** `bgustforge`.
*   **Temas principales:**
    1.  *Gateways en Rust:* Construcción de servicios de alto rendimiento no-bloqueantes con Axum.
    2.  *Reverse Proxying Dinámico:* Redirección inteligente de peticiones http internas en base a rutas lógicas.
    3.  *Orquestación Programática de Docker:* Uso de `Bollard` para la creación, inicio y parada de contenedores dinámicos mediante el socket local de Docker.
    4.  *Seguridad Multi-Tenancy:* Inyección, validación y propagación de cabeceras de inquilino (`X-Bgust-Tenant-ID`) y registro WAL (Write-Ahead Logging) transaccional.
*   **Competencia final:** Desplegar una infraestructura central de enrutamiento que controle de forma segura y automatizada el ciclo de vida de los contenedores de tareas de IA.

### 📖 Unidad IV: Orquestación de Workflows y Simulación Estocástica (DAG Engine)
*   **Microservicios de referencia:** `bgustflow`, `bgustsimulator`.
*   **Temas principales:**
    1.  *Programación de Flujos Declarativos:* Parsing y validación de planes de ejecución YAML.
    2.  *Procesamiento de Grafos:* Teoría de grafos, manejo de dependencias y ejecución no lineal con `petgraph`.
    3.  *Simulación de Entornos:* Creación de generadores estocásticos de eventos de telemetría y simulación de fallos.
    4.  *Sistemas de Reintentos y Resiliencia:* Políticas de recuperación de fallos en la ejecución distribuidas de tareas.
*   **Competencia final:** Diseñar un motor de flujos programables (DAG) con capacidades de simulación previas para asegurar la ejecución correcta de las tareas.

### 📖 Unidad V: Arquitecturas Distribuidas e Infraestructura Cloud/Local Híbrida
*   **Componentes de referencia:** `docker-compose.yml`, `forge-monitor.sh`, SurrealDB, MLflow.
*   **Temas principales:**
    1.  *Virtualización Ligera:* Composición de entornos multi-contenedor con Docker Compose.
    2.  *Monitoreo y Alertas del Sistema:* Desarrollo de scripts bash estructurados para el control de demonios locales, validación de puertos y logs interactivos.
    3.  *Bases de Datos de Próxima Generación:* SurrealDB para el almacenamiento relacional, documental y vectorial consolidado.
    4.  *Registro de Experimentos (Model Registry):* Integración de MLflow para rastreo de parámetros y métricas de entrenamiento.
*   **Competencia final:** Levantar y supervisar una infraestructura unificada y monitorizada para el ciclo de vida completo de modelos y flujos de inteligencia artificial.
