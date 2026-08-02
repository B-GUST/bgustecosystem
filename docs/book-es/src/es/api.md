# Referencia de API (transversal)

La superficie de API se genera desde código Rust mediante `utoipa`. Cada microservicio expone su
`/api/openapi.json` y sirve Swagger UI en `/docs`.

## Endpoints clave del ecosistema

| Método | Ruta | Servicio | Propósito |
|--------|------|----------|-----------|
| GET | `/api/v1/connectors` | bgustserver | Listar conectores del ecosistema |
| GET | `/api/v1/connectors/health` | bgustserver | Health-check de cada conector |
| POST | `/api/v1/connectors/{name}/invoke` | bgustserver | Proxy de payload JSON a un conector |
| POST | `/v1/forge/recipes/plan` | bgustforge | Validar y planificar receta de destilación |
| GET | `/v1/forge/adapters` | bgustforge | Catálogo de adapters |
| POST | `/v1/flows` | bgustflow | Registrar blueprint de flow (persistido en SurrealDB) |
| GET | `/v1/flows/{id}` | bgustflow | Recuperar blueprint de flow |
| GET | `/v1/flows/{id}/graph` | bgustflow | Grafo del flow + metadatos |
| POST | `/v1/threads` | bgustflow | Iniciar ejecución de thread |
| GET | `/v1/threads/{id}/state` | bgustflow | Último estado conocido de la ejecución |
| GET | `/v1/threads/{id}/nodes` | bgustflow | Línea de tiempo por nodo |

## Autenticación

- **JWT bearer** para inferencia y mutaciones de proyecto.
- **AES-256-GCM** envolviendo el payload JSON en `/api/v1/execute`.

## Rustdoc

Ejecuta `cargo doc --workspace --no-deps --open` desde la raíz del repositorio para generar
documentación HTML por crate localmente.
