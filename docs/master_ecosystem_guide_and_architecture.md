# Guía Maestra del Ecosistema B-GUST: Documentación Ejecutiva y Técnica de Arquitectura

**Estado**: DOCUMENTACIÓN OFICIAL E2E PARA AUDITORES E INVERSIONISTAS  
**Versión Ecosistema**: 0.2.0  
**Fecha**: 2026-08-02  
**Lenguaje**: Rust 2021 Edition (Strict Type Safety, Zero-Cost Abstractions)  

---

## 1. Visión Ejecutiva y Propósito de Negocio

**`bgustecosystem`** es un ecosistema modular de infraestructura, Inteligencia Artificial y orquestación MLOps diseñado bajo una estricta política **100% Offline-First / Local-First**.

### **Ventajas Competitivas Clave para Inversionistas y Auditores**:
1. **Gobernanza Cero-APIs**: Cero dependencia de servicios de terceros (OpenAI, Anthropic, AWS Bedrock). Todos los modelos, algoritmos y pipelines se ejecutan dentro del perímetro físico del cliente, garantizando cumplimiento regulatorio **RGPD, HIPAA y ISO/IEC 27001**.
2. **Eficiencia Extrema de Recursos (Sostenibilidad de Hardware)**:
   - Capacidad para **entrenar y adaptar** modelos de lenguaje (LLMs/SSMs) consumiendo menos de **100MB de VRAM adicional** mediante nuestra implementación de derivación analítica manual de gradientes para QLoRA (técnica Unsloth).
   - Capacidad para **ejecutar e inferir** modelos masivos de más de 30B+ parámetros (arquitecturas Mixture-of-Experts - MoE) en equipos con solo **6GB de VRAM y 14GB de RAM**, transmitiendo los expertos dinámicamente desde el disco NVMe SSD vía `mmap` (técnica Colibri).
3. **Diseño Hexagonal Estricto y Resiliencia en Rust**:
   - Todo el núcleo del ecosistema está escrito en **Rust nativo**, eliminando vulnerabilidades de corrupción de memoria, desbordamientos de buffer y *race conditions*.
   - Arquitectura desacoplada por microservicios autónomos que pueden operar de forma **independiente** o **conectados mediante API REST/gRPC y eventos Kafka/Redpanda**.

---

## 2. Ubicación y Estructura del CLI (`bgustcli`)

