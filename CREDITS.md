# Créditos y Atribuciones 📜

Este proyecto es posible gracias a la increíble comunidad de código abierto. A continuación se detallan las principales bibliotecas, herramientas y modelos utilizados en `bgustecosystem`.

## 🦀 Ecosistema Rust

-   **[Burn](https://burn.dev/):** Framework de Deep Learning en Rust utilizado para la ejecución del NLP Core.
-   **[Tokio](https://tokio.rs/):** Runtime asíncrono para la orquestación de tareas y red.
-   **[Reqwest](https://github.com/seanmonstar/reqwest):** Cliente HTTP para la descarga de documentos.
-   **[Scraper](https://github.com/causal-agent/scraper):** Parsing de HTML y selección de elementos CSS.
-   **[Clap](https://clap.rs/):** Procesamiento de argumentos de línea de comandos.
-   **[Indicatif](https://github.com/console-rs/indicatif):** Visualización de barras de progreso y estado.
-   **[Dialoguer](https://github.com/console-rs/dialoguer):** Interfaz interactiva de usuario en la terminal.
-   **[Tokenizers](https://github.com/huggingface/tokenizers):** Implementación de tokenización de Hugging Face para Rust.

## 🌐 Navegación y Extracción

-   **[Playwright](https://playwright.dev/):** Motor de automatización de navegadores utilizado para el procesamiento de sitios dinámicos.
-   **[Puppeteer-Extra-Plugin-Stealth](https://github.com/berstend/puppeteer-extra/tree/master/packages/puppeteer-extra-plugin-stealth):** Técnicas avanzadas de evasión para evitar detecciones de bots.
-   **[Cloudscraper](https://github.com/codemanki/cloudscraper):** Bypass a nivel de red para superar los retos TLS de Cloudflare.
-   **[Turndown](https://github.com/mixmark-io/turndown):** Conversor de HTML a Markdown (estilo Firecrawl) para entregar texto limpio al NLP Core.
-   **[Node.js](https://nodejs.org/):** Entorno de ejecución para los workers.

## 🧠 Inteligencia Artificial (NLP Core)

-   **[SmolLM2-135M-Instruct](https://huggingface.co/HuggingFaceTB/SmolLM2-135M-Instruct):** Modelo de lenguaje ultra-ligero de HuggingFaceTB utilizado para el análisis de cumplimiento legal.
-   **[Qwen (Arquitectura)](https://github.com/QwenLM/Qwen):** Referencia arquitectónica para el procesamiento de lenguaje natural en el core.

## 🛠️ Herramientas de Desarrollo

-   **[Gemini CLI](https://github.com/google/gemini-cli):** Agente de IA utilizado para la orquestación del desarrollo y diseño de este proyecto.
-   **[GCC (Git Context Controller)](https://github.com/aiyou-invest/gcc):** Herramienta de gestión de memoria y contexto para el desarrollo asistido por IA.

## 🚀 Arquitectura y Tácticas de Inferencia / Entrenamiento Eficiente

-   **[Unsloth AI](https://github.com/unslothai/unsloth):** Inspiración técnica para el diseño de derivaciones manuales de gradientes (*manual backward pass*), optimización de memoria QLoRA 4-bit (NF4) y offloading asíncrono de estados del optimizador AdamW hacia la memoria RAM.
-   **[Colibri (JustVugg/colibri)](https://github.com/JustVugg/colibri):** Concepto arquitectónico para la inferencia de modelos gigantes Mixture-of-Experts (MoE) mediante *disk-streaming* de expertos desde discos NVMe SSD utilizando `mmap` y optimizaciones SIMD AVX2.

---

Agradecemos a todos los mantenedores y contribuidores de estas tecnologías por proporcionar las bases de este ecosistema.
