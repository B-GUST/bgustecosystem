# Plan de Acción: Fase de Entrenamiento y Sincronización de Linaje (`bgusttrainer`) 🚀

Este plan de acción detalla la transición al desarrollo del módulo de entrenamiento (`bgusttrainer`), resolviendo las brechas de Gobernanza/Linaje y Prevención de Olvido Catastrófico de manera genérica y multi-cliente (multi-tenant) bajo la marca **BGUST Forge**, basándose en la experiencia de arquitectura de `rust-bert`.

---

## 🏷️ 1. Identidad de Marca: Renombrado a `bgustforge`
Actualizaremos las referencias conceptuales en la documentación. Como el cambio físico del nombre del directorio raíz (`bgust-nlp-ecosystem` -> `bgustforge`) ocurre a nivel de sistema operativo y alteraría la ruta de montaje actual de la herramienta, se recomienda que el usuario ejecute el cambio al final del flujo en su terminal física con:
```bash
mv ~/code/bgust-nlp-ecosystem ~/code/bgustforge
```

---

## 🏛️ 2. Fase de Entrenamiento (`bgusttrainer`): Objetivos Clave y Lecciones de `rust-bert`

### A. Soporte para Cabezales de Tareas Múltiples (Multi-Functional Heads)
*   **Aporte:** Al igual que `rust-bert`, el módulo no se limitará a una sola tarea. Soportará múltiples cabezales de salida sobre la base de embeddings del Transformer para diferentes tipos de proyectos:
    1.  **Masked LM Head (Pre-entrenamiento / Adaptación de Dominio):** Para predicción de tokens enmascarados.
    2.  **Sequence Classification Head (Clasificación / Sentimiento / Intenciones):** Para asignar etiquetas globales a una secuencia completa.
    3.  **Token Classification Head (NER / Extracción de Entidades):** Para clasificar cada token de forma individual.

### B. Inicialización desde Checkpoints Pre-entrenados (Safetensors)
*   **Aporte:** Habilitar la importación directa de pesos en formato `safetensors` (estándar seguro de Hugging Face) para poder realizar Transfer Learning o Fine-Tuning a partir de checkpoints existentes en la comunidad, sin tener que entrenar desde cero.

### C. Gobernanza y Linaje de Datos (MLflow Integration)
*   **Problema:** MLflow inicia corridas vacías sin asociar los datos reales ni hashes de auditoría.
*   **Solución:** Modificar `bgusttrainer/src/mlflow.rs` para implementar el registro de parámetros y tags dinámicos mediante la API REST de MLflow:
    *   `client_id`, `project_id`, `domain` (Auditoría multi-tenant).
    *   `sha256` (Hash criptográfico del documento fuente para asegurar integridad).
    *   `parquet_path` (Puntero al set de datos pre-tokenizado).
    *   `url` (Origen de la información).

### D. Consumo y Lectura de Datos (`polars`)
*   **Implementación:** Añadir `polars` con la característica `parquet` en `bgusttrainer/Cargo.toml` para cargar de forma segura y zero-copy los tokens binarios de los archivos `.parquet` generados en `downloads/processed/` por `bgustengineer`.

### E. Prevención de Olvido Catastrófico (Early Stopping Callback)
*   **Problema:** Durante el fine-tuning específico del dominio, las redes tienden a perder capacidades lingüísticas base generales (olvido catastrófico).
*   **Solución:**
    1.  Cargar un "Control Dataset" o Benchmark de referencia asociado al proyecto.
    2.  Implementar un callback de validación periódico que evalúe la **perplejidad (perplexity)** del modelo en este dataset de control.
    3.  Si la perplejidad sobrepasa un umbral crítico tolerado (ej. incremento mayor al 15% con respecto a la perplejidad inicial), el entrenamiento detiene la ejecución inmediatamente (Early Stopping) para resguardar la estabilidad de la red.

---

## 🛠️ 3. Tareas Detalladas de Implementación

### Paso 1: Actualización de Dependencias (`bgusttrainer/Cargo.toml`)
*   Añadir `polars = { version = "0.41.3", features = ["parquet"] }` al manifiesto para habilitar lectura nativa de Parquet.
*   Añadir `safetensors = "0.4"` para soporte de carga de pesos estándar.

### Paso 2: Ampliación de la API de MLflow (`bgusttrainer/src/mlflow.rs`)
*   Añadir los métodos:
    *   `log_parameter(run_id, key, value)`
    *   `set_tag(run_id, key, value)`
    *   `log_metric(run_id, key, value, step)`

### Paso 3: Rediseño del Modelo Híbrido (`bgusttrainer/src/model.rs`)
*   Refactorizar el modelo BERT en Burn para abstraer el backbone del encoder y soportar cabezales dinámicos (`MaskedLMHead`, `ClassificationHead`, `TokenClassificationHead`) según los requerimientos cargados dinámicamente del `project_id`.

### Paso 4: Orquestación del Entrenamiento (`bgusttrainer/src/main.rs`)
*   Modificar el bucle de procesamiento de Kafka en `bgusttrainer`:
    1.  Consumir mensajes del topic `training_tasks`.
    2.  Iniciar la corrida de MLflow.
    3.  Registrar los metadatos de auditoría como parámetros y tags.
    4.  Cargar los tokens desde el archivo Parquet.
    5.  Alimentar los tensores a la arquitectura del modelo BERT en Burn.
    6.  Evaluar perplejidad contra el control dataset y disparar el corte temprano si se detecta colapso.

---

## 🚦 Aprobación del Plan
¿Deseas que procedamos a implementar esta fase siguiendo los pasos definidos?
