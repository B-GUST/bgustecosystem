# Global Coding Conventions (GCC) & Core Architecture Constraints

**IMPORTANTE: Ninguna nueva implementación, feature o microservicio puede quebrantar las siguientes premisas estructurales.**

## 1. Arquitectura de Microservicios Independientes
*   **Aislamiento Físico y Lógico:** Cada microservicio debe ser completamente autónomo. No deben existir dependencias globales compartidas en tiempo de ejecución. 
*   **Recursos Empaquetados:** Cualquier recurso necesario (como modelos de IA, pesos, diccionarios) debe residir dentro de la carpeta `models/` (o su equivalente local) **dentro del propio directorio del microservicio** (ej. `bgustreadimg/models/`, `bgustscraper/models/`).

## 2. Ejecución 100% Local (Offline-First)
*   **Cero Llamadas Externas para Lógica Core:** Todos los modelos de Machine Learning, NLP, Visión Computacional o Generación de Texto deben ejecutarse localmente.
*   **Prohibido el uso de APIs externas** (como OpenAI, AWS Textract, S3 para runtime de inferencia) para el flujo principal de datos.
*   No se deben utilizar dependencias de red durante el procesamiento (ej. descargar pesos de Hugging Face en producción). Todo debe estar pre-cargado.

## 3. Rust como Lenguaje Principal
*   **Preferencia Absoluta:** Rust es el lenguaje primario del ecosistema (usado en `bgustdown`, `bgustreadimg`, `bgustengineer`, `bgustcrawler`). 
*   Cualquier nueva lógica de procesamiento pesado, concurrencia o manipulación de datos debe escribirse en Rust. 
*   *Excepción:* Servicios heredados o de scraping específico como `bgustscraper` (Node.js/Playwright) se mantienen, pero cualquier evolución hacia NLP o IA local debe buscar ser integrada en Rust (ej. ONNX vía `ort` o `candle`).

## 4. Optimización de Recursos en su Máxima Expresión
*   **Huella de Memoria Mínima:** Los binarios y la memoria en ejecución deben ser lo más pequeños posibles.
*   **Eliminación de Dependencias Innecesarias:** Evitar compilar SDKs masivos (como AWS/S3, PyTorch completo) dentro de los microservicios si no son absolutamente necesarios. Preferir `ort` puro o `candle` sobre frameworks pesados.
*   **Rendimiento:** Priorizar algoritmos heurísticos rápidos como primer filtro antes de encender modelos de Deep Learning (ej. usar `lopdf` antes de activar Surya OCR).
