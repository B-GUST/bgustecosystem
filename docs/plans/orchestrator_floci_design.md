# Diseño del Nuevo Orquestador y API Gateway: bgustforge (Modelo Floci)

Este documento describe la arquitectura propuesta para el nuevo microservicio orquestador central **bgustforge**, el cual se construirá temporalmente en el directorio `/home/august/code/bgustforge-t` y adoptará los patrones de diseño inspirados en el emulador AWS **Floci**.

---

## 1. Visión y Reestructuración de Directorios

Una vez completado el desarrollo, el ecosistema se reorganizará de la siguiente manera:
*   **Contenedor Principal (`bgustecosystem/`):** El directorio raíz del proyecto (actualmente `bgustforge` en tu disco) se renombrará a `bgustecosystem` y actuará como el contenedor/workspace de todos los servicios.
*   **Orquestador Central (`bgustforge/`):** El código que construiremos en `/home/august/code/bgustforge-t` se renombrará a `bgustforge` y se colocará como un microservicio dentro del ecosistema. Su función será actuar como la **puerta de enlace única (API Gateway)** e interconectar y controlar el resto de microservicios.

```
bgustecosystem/ (Contenedor Workspace)
├── bgustforge/          <-- Nuevo Orquestador Central / Gateway (desde bgustforge-t)
├── bgustflow/           <-- Motor de flujos y grafos asíncronos (Axum)
├── bgustscraper/        <-- Extractor legal y semántico
├── bgustserver/         <-- Servidor de inferencia de modelos
├── bgusttrainer/        <-- Pipeline de entrenamiento
└── ... (otros microservicios)
```

---

## 2. Arquitectura Detallada de bgustforge (Orquestador)

El nuevo orquestador estará escrito en **Rust (Axum)** y constará de 4 módulos principales inspirados en el análisis de Floci:

```mermaid
flowchart TD
    Client[Cliente / Frontend bgustui] -->|HTTP Puerto 8080| Gateway[1. Gateway Router: Axum]
    Gateway -->|JWT / API Key| Auth[2. Multi-tenancy: Context Resolver]
    Auth -->|Decoración de Petición| Dispatcher{Dispatcher}
    
    Dispatcher -->|Proxy Reverso HTTP| bgustflow[bgustflow: Puerto 5005]
    Dispatcher -->|Proxy Reverso HTTP| bgustserver[bgustserver: Puerto 8000]
    
    Dispatcher -->|3. Docker API: Bollard| Docker[Bollard Container Lifecycle]
    Docker -->|Levantar Contenedor| TrainerJob[Contenedor bgusttrainer]
    
    Dispatcher -->|4. Persistencia WAL| WAL[(WAL Engine: local.log)]
```

### Módulo 1: Enrutador Gateway Multiprotocolo (`gateway.rs` / `proxy.rs`)
Al igual que Floci despacha peticiones a S3, DynamoDB o Lambda mediante un único puerto (`4566`), `bgustforge` escuchará en el puerto central (ej. `8080`) y enrutará las peticiones dinámicamente mediante **Proxy Reverso HTTP**:
*   Rutas `/v1/flows/*` o `/v1/threads/*` se redirigen a `bgustflow` (puerto `5005`).
*   Rutas `/v1/models/*` o `/v1/predict/*` se redirigen a `bgustserver` (puerto `8000`).
*   Rutas `/v1/scrape/*` se redirigen a `bgustscraper`.
*   Esto oculta la complejidad de los puertos internos de los microservicios a los clientes externos (como `bgustui`).

### Módulo 2: Multi-tenancy y Aislamiento de Contexto (`context.rs`)
Inspirado por el `RequestContext` y el `AccountResolver` de Floci:
*   El orquestador intercepta la petición, valida la autenticación (JWT/API-Key) y extrae el ID de usuario y el ID de proyecto/inquilino (`tenant_id`).
*   Genera un encabezado de contexto (ej. `X-Bgust-Tenant-ID`, `X-Bgust-User-ID`) y lo inyecta en la petición redirigida a los microservicios internos.
*   De este modo, `bgustflow` y `bgustserver` no necesitan preocuparse por re-autenticar al usuario; simplemente leen el encabezado de contexto y aíslan los datos en SurrealDB o directorios locales bajo esa clave.

### Módulo 3: Persistencia Ligera y WAL (`wal.rs`)
Inspirado por el `WalStorage` de Floci:
*   Para tareas críticas de orquestación (como arrancar un entrenamiento largo en `bgusttrainer` o despachar un scraping masivo), el orquestador registrará la transacción en un archivo de bitácora rápido en disco (`ecosystem.log` o similar) en formato JSON atómico antes de delegar la tarea.
*   Si el orquestador se apaga abruptamente, al reiniciar leerá el archivo de bitácora para verificar qué contenedores o tareas quedaron en estado inestable y recuperar su estado de ejecución.

### Módulo 4: Orquestación y Aislamiento de Contenedores (`docker.rs`)
Inspirado por el `ContainerLifecycleManager` de Floci:
*   Utilizaremos el crate **`bollard`** (cliente asíncrono oficial de Docker en Rust) para comunicarnos con el socket de Docker local (`/var/run/docker.sock`).
*   Cuando un flujo en `bgustflow` solicite un entrenamiento (`bgusttrainer`) o un scraping masivo (`bgustscraper`), el orquestador levantará dinámicamente un contenedor Docker específico para esa tarea, montando los volúmenes necesarios, y lo unirá a la red común del ecosistema (`bgust-network`).

---

## 3. Plan de Creación de bgustforge-t (Orquestador Temporal)

Para evitar romper el contexto de la terminal activa, el plan de creación de `bgustforge-t` es:

### Paso 1: Inicialización del Proyecto
Crear el directorio `/home/august/code/bgustforge-t` e inicializar un nuevo binario de Rust:
```bash
cargo new --bin /home/august/code/bgustforge-t
```

### Paso 2: Configurar Dependencias (`Cargo.toml`)
Configurar el proyecto con las herramientas necesarias para la pasarela y la interacción con Docker:
*   `axum` (servidor HTTP)
*   `tokio` (runtime asíncrono con características completas)
*   `hyper` y `hyper-util` / `reqwest` (para actuar como proxy HTTP reverso y despachar peticiones)
*   `bollard` (para control de contenedores de Docker)
*   `serde` y `serde_json` (para manipulación de JSON y WAL)
*   `tracing` y `tracing-subscriber` (para telemetría y logs)

### Paso 3: Implementación del Gateway y Proxy Reverso
Escribir la lógica en `bgustforge-t/src/main.rs` para capturar cualquier ruta entrante y mapearla a los puertos de los microservicios correspondientes, inyectando los headers de contexto del inquilino.

### Paso 4: Implementación de la API de Orquestación Docker
Añadir soporte en el orquestador para recibir peticiones como `POST /v1/jobs/containers` y levantar de forma dinámica contenedores Docker usando la API de Docker local a través del crate `bollard`.

---

*Por favor, evalúa este diseño y confírmame si procedo con la inicialización y construcción de la base del orquestador en `/home/august/code/bgustforge-t`.*
