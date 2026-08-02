# Reporte de Auditoría MLOps Legal e Integración de Arquitectura Mamba 🏛️

Este documento contiene la auditoría de los 4 dolores de MLOps del ecosistema y el Roadmap técnico para la integración de State Space Models (Mamba).

---

## 📍 1. Validación de Entorno

*   **Ubicación Absoluta de Trabajo:** `/home/august/code/bgust-nlp-ecosystem`
*   **Estado de Git en el Ecosistema:** El directorio raíz es un contenedor monorrepo sin inicializar en git, pero los submódulos activos se encuentran en las siguientes ramas locales:
    *   `bgustdown` -> Rama: `main` (Versión `0.1.4` publicada en Crates.io/NPM)
    *   `bgustreadimg` -> Rama: `main` (Versión `0.1.4` publicada en GitHub)
    *   `bgustdown-landing` -> Rama: `main` (Cambios visuales e interactivos publicados en GitHub)

---

## 📊 2. Fase 1: Auditoría de Diferenciadores (Los 4 Dolores de MLOps)

### 1. Gateway de Ingesta Semántica
*   **Estado:** 🟡 **Incompleto / Brecha**
*   **Análisis:**
    *   [bgustdown](file:///home/august/code/bgust-nlp-ecosystem/bgustdown) convierte formatos de Office (`.docx`, `.xlsx`, `.odt`) a Markdown estructurado con tablas y cabeceras deterministas.
    *   Sin embargo, el parsing de PDF en [bgustdown/src/converters/pdf_conv.rs](file:///home/august/code/bgust-nlp-ecosystem/bgustdown/src/converters/pdf_conv.rs) se basa en `pdf_extract`, el cual extrae el texto de manera secuencial lineal como texto plano sin preservar la jerarquía de títulos del documento legal, ni reconstruir tablas vectoriales.
*   **Brecha de Implementación:** Requerimos estructurar un clasificador jerárquico local (por ejemplo, analizando el tamaño y estilo de las fuentes de bloques de texto extraídos de PDFs vectoriales) para inyectar etiquetas estructuradas (`#`, `##`, `###`) en el Markdown de salida.

### 2. Optimizador de Costos (Tokenizador)
*   **Estado:** 🔴 **No Detectado (Esqueleto)**
*   **Análisis:**
    *   El microservicio [bgustengineer](file:///home/august/code/bgust-nlp-ecosystem/bgustengineer) contiene únicamente la estructura básica de consumo de Kafka/Redpanda.
    *   La función `process_data` es solo una declaración vacía que no realiza análisis de tokens, ni remueve redundancias repetitivas de los contratos legales (como cláusulas boilerplate estándar), ni formatea los datos a binario.
*   **Brecha de Implementación:** Es necesario integrar el NLP Core de tokenización local (utilizando la biblioteca `tokenizers` de Hugging Face y los pesos de `SmolLM2-135M` alojados en `models/nlp-core/`) directamente en la fase ETL de `bgustengineer` para calcular el número de tokens real antes de la cola de entrenamiento y exportar los datos pre-tokenizados en archivos binarios optimizados (como Parquet o Arrow con tensores planos) listos para la GPU.

### 3. Gobernanza y Linaje
*   **Estado:** 🔴 **No Detectado (Esqueleto)**
*   **Análisis:**
    *   El módulo de entrenamiento [bgusttrainer](file:///home/august/code/bgust-nlp-ecosystem/bgusttrainer) inicia ejecuciones en MLflow (mediante reqwest a la API REST) en `execute_training`, pero no asocia de ninguna manera hashes criptográficos de auditoría con la corrida de entrenamiento.
*   **Brecha de Implementación:** Debemos modificar la fase de ingesta para calcular un hash criptográfico SHA-256 único de cada documento original (PDF/DOCX). Este hash se debe adjuntar como metadato al mensaje en Redpanda y finalmente registrarse como un `tag` o `parameter` de auditoría en la corrida de MLflow en `bgusttrainer/src/mlflow.rs`, permitiendo auditoría retrospectiva de datos de entrenamiento (Data Lineage).

### 4. Monitoreo de Colapso de Red (Olvido Catastrófico)
*   **Estado:** 🔴 **No Detectado**
*   **Análisis:**
    *   [bgusttrainer/src/main.rs](file:///home/august/code/bgust-nlp-ecosystem/bgusttrainer/src/main.rs) define una arquitectura estándar de BERT utilizando el framework `burn`, pero carece por completo de lógica de monitoreo de pérdida del dominio base o detección temprana de colapso de vocabulario.
*   **Brecha de Implementación:** Implementar un callback de validación durante el entrenamiento que evalúe periódicamente la perplejidad del modelo en un subconjunto de documentos legales base de control. Si la perplejidad en este conjunto de referencia aumenta por encima de un umbral tolerado (lo que indica que el modelo está olvidando sus bases lingüísticas legales en favor de la tarea específica), el proceso detiene el fine-tuning de forma temprana (Early Stopping).

---

## 🗺️ 3. Fase 2: Roadmap de Integración Mamba (SSM)

### Tarea A. Embedding y Estructura de Entrada
*   **Detalle Técnico:** A diferencia de los Transformers, Mamba no requiere codificación de posición (Positional Embeddings) porque hereda la causalidad temporal estricta de las RNNs a través de su representación recursiva.
*   **Ajuste en ETL (`bgustengineer`):** Eliminaremos cualquier inyección de metadatos de posicionamiento posicional en los tensores de embeddings y estructuraremos la secuencia de tokens en tensores bidimensionales continuos `[batch_size, sequence_length]` representados en Apache Arrow para optimizar el transporte y carga zero-copy.

### Tarea B. Backend y Librerías de Entrenamiento (`bgusttrainer`)
Dado que `bgusttrainer` está escrito en Rust usando **Burn**, tenemos dos vías para soportar Mamba:
1.  **Vía Híbrida (Recomendada para Velocidad de Desarrollo):** Configurar en `bgusttrainer` un subproceso de ejecución en Python que invoque a PyTorch con la librería oficial `mamba-ssm` optimizada en CUDA Kernels.
2.  **Vía Nativa en Rust (Máximo Rendimiento):** Portar las ecuaciones de discretización y escaneo paralelo de Mamba a Burn:
    *   $\mathbf{A}_t = \exp(\Delta_t \mathbf{A})$
    *   $\mathbf{B}_t = (\Delta_t \mathbf{B}) \mathbf{x}_t$
    *   Implementar un scan asociativo paralelo sobre `Wgpu` o `Cuda` de Burn.

### Tarea C. Modificación de la Orquestación (`bgustserver`)
*   Se agregará un nuevo tipo de nodo de tarea en el grafo de dependencias de `petgraph` en [bgustserver/src/orchestrator.rs](file:///home/august/code/bgust-nlp-ecosystem/bgustserver/src/orchestrator.rs) denominado `MambaPretrainingTask` que dispache la señal de entrenamiento a Kafka para ser procesada por el nuevo pipeline SSM.

---

## 🛠️ 4. Plan de Ingesta Racionalizada (Crawler + Down)

Para eliminar la redundancia de código entre `bgustcrawler` y `bgustdown`:

```
[ bgustcrawler ] (Busca links, resuelve CAPTCHAs, navega)
       │
       ▼ (Envía archivo descargado)
  [ bgustdown ] (Librería Core: Convierte PDF/Office a Markdown y Arrow)
       │
       ▼ (Envía datos limpios serializados)
[ Redpanda / Kafka ] ──► [ bgustengineer ]
```

*   **Acción:** Reemplazaremos los módulos duplicados en [bgustcrawler/src/extractor.rs](file:///home/august/code/bgust-nlp-ecosystem/bgustcrawler/src/extractor.rs) para que actúen puramente como un resolvedor de enlaces y orquestador de descarga, delegando toda la conversión de documentos pesada en la biblioteca local `bgustdown` en lugar de replicar el código de parsing de archivos.
