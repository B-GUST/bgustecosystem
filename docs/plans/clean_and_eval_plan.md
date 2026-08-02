# Plan de Limpieza de Repositorio y Análisis de Floci & bgustflow

Este documento detalla el plan de acción para corregir el repositorio [bgustforge](file:///home/august/code/bgustforge), junto con un análisis técnico profundo sobre el emulador AWS **Floci** y la viabilidad de integrar **Axum** en **bgustflow** bajo la filosofía de **LangGraph**.

---

## Parte 1: Plan de Limpieza y Reestructuración del Repositorio

Actualmente, el repositorio principal contiene archivos rastreados y configuraciones que interfieren con su propósito. El plan de saneamiento consiste en:

1.  **Eliminar Punteros de Submódulos Rotos:**
    Los directorios como `bgustcrawler`, `bgustscraper`, etc., tienen carpetas `.git` internas, lo que hace que Git los rastree como enlaces de submódulos (`160000`) vacíos e incorrectos. Ejecutaremos:
    ```bash
    git rm --cached bgustcrawler bgustdown bgustdown-landing bgustengineer bgustflow bgustreadimg bgustscraper bgustserver bgustsimulator bgusttrainer
    ```
    *(Nota: Esto no borrará tus archivos locales en el disco, sólo los removerá del índice de Git).*
2.  **Ignorar Carpetas de Trabajo Local:**
    Modificaremos [.gitignore](file:///home/august/code/bgustforge/.gitignore) para que ignore estas carpetas de microservicios, además de la carpeta `.GCC` y el directorio `docs` (que indicas es sólo para tu consumo local).
3.  **Migrar la Interfaz `bgustui`:**
    *   Moveremos el contenido del directorio local `bgustui` al nuevo repositorio ya clonado en `/home/august/code/bgustforge-ui`.
    *   Removeremos `"bgustui"` de los `members` en el [Cargo.toml](file:///home/august/code/bgustforge/Cargo.toml) raíz.
    *   Eliminaremos la carpeta `bgustui` física del repositorio `bgustforge`.
4.  **Actualizar el README:**
    Reescribiremos el [README.md](file:///home/august/code/bgustforge/README.md) del repositorio raíz para que deje de hablar sólo de `bgustscraper` y pase a describir todo el ecosistema de la Forja de IA y su arquitectura de microservicios independientes de forma técnica.

---

## Parte 2: Análisis Técnico Profundo de Floci (Local AWS Emulator)

[Floci](file:///home/august/code/floci) es un emulador local de servicios AWS escrito en Java utilizando **Quarkus** y compilado a binarios nativos optimizados usando **GraalVM**. Este análisis se centra en cómo gestiona su arquitectura de red, enrutamiento multiprotocolo, persistencia local y emulación de servicios.

```mermaid
flowchart TD
    Client[Cliente / SDK / aws-cli] -->|HTTP / HTTPS Puerto 4566| Gateway[Vert.x / Quarkus Gateway]
    Gateway -->|1. Parse X-Amz-Target o Ruta| Router{ServiceCatalog Router}
    Router -->|JSON 1.1 / CBOR| DynamoDB[DynamoDB Service]
    Router -->|Query / XML| SQS[SQS Service]
    Router -->|HTTP / Path-style| S3[S3 Service]
    Router -->|Docker Socket| LambdaContainer[Lambda / ECS Runner]
    
    DynamoDB -->|Cuenta / Región Context| SQLiteWal[(WAL Storage SQLite/File)]
    S3 -->|Bloques de Datos| LocalDisk[(Local Storage /tmp/floci)]
```

### 1. Enrutamiento y Despacho Multiprotocolo (Single-Port Gateway)
AWS utiliza nombres de host independientes para cada servicio (por ejemplo, `s3.amazonaws.com` o `sqs.us-east-1.amazonaws.com`). Para emular esto localmente bajo un único puerto (`4566`), Floci utiliza una arquitectura de pasarela centralizada:
*   **Filtros HTTP y Reescritura:** Utiliza filtros en Quarkus/Vert.x para analizar la petición entrante antes de que llegue a los controladores.
*   **Resolución por Target:** Muchos servicios AWS (como DynamoDB, KMS, Cognito) envían un encabezado `X-Amz-Target` (por ejemplo, `DynamoDB_20120810.ListTables`). El componente `ServiceCatalog` utiliza este prefijo para despachar la petición al controlador de Quarkus adecuado.
*   **Resolución por Host o Ruta (S3 / SQS):** Para servicios REST/XML como S3, inspecciona el Host (por ejemplo, `mi-bucket.s3.localhost.localstack.cloud`) o la estructura de la ruta `/mi-bucket/objeto` para deducir el servicio S3.
*   **Protocolos Soportados:** Implementa controladores específicos para:
    *   `AwsJson11Controller` (JSON 1.1)
    *   `AwsJsonCborController` (CBOR para Kinesis, etc.)
    *   `AwsQueryController` (XML/Query para SQS, SNS, IAM)

### 2. Multi-tenancy y Aislamiento de Contexto
Floci mantiene la separación lógica de recursos usando un `RequestContext`:
*   **Resolución de Región y Cuenta:** Extrae las credenciales del encabezado de firma `Authorization` (incluso si son credenciales ficticias de prueba). Resuelve el ID de cuenta de AWS (por defecto `000000000000`) y la región.
*   **Estructura del Almacenamiento:** Cada recurso guardado en la base de datos en memoria o persistente está indexado bajo la tupla `(AccountId, Region)`.

### 3. Persistencia Ligera y WAL (Write-Ahead Logging)
Para lograr un arranque de ~24 ms y un uso de memoria mínimo (~13 MiB), Floci descarta bases de datos pesadas en favor de:
*   **In-Memory Storage:** Todo el estado de los recursos emulados se mantiene inicialmente en estructuras Java concurrentes en memoria (`ConcurrentHashMap`).
*   **WAL (Write-Ahead Log):** Opcionalmente, cada llamada de escritura (ej. `CreateQueue`, `PutItem`) genera un registro atómico en un archivo de bitácora (WAL). Al reiniciarse, Floci lee la bitácora secuencialmente para reconstruir el estado en memoria exacto.

### 4. Orquestación y Aislamiento de Contenedores (Lambda/ECS)
*   **Conexión con Docker Socket:** Floci se conecta al socket de Docker local (`/var/run/docker.sock`).
*   **Ciclo de Vida de Lambda:** Cuando se crea una función Lambda, Floci no ejecuta el código dentro de su propio proceso; en su lugar, descarga la imagen base de Lambda, levanta un contenedor Docker en la misma red de red local y monta el código de la función. Utiliza un servidor de API de control interno para comunicarse con el contenedor de la Lambda mediante peticiones HTTP asíncronas de tipo "long poll".

---

## Parte 3: Evaluación de bgustflow con Axum e Inspiración en LangGraph

[bgustflow](file:///home/august/code/bgustforge/bgustflow) procesa flujos de trabajo basados en grafos usando `petgraph` y guarda puntos de control (checkpoints) en SurrealDB. Para actuar como el motor central de agentes del ecosistema, necesita una interfaz de comunicaciones robusta y asíncrona.

### 1. Comparativa: ¿Cómo gestiona LangGraph los flujos y APIs?
LangGraph basa su éxito en tres conceptos:
1.  **State (Estado Compilado):** Los grafos son orientados a estado. Los datos fluyen entre nodos como mutaciones controladas en un diccionario/objeto de estado.
2.  **Checkpointing y Persistencia:** Después de cada paso (nodo), se escribe el estado completo en un *Checkpointer* persistente (PostgreSQL o memoria). Esto habilita:
    *   **Human-in-the-loop:** Pausar la ejecución en nodos que requieren interacción humana y reanudar tras recibir una petición externa.
    *   **Time-Travel:** Depuración e historiales permitiendo re-ejecutar desde cualquier punto del pasado.
3.  **API Stateful Async:** LangGraph Server provee una API HTTP que abstrae ejecuciones en hilos (`threads`) y permite hacer streaming del estado intermedio paso a paso en formato SSE (Server-Sent Events).

### 2. Viabilidad y Arquitectura de Axum para `bgustflow`
Para implementar esta filosofía en `bgustflow`, **Axum** es la elección ideal por las siguientes razones:
*   **Arquitectura No Bloqueante:** Permite recibir peticiones HTTP de inicio de flujo y delegar la ejecución del grafo a tareas en segundo plano usando `tokio::spawn`.
*   **Integración con SurrealDB:** SurrealDB es asíncrona en Rust; Axum se monta directamente sobre Tokio, facilitando compartir la conexión de base de datos a través de `axum::Extension` o estados compartidos.
*   **Soporte SSE / WebSockets Nativo:** Axum tiene utilidades nativas para retornar streams (`axum::response::sse::Event`). Esto permitirá a la interfaz de usuario (`bgustui`) renderizar el grafo de ejecución en tiempo real y mostrar qué nodo está "Corriendo", "Completado" o "Pausado (Esperando confirmación)".

### Propuesta de Endpoints en Axum para `bgustflow`:
*   `POST /v1/flows`: Define/compila un flujo (YAML/JSON). Retorna un ID de flujo.
*   `POST /v1/threads`: Crea un hilo de conversación/ejecución vacío (con ID de sesión persistente en SurrealDB).
*   `POST /v1/threads/{thread_id}/runs`: Dispara la ejecución asíncrona de un flujo en un hilo específico.
*   `GET /v1/threads/{thread_id}/state`: Recupera el último checkpoint (contexto actual del flujo) de SurrealDB.
*   `POST /v1/threads/{thread_id}/resume`: Envía datos de aprobación o entradas del usuario para continuar un nodo pausado (Human-in-the-loop).
*   `GET /v1/threads/{thread_id}/runs/{run_id}/stream`: Stream SSE de eventos de la ejecución del grafo.

---

## Conclusiones para bgustforge
Al imitar la estrategia multiprotocolo y de enrutamiento limpio de **Floci**, junto con el control asíncrono y de persistencia de grafos de **LangGraph** implementado con **Axum** en Rust, `bgustforge` ganará la madurez de un ecosistema empresarial y moderno de IA local.

---
*Si apruebas este plan de acción y el análisis, por favor házmelo saber para proceder de inmediato con la limpieza de git, reestructuración e implementación.*
