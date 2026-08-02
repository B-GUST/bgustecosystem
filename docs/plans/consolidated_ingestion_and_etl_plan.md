# Plan de Acción: Ingesta Consolidada y Pipeline ETL 🛠️

Este documento define la reestructuración de los módulos de ingesta (`bgustdown`, `bgustscraper`, `bgustcrawler`) y el roadmap incremental para consolidar la fase de preparación de datos del ecosistema de manera autónoma y modular.

---

## 🏛️ 1. Roles y Responsabilidades de Ingesta

Para eliminar la duplicidad de código y maximizar la modularidad (permitiendo que la comunidad adopte piezas individuales o el ecosistema completo), definimos los límites de cada componente de la siguiente manera:

```
                  ┌──────────────────────────────────────────────┐
                  │          [ bgustcrawler ] (Servicio)          │
                  │  - Orquestación y Scheduler de Ingesta      │
                  │  - Cola de URLs (Kafka) y deduplicación     │
                  └──────────────┬────────────────────────┬──────┘
                                 │                        │
                                 ▼                        ▼
                   ┌──────────────────────────┐    ┌──────────────┐
                   │     [ bgustscraper ]     │    │ [ bgustdown ]│
                   │        (Librería)        │    │  (Librería)  │
                   │  - Bypass de anti-bots   │    │  - PDF/Excel │
                   │  - Extracción de HTML    │    │    a Markdown│
                   └──────────────────────────┘    └──────────────┘
```

### A. `bgustscraper` (Librería - Sin Estado)
*   **Propósito:** Proveer el motor de evasión anti-bot y descargas brutas de páginas web.
*   **Funciones:** Búsqueda en DuckDuckGo, bypass de Cloudflare (TLS/Playwright stealth), diagnóstico de CAPTCHAs.
*   **Uso:** Consumido por `bgustcrawler` o por usuarios externos como CLI/librería rápida.

### B. `bgustdown` (Librería - Sin Estado)
*   **Propósito:** Motor de conversión de formatos binarios y NLP.
*   **Funciones:** Conversión de DOCX, ODT, XLSX, PDF, CSV e imágenes (consumiendo `bgustreadimg`) a Markdown limpio y Arrow.
*   **Uso:** Biblioteca independiente para análisis de documentos locales.

### C. `bgustcrawler` (Servicio Daemon - Con Estado)
*   **Propósito (Redefinido):** Orquestador de ingesta distribuido a escala.
*   **Funciones Diferenciadoras:**
    1.  **Consumidor Redpanda/Kafka:** Lee las tareas de scraping de la cola en tiempo real.
    2.  **Planificador de Tareas (Scheduler):** Ejecuta rutinas periódicas configuradas en SurrealDB (ej: capturar la tasa del BCV de lunes a viernes en horarios específicos).
    3.  **Frontera de URLs (Queue & Crawl-Limit):** Deduplicación de enlaces visitados (filtro Bloom local) y control de cortesía (respetar `robots.txt` y ancho de banda).
    4.  **Enlace de Componentes:** Descarga el contenido, invoca a `bgustscraper` si es HTML dinámico, o a `bgustdown` si es un archivo de oficina/PDF, y publica los resultados listos en la cola `crawl_results` para `bgustengineer`.

---

## 📈 2. Roadmap de Implementación Incremental (Paso a Paso)

### Fase 1: Sincronización e Integración de Dependencias
*   **Paso 1.1:** Añadir `bgustdown` y `bgustscraper` como dependencias locales (vía path) en el [Cargo.toml](file:///home/august/code/bgust-nlp-ecosystem/bgustcrawler/Cargo.toml) de `bgustcrawler`.
*   **Paso 1.2:** Remover los archivos duplicados de parsing y scraping en `bgustcrawler/src/extractor.rs` y `bgustcrawler/src/worker.rs`. Redefinirlos para que realicen llamadas directas a las APIs unificadas de las librerías `bgustdown` y `bgustscraper`.

### Fase 2: Robustez del Servicio `bgustcrawler`
*   **Paso 2.1 (Planificación):** Implementar la lógica del planificador (Scheduler) para tareas recurrentes usando `tokio-cron-scheduler`.
*   **Paso 2.2 (Deduplicación):** Integrar un filtro Bloom en memoria para evitar el procesamiento redundante de URLs ya escaneadas.

### Fase 3: ETL & Ingeniería con `bgustengineer`
*   **Paso 3.1:** Implementar en `bgustengineer` la limpieza real de redundancias usando Polars.
*   **Paso 3.2:** Integrar el NLP Core de tokenización y exportación binaria en archivos Parquet antes de enviar a `bgusttrainer`.

---

## 🚦 Protocolo de Aprobación
¿Confirmas que el diseño de responsabilidades y la redefinición de `bgustcrawler` como orquestador distribuido / scheduler es el camino correcto para proceder con la Fase 1?
