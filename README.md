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
    bgusttrainer -->|Modelos Ajustados| bgustserver
    
    bgustserver -->|Inferencia / APIs / Tools| bgustflow
    bgustflow -->|Orquestador de Agentes Stateful| bgustserver
    
    bgustsimulator -->|Pruebas de Carga e Integridad| bgustserver
    bgustengineer -->|Generación de Código Asistida| bgustflow
```

### 1. Ingesta y ETL Semántica
*   **[bgustscraper](file:///home/august/code/bgustforge/bgustscraper):** Motor de scraping semántico avanzado que integra inteligencia de lenguaje local (SLM) para la validación ética y legal de términos de servicio y robots.txt antes de la extracción de información.
*   **[bgustcrawler](file:///home/august/code/bgustforge/bgustcrawler):** Rastreador de red de alto rendimiento diseñado para descubrir y mapear dependencias y recursos de forma semántica.
*   **[bgustdown](file:///home/august/code/bgustforge/bgustdown):** Gestor optimizado de descarga asíncrona de archivos y flujos de datos.
*   **[bgustreadimg](file:///home/august/code/bgustforge/bgustreadimg):** Servicio de visión artificial y OCR estructurado para extraer información de documentos escaneados e imágenes de manera semántica.

### 2. Procesamiento y Orquestación de Agentes
*   **[bgustflow](file:///home/august/code/bgustforge/bgustflow):** Orquestador de flujos de trabajo y agentes de IA autónomos. Utiliza grafos dirigidos orientados a estado (State Graphs) con almacenamiento de checkpoints persistentes en SurrealDB. Integra un servidor **Axum** para soportar comunicaciones asíncronas y eventos en tiempo real (SSE/WebSockets).
*   **[bgustengineer](file:///home/august/code/bgustforge/bgustengineer):** Microservicio especializado en la generación automatizada de código y refactorización asistida por IA para acelerar desarrollos.

### 3. Entrenamiento y Servicio (Serving)
*   **[bgusttrainer](file:///home/august/code/bgustforge/bgusttrainer):** Módulo encargado de la preparación de conjuntos de datos (Dataset curation) y la orquestación del entrenamiento local, fine-tuning y optimización de modelos de lenguaje.
*   **[bgustserver](file:///home/august/code/bgustforge/bgustserver):** API Gateway central y servidor de inferencia de baja latencia encargado de exponer los modelos de la forja y proveer un catálogo de herramientas (tools) del ecosistema.
*   **[bgustsimulator](file:///home/august/code/bgustforge/bgustsimulator):** Entorno de pruebas de carga y simulación diseñado para estresar las APIs de inferencia y evaluar la resiliencia del ecosistema bajo demanda extrema.

---

## ⚙️ Principios de Diseño

1.  **Independencia de Servicios:** Ningún servicio está atado de manera rígida a otro. Cada componente cuenta con sus propios contratos de API expuestos vía HTTP/gRPC.
2.  **Eficiencia y Rendimiento Local:** La mayoría de los servicios de procesamiento y servicio están escritos en **Rust**, garantizando la mínima huella de memoria y latencias ultrabajas en entornos autohospedados.
3.  **Transparencia Legal e Integridad:** Los procesos de ingesta incorporan validación por IA para asegurar que las políticas de cumplimiento sean respetadas de origen.

---

## 🛠️ Desarrollo Local

Este repositorio principal actúa como el paraguas organizativo y de desarrollo para el espacio de trabajo local (Workspace de Cargo). Los repositorios individuales de cada microservicio se mantienen de forma independiente para facilitar despliegues modulares en producción.

Para levantar el entorno completo de forma orquestada, consulta el archivo [docker-compose.yml](file:///home/august/code/bgustecosystem/docker-compose.yml) y el script de monitoreo [forge-monitor.sh](file:///home/august/code/bgustecosystem/forge-monitor.sh).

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