El cliente de orquestación **`bgustcli`** se encuentra almacenado como un crate totalmente independiente y desacoplado en la ruta:
📁 [`/home/august/code/bgustecosystem/bgustcli`](file:///home/august/code/bgustecosystem/bgustcli)

### **Estructura Interna de `bgustcli`**:
```
bgustcli/
├── Cargo.toml          # Dependencias aisladas (clap, dialoguer, reqwest, tokio)
└── src/
    ├── main.rs         # Entrypoint y parser de línea de comandos (Clap 4)
    ├── up.rs           # Orquestador de demonios y menú interactivo de selección
    ├── api.rs          # Cliente HTTP de invocación REST para cada microservicio
    ├── process.rs      # Gestor de PIDs, señales POSIX y ciclo de vida de procesos
    ├── secrets.rs      # Consola criptográfica (maestro encriptado AES-256-GCM)
    └── e2e.rs          # Suite de verificación End-to-End autónoma
```

### **Modos de Despliegue**:
- **Despliegue Interactivo**: Al ejecutar `bgustcli up --interactive`, el sistema presenta un menú interactivo con `dialoguer` que permite al operador seleccionar exactamente qué microservicios desea iniciar.
- **Despliegue Completo**: `bgustcli up` inicia la infraestructura Docker (SurrealDB, Redpanda, MinIO, MLflow) y todos los demonios del ecosistema.
- **Detención Limpia**: `bgustcli stop` envía señales de apagado elegante a todos los procesos registrados.

---

## 3. Catálogo Exhaustivo de Microservicios

El ecosistema está compuesto por **9 módulos y microservicios autónomos**:

```
                               +------------------------+
                               |     bgustserver        |
                               | (API Gateway & Ingest) |
                               +-----------+------------+
                                           |
    +-----------------+--------------------+--------------------+-----------------+
    |                 |                    |                    |                 |
    v                 v                    v                    v                 v
+---------+   +---------------+   +------------------+   +--------------+   +-----------+
| bgust   |   | bgust         |   | bgust            |   | bgust        |   | bgust     |
| flow    |   | algorithms    |   | trainer          |   | forge        |   | simulator |
| (DAG)   |   | (13 Algos)    |   | (Deep Learning)  |   | (Forja ML)   |   | (Diag)    |
+---------+   +---------------+   +------------------+   +--------------+   +-----------+
```

---

### 3.1. `bgustserver` (API Gateway & Ingesta)
- **Propósito**: Punto de entrada principal para peticiones REST externas y enrutamiento de eventos hacia el bus de mensajes Redpanda / Kafka.
- **Endpoints OpenAPI** (`GET /docs`):
  - `POST /crawl`: Encola tareas de scraping e ingesta de documentos.
  - `POST /simulate`: Solicita simulación de costos a `bgustsimulator`.
  - `GET /health`: Estado de salud de conectores.
- **Ciclo de Vida**: Se ejecuta en segundo plano (puerto dinámico `3000`). Mantiene la tabla de enrutamiento y valida firmas JWT.

### 3.2. `bgustalgorithms` (Microservicio de Algoritmos Puros)
- **Propósito**: Alojar exclusivamente algoritmos puros no-neuronales como piezas Lego reutilizables.
- **Catálogo de 13 Algoritmos**:
  1. `bfs`: Búsqueda en anchura y camino mínimo en grafos.
  2. `dfs`: Búsqueda en profundidad y recorrido de nodos.
  3. `greedy`: Búsqueda heurística voraz.
  4. `priority_queue`: Cola de prioridad binaria (`Node` + `BinaryHeap`).
  5. `pagerank`: Algoritmo de iteración de potencia para jerarquización de nodos.
  6. `hmm`: Modelo Oculto de Markov (algoritmos Viterbi y Forward).
  7. `linear_regression`: Regresión lineal MCO y descenso de gradiente.
  8. `logistic_regression`: Clasificación binaria sigmoide y Log Loss.
  9. `cosine_similarity`: Métricas de similitud vectorial y frecuencia de tokens.
  10. `sentiment_lexicon`: Clasificador emocional basado en léxico y reglas.
  11. `nash_equilibrium`: Equilibrio de Nash en estrategias mixtas (*Fictitious Play*).
  12. `monte_carlo_risk`: Simulación estocástica de riesgos e intervalos de confianza.
  13. `moe_expert_streamer`: Inferencia MoE mediante *disk-streaming* `mmap2` y Rayon SIMD.
- **Endpoints OpenAPI** (`GET /docs`):
  - `GET /algorithms`: Lista la metadata de todos los algoritmos disponibles.
  - `GET /algorithms/{name}`: Obtiene detalles de un algoritmo específico.
  - `POST /algorithms/{name}/run`: Ejecuta el algoritmo pasando un payload JSON.
- **Uso Aislado**: Puede compilarse e iniciarse de forma independiente sin depender de Docker:
  ```bash
  ./target/release/bgustalgorithms
  ```

### 3.3. `bgusttrainer` (Motor de Entrenamiento Deep Learning)
- **Propósito**: Ejecución exclusiva de modelos de Deep Learning pesados (BERT, Mamba, ISA, DQN) y fine-tuning de bajo recurso.
- **Innovaciones Incluidas**:
  - **QLoRA Manual Autograd**: Derivación analítica directa de gradientes para adaptadores LoRA congelando el modelo base en 4 bits.
  - **Paged Optimizer**: Offloading de momentos AdamW ($m, v$) hacia la memoria RAM del sistema.
- **Ciclo de Vida**: Procesa lotes de entrenamiento enviando métricas a MLflow y registrando checkpoints en safetensors.

### 3.4. `bgustforge` (Forja de Modelos y Traductores Isomórficos)
- **Propósito**: Gestión de recetas de modelos, destilación Transformer-to-SSM (Mamba/ISA) y traductores isomórficos de embeddings (Procrustes, K-Means, Decision Trees).
- **Endpoints OpenAPI** (`GET /docs`):
  - `GET /recipes`: Lista recetas de combinación de modelos guardadas en SurrealDB.
  - `POST /plan`: Planifica la destilación o ensamblaje de un nuevo modelo.

### 3.5. `bgustflow` (Motor de Orquestación DAG)
- **Propósito**: Ejecución de grafos dirigidos acíclicos (DAGs) de procesamiento (ej. ingestión legal, extracción, binarización y evaluación).
- **Scheduler**: Utiliza una cola de prioridad basada en `BinaryHeap` para ejecutar ramas independientes en paralelo.
- **Endpoints OpenAPI** (`GET /docs`):
  - `POST /v1/threads`: Crea e inicia la ejecución de un flujo de trabajo.
  - `GET /v1/threads/{id}/state`: Consulta el estado actual de la ejecución.

### 3.6. `bgustsimulator` (Servicio de Diagnóstico Preventivo)
- **Propósito**: Evaluación previa a la ingesta real mediante simulaciones Monte Carlo y equilibrio de teoría de juegos Nash para predecir costos de tokens y tasa de éxito sin consumir cómputo pesado.

### 3.7. `bgustcrawler` & `bgustscraper` (Ingesta y Extracción Distribución)
- **Propósito**: Crawling de sitios dinámicos, consumo de sitemaps y extracción de texto limpio en Markdown utilizando navegadores Headless (Playwright/Stealth) con evasión de retos TLS/Cloudflare.

### 3.8. `bgustreadimg` (Motor OCR Multimodal)
- **Propósito**: Parsing e inspección multimodal de imágenes y documentos escaneados.

### 3.9. `bgust-common` (Librería Compartida de Seguridad e Infraestructura)
- **Propósito**: Proporcionar funciones criptográficas comunes (AES-256-GCM, firma JWT), gestión de puerto dinámico (`bind_available`) y registro de servicios.

---

## 4. Lógica de Fábrica y Sistema de Bloques ("Forge & Block System")

El ecosistema opera mediante una **arquitectura de bloques acoplables tipo Lego (`LegoBlock`)**:

```
+------------------+      +--------------------+      +--------------------+
|  BERTBlock       | ---> |  MambaBlock        | ---> |  ISABlock          |
|  (Encoder NLP)   |      |  (SSM Secuencial)  |      |  (Atención Lineal) |
+------------------+      +--------------------+      +--------------------+
```

1. **Definición de Bloque**: Cada bloque implementa el contrato `LegoBlock`, recibiendo tensores de entrada y retornando la representación latente.
2. **Encadenamiento DAG**: En `bgustflow`, los nodos del flujo de trabajo hacen referencia a bloques de la forja (`ForgeModelNode`).
3. **Destilación Isomórfica**: Se puede tomar el conocimiento acumulado de un modelo pesado Transformer (BERT) y proyectarlo mediante traslación de matrices de Procrustes hacia un modelo ultraligero SSM (Mamba/ISA) que corre en CPU sin GPU.

---

## 5. Guía de Instalación, Prerrequisitos y Despliegue

### **Requisitos de Hardware Recomendados**:
- **CPU**: AMD Ryzen 5 8645HS (o equivalente 6 núcleos / 12 hilos con soporte AVX2).
- **RAM**: 14GB RAM del sistema.
- **GPU**: NVIDIA RTX 4050 (6GB VRAM) o equivalente.
- **Almacenamiento**: SSD NVMe con velocidad de lectura de 3000 MB/s.

### **Paso 1: Clonar e Instalar Prerrequisitos**
```bash
# Requisitos del SO (Linux)
sudo apt update && sudo apt install -y build-essential pkg-config libssl-dev docker.io docker-compose-v2

# Instalar toolchain de Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### **Paso 2: Compilación del Ecosistema Completo**
```bash
cd /home/august/code/bgustecosystem

# Compilación optimizada para producción
cargo build --release
```

### **Paso 3: Modos de Ejecución**

#### **A. Ejecución Interactiva (Seleccionar microservicios a levantar)**
```bash
./target/release/bgustcli up --interactive
```
*El sistema mostrará un menú dinámico:*
```
🤖 Selecciona los microservicios que deseas levantar:
[x] bgustalgorithms
[x] bgustsimulator
[x] bgustserver
[x] bgustflow
[ ] bgustforge
[ ] bgustscraper
```

#### **B. Ejecución Completa del Ecosistema**
```bash
./target/release/bgustcli up
```

#### **C. Verificación de Estado y Salud**
```bash
./target/release/bgustcli status
```

#### **D. Ejecución de un Microservicio Aislado (Sin Docker ni CLI)**
Si un desarrollador solo desea utilizar el servicio de algoritmos analíticos:
```bash
./target/release/bgustalgorithms
```
*El servicio se vinculará dinámicamente al puerto disponible (ej. 8088) y habilitará la documentación Swagger UI en `http://localhost:8088/docs`.*

---

## 6. Resumen de Gobernanza Criptográfica y Auditoría

- **Registro Criptográfico Encriptado**: Cuando el operador desbloquea la clave maestra (`bgustcli secrets unlock`), el archivo del registro de servicios (`registry.json.enc`) se almacena cifrado en disco mediante **AES-256-GCM**.
- **Autenticación JWT Multi-Tenant**: Toda petición entre microservicios requiere cabeceras de autorización Bearer JWT validadas por `bgust-common::auth`.
- **Trazabilidad GCC**: Todas las decisiones de diseño y cambios de código están firmados e indexados en el sistema de trazabilidad de contexto `.GCC/index.yaml`.
