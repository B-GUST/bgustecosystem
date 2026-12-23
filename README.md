# bgustforge 🚀

**Forja de Ingesta, Entrenamiento y Despliegue de Agentes e Inferencia de IA**

`bgustforge` es un ecosistema de grado industrial diseñado como una "forja" modular para el ciclo de vida completo de Inteligencia Artificial local. Abarca desde la ingesta de datos a gran escala y procesos ETL semánticos, hasta el entrenamiento/ajuste fino de modelos y el servicio de inferencia mediante APIs o agentes autónomos complejos.

Desarrollado bajo una **arquitectura descentralizada de microservicios independientes**, cada módulo del ecosistema está desacoplado y diseñado para operar de forma autónoma. El diseño permite a los desarrolladores consumir piezas selectas del sistema (por ejemplo, utilizar únicamente el motor de scraping, el orquestador de grafos, o el servidor de inferencia) o desplegar el ecosistema unificado para obtener un flujo de IA cerrado de extremo a extremo.

---

## 🏗️ Arquitectura del Ecosistema

El ecosistema se subdivide en una serie de microservicios especializados, distribuidos y optimizados para el rendimiento en hardware local:

```mermaid
flowchart TD
    Ingesta[Fuentes Web / Documentos] -->|Extracción Legal y Semántica| bgustscraper
    bgustscraper -->|Rastreo Masivo| bgustcrawler
    bgustcrawler -->|Descargas Distribuidas| bgustdown
    bgustdown -->|Procesamiento Visual/OCR| bgustreadimg
    bgustreadimg -->|Datasets Consolidados| bgusttrainer
    bgusttrainer -->|Modelos Ajustados| bgustforge
    bgustforge -->|Servicio de Inferencia| bgustserver
    
    bgustserver -->|Orquestación de Agentes Stateful| bgustflow
    bgustflow -->|Lógica Analítica & Algoritmos| bgustalgorithms
    bgustsimulator -->|Pruebas de Diagnóstico y Costos| bgustserver
    
    bgustcli[bgustcli Orchestrator] -->|Inicia / Administra| Ecosistema[Ecosistema Completo]
```

### 1. Ingesta y ETL Semántica
*   **[bgustscraper](./bgustscraper):** Motor de scraping semántico avanzado con caché local `redb`, clustering K-Means y validación de políticas.
*   **[bgustcrawler](./bgustcrawler):** Rastreador de red de alto rendimiento con Redpanda/Kafka, filtro de Bloom y almacenamiento en MinIO/S3.
*   **[bgustdown](./bgustdown):** Conversor nativo de documentos de oficina (DOCX, ODT, XLSX, CSV, PDF) a Markdown limpio para datasets (Rust + NAPI + MCP).
*   **[bgustreadimg](./bgustreadimg):** Servicio de visión artificial y OCR estructurado (Sauvola $O(N)$ + ONNX Runtime / PP-OCRv5) para extraer información de documentos escaneados.

### 2. Procesamiento, Algoritmos y Orquestación
*   **[bgustalgorithms](./bgustalgorithms):** Microservicio dedicado que aloja 13 algoritmos analíticos puros no-neuronales (BFS, DFS, Greedy, PriorityQueue, PageRank, HMM Viterbi, Regresión Lineal/Logística, Coseno, Sentimiento Léxico, Nash, Monte Carlo, MoE Streamer).
*   **[bgustflow](./bgustflow):** Orquestador de flujos de trabajo en grafos dirigidos orientados a estado (State Graphs) con ejecutor de prioridad `BinaryHeap`.
*   **[bgustengineer](./bgustengineer):** Microservicio para generación automatizada de código y refactorización.

