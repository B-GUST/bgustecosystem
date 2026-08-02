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
*   **[bgustscraper](file:///home/august/code/bgustecosystem/bgustscraper):** Motor de scraping semántico avanzado que integra inteligencia de lenguaje local para la validación ética y legal.
*   **[bgustcrawler](file:///home/august/code/bgustecosystem/bgustcrawler):** Rastreador de red de alto rendimiento diseñado para descubrir y mapear dependencias y recursos.
*   **[bgustdown](file:///home/august/code/bgustecosystem/bgustdown):** Gestor optimizado de descarga asíncrona de archivos y flujos de datos.
*   **[bgustreadimg](file:///home/august/code/bgustecosystem/bgustreadimg):** Servicio de visión artificial y OCR estructurado para extraer información de documentos escaneados.

### 2. Procesamiento, Algoritmos y Orquestación
*   **[bgustalgorithms](file:///home/august/code/bgustecosystem/bgustalgorithms):** Microservicio dedicado que aloja 13 algoritmos analíticos puros no-neuronales (BFS, DFS, Greedy, PriorityQueue, PageRank, HMM Viterbi, Regresión Lineal/Logística, Coseno, Sentimiento Léxico, Nash, Monte Carlo, MoE Streamer).
*   **[bgustflow](file:///home/august/code/bgustecosystem/bgustflow):** Orquestador de flujos de trabajo en grafos dirigidos orientados a estado (State Graphs) con ejecutor de prioridad `BinaryHeap`.
*   **[bgustengineer](file:///home/august/code/bgustecosystem/bgustengineer):** Microservicio para generación automatizada de código y refactorización.

### 3. Entrenamiento, Forja y Servicio
*   **[bgusttrainer](file:///home/august/code/bgustecosystem/bgusttrainer):** Módulo para Deep Learning (BERT, Mamba, ISA, DQN), fine-tuning con gradientes manuales QLoRA y offloading asíncrono a RAM de optimizadores.
*   **[bgustforge](file:///home/august/code/bgustecosystem/bgustforge):** Forja de modelos, traductores isomórficos de embeddings y recetas de destilación.
*   **[bgustserver](file:///home/august/code/bgustecosystem/bgustserver):** API Gateway central y servidor de inferencia de baja latencia con bus Redpanda/Kafka.
*   **[bgustsimulator](file:///home/august/code/bgustecosystem/bgustsimulator):** Entorno de diagnóstico y estimación estocástica de costos de tokens.
*   **[bgustcli](file:///home/august/code/bgustecosystem/bgustcli):** Orquestador CLI interactivo (`bgustcli up --interactive`, `bgustcli status`, `bgustcli qlora`, `bgustcli moe-stream`).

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

## 📄 Licencia y Transición a BSL 1.1

A partir de la versión `0.2.0` (o equivalentes de transición para cada componente), el ecosistema **bgustecosystem** y sus microservicios dejan de utilizar la licencia MIT y adoptan la **Business Source License 1.1 (BSL 1.1)**. 

Este cambio está diseñado para proteger a los creadores (**Benito August / B-GUST**) de abusos comerciales a gran escala, permitiendo al mismo tiempo el acceso público al código fuente, su modificación y distribución para todos los fines de desarrollo y pruebas no productivas, así como para uso comercial en pequeña escala (entidades con un máximo de 5 empleados e ingresos brutos anuales menores a $100,000 USD).

Los términos de la licencia BSL 1.1 estipulan que el software se convertirá automáticamente en código de código abierto bajo la licencia **Apache License, Version 2.0** a los 4 años de su lanzamiento (Fecha de cambio: 12 de Julio de 2030).

Las versiones anteriores (versiones `0.1.x` e inferiores) siguen estando licenciadas bajo los términos de la licencia MIT original, preservada en los archivos [LICENSE-MIT](file:///home/august/code/bgustecosystem/LICENSE-MIT) de cada directorio.

Para más detalles, consulta el archivo [LICENSE](file:///home/august/code/bgustecosystem/LICENSE).
Para cualquier consulta o solicitud de licencia comercial comercial a gran escala, puedes contactarnos en:
*   **Sitio Web:** [bgustops.com](https://bgustops.com)
*   **Correo Electrónico:** [services@bgustops.com](mailto:services@bgustops.com)

