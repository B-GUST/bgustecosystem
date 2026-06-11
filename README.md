# bgustscraper 🚀

**Ingesta Robusta, Legal y Semántica para Ecosistemas de NLP.**

`bgustscraper` es una herramienta de scraping avanzada diseñada para alimentar canales de datos RAG (Retrieval-Augmented Generation) de forma ética y eficiente. A diferencia de los scrapers tradicionales, integra un núcleo de IA local para validar el cumplimiento legal y el análisis semántico de los sitios web antes de proceder con la extracción de documentos.

## 🌟 Visión

La visión de `bgustscraper` es cerrar la brecha entre la recopilación de datos a gran escala y la responsabilidad legal. En un mundo donde el contenido web está cada vez más protegido, nuestro motor utiliza modelos de lenguaje pequeños (SLMs) para "leer" y "entender" los términos de servicio, asegurando que cada descarga sea permitida y atribuida correctamente.

## 🏗️ Arquitectura

El proyecto está construido bajo una arquitectura híbrida Multi-Motor de alto rendimiento:

-   **Core (Rust):** Gestión de concurrencia, orquestación de tareas y motor de inferencia local utilizando `Burn`.
-   **Motor 1: Stealth Worker (Playwright/Node.js):** Navegación dinámica con evasión activa (`navigator` spoofing) para evitar bloqueos y procesar sitios dinámicos.
-   **Motor 2: TLS Bypass (Cloudscraper):** Respaldo automático a nivel de red para superar "Firewalls" y retos de Cloudflare.
-   **Motor 3: Deep Scan:** Búsqueda activa e interacción automática con botones dinámicos de descarga.
-   **Markdown Converter:** Limpieza del HTML usando `turndown` para entregar resultados semánticos listos para ingesta de LLMs (estilo Firecrawl).
-   **NLP Core (Local):** Basado en `SmolLM2-135M`, encargado de la toma de decisiones sobre legalidad y relevancia semántica.

### Estructura del Repositorio

-   `src/`: Código fuente principal en Rust.
    -   `main.rs`: Orquestador de la CLI y flujo de trabajo.
    -   `legal.rs`: Módulo de cumplimiento con integración de IA local.
    -   `worker.rs`: Puente hacia el proceso Playwright.
    -   `extractor.rs`: Lógica de detección y filtrado de documentos.
    -   `search.rs`: Integración con DuckDuckGo para resolución de semillas.
-   `worker/`: Microservicio en Node.js para navegación con Playwright.
-   `models/`: Almacenamiento local para pesos y tokenizers del NLP Core.
-   `downloads/`: Directorio predeterminado para los archivos extraídos.

## 🚀 Instalación

### Requisitos Previos

-   [Rust](https://rustup.rs/) (Edición 2021)
-   [Node.js](https://nodejs.org/) (v18+)
-   [Playwright](https://playwright.dev/)

### Pasos

1.  **Clonar el repositorio:**
    ```bash
    git clone https://github.com/tu-usuario/bgustscraper.git
    cd bgustscraper
    ```

2.  **Instalar dependencias del Worker:**
    ```bash
    cd worker
    npm install
    npx playwright install chromium
    cd ..
    ```

3.  **Compilar el proyecto:**
    ```bash
    cargo build --release
    ```

## 🛠️ Uso

### Modo Interactivo
Simplemente ejecuta el binario y sigue las instrucciones en pantalla:
```bash
./target/release/bgustscraper
```

### Búsqueda Directa
Puedes pasar una URL o un prompt de búsqueda como argumento posicional:
```bash
./target/release/bgustscraper "Leyes ambientales de Venezuela PDF"
```

> **Nota (Coming Soon):** La funcionalidad de Modo Visual (bandera `-v`) está actualmente en cola de desarrollo para futuras optimizaciones de rendering y manejo de IPC en Linux.

## ⚖️ Ética y Legalidad

`bgustscraper` prioriza el archivo `robots.txt` y las páginas de términos legales detectadas en el sitio. Si el análisis semántico local determina que el sitio prohíbe el scraping automatizado, la tarea se detendrá inmediatamente para proteger la integridad legal del usuario.

## 📜 Licencia y Créditos

Este proyecto se distribuye bajo la licencia MIT. Consulta el archivo [CREDITS.md](./CREDITS.md) para ver la lista completa de bibliotecas de terceros y modelos de IA utilizados.