### 3. Entrenamiento, Destilación, Inferencia y Servicio
*   **[bgustssm](./bgustssm):** Motor minimalista en Rust + C11/SIMD (AVX-512/AVX2) + CUDA para modelos Mamba-2, Hybrid SSM y Reversible SSM (`.bssm`) con memoria de estado constante $O(1)$, paginación 3-tier (`WeightPager`) y suite de evaluación `bgustssm eval`.
*   **[bgusttrainer](./bgusttrainer):** Pipeline de destilación MOHAWK Transformer → Reversible Mamba-2 (`bgust_distill`), cuantización `Q4_0`/`Q8_0` y seguimiento MLOps nativo en SurrealDB (`mlops_runs`, `mlops_metrics`, `mlops_model_versions`).
*   **[bgustinfer](./bgustinfer):** Servidor de inferencia OpenAI-compatible conectado a `bgustssm` y MinIO (`bgust-models`).
*   **[bgustforge](./bgustforge):** Forja de modelos, traductores isomórficos de embeddings y recetas de destilación.
*   **[bgustserver](./bgustserver):** API Gateway central con seguridad AES-256-GCM/JWT y bus Redpanda/Kafka.
*   **[bgustsimulator](./bgustsimulator):** Entorno de diagnóstico y estimación estocástica de costos de tokens.
*   **[bgustcli](./bgustcli):** Orquestador CLI interactivo (`bgustcli up --interactive`, `bgustcli status`, `bgustcli qlora`, `bgustcli moe-stream`).

---

## ⚙️ Principios de Diseño

1.  **Independencia de Servicios:** Ningún servicio está atado de manera rígida a otro. Cada componente cuenta con sus propios contratos de API expuestos vía HTTP/gRPC.
2.  **Eficiencia y Rendimiento Local:** Todo el núcleo está escrito en **Rust**, garantizando la mínima huella de memoria y latencias ultrabajas en entornos autohospedados.
3.  **Transparencia Legal e Integridad:** Los procesos de ingesta incorporan validación para asegurar que las políticas de cumplimiento sean respetadas de origen.

---

## 🛠️ Desarrollo Local y Despliegue con CLI

Este repositorio principal actúa como el paraguas organizativo y de desarrollo para el espacio de trabajo local (Workspace de Cargo).

```bash
# Compilar todo el ecosistema
cargo build --release

# Despliegue interactivo con selección de microservicios
./target/release/bgustcli up --interactive

# Despliegue unificado completo
./target/release/bgustcli up

# Verificación de salud y endpoints
./target/release/bgustcli status
```

---

## 📄 Licenciamiento (Dual Open Source + Comercial)

El ecosistema **B-GUST** se distribuye bajo un esquema abierto diseñado para facilitar la adopción comunitaria y académica con atribución obligatoria ([NOTICE](./NOTICE)), junto con licenciamiento comercial para despliegues propietarios o SaaS sin copyleft ([COMMERCIAL_LICENSE.md](./COMMERCIAL_LICENSE.md)):

*   **Plataforma y servicios del ecosistema** (este repositorio y microservicios): **Dual GNU AGPL-3.0** ([LICENSE](./LICENSE)) **+ Licencia Comercial B-GUST** ([COMMERCIAL_LICENSE.md](./COMMERCIAL_LICENSE.md)).
*   **Librerías y motor core** (`bgustssm`, `bgust-common`, `bgustcli`): **Apache License 2.0 + NOTICE** (adopción abierta con atribución obligatoria).
*   **Repositorios publicados previamente** (`bgustdown`, `bgustreadimg`, `bgustcrawler`, `bgustscraper`): mantienen su **Business Source License 1.1 (BSL-1.1)** original (fecha de cambio a Apache-2.0: 12 de julio de 2030).
*   **Versiones históricas (`<= 0.1.x`)**: conservan su licencia MIT original en [LICENSE-MIT](./LICENSE-MIT).

Para solicitudes de licencia comercial, soporte o acuerdos empresariales:
*   **Sitio Web:** [bgustops.com](https://bgustops.com)
*   **Correo Electrónico:** [services@bgustops.com](mailto:services@bgustops.com)

