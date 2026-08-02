# Política Local-First

Aprobada en `D003` y reforzada en `D006`, el ecosistema se rige por cuatro premisas no negociables:

1. **Aislamiento físico de modelos.** Cada microservicio trae su propio directorio `models/`. No
   hay compartición de modelos entre servicios en tiempo de ejecución.
2. **Ejecución 100% local.** Sin llamadas a APIs de Hugging Face, sin inferencia remota.
   `bgustscraper`, `bgustengineer` y `bgustcrawler` están explícitamente bloqueados de realizar
   llamadas de modelo salientes.
3. **Rust-first.** El código nuevo es Rust. La consola de escritorio usa Dioxus 0.5.
4. **Disciplina de memoria.** Sin SDKs masivos (S3, PyTorch completo). Se prefieren equivalentes
   locales como `ort`, `candle` y `polars`.

## Verificaciones operativas

- El catálogo de conectores (`GET /api/v1/connectors`) anuncia `local_only: true` y
  `all_connections_localhost: true` para cada entrada.
- Las recetas Forge no se pueden planificar con `runtime_downloads: true` (el campo siempre es
  `false` en `list_recipes()`).
- Las consultas a SurrealDB operan sobre el esquema declarado por servicio (namespace de
  `bgust-common`) — no hay endpoint público compartido por defecto.

## Romper la política

Un cambio que viole cualquiera de las cuatro premisas requiere una nueva entrada de decisión en
`.GCC/index.yaml` con `status: APPROVED`. Hasta entonces, la política se mantiene.
