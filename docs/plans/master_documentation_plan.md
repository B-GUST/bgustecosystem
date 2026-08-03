# Plan Maestro de Documentación Investor-Grade (bgustforge / B-GUST Ecosystem)

**Estado**: APROBADO (pendiente de ejecución — esperando finalización de features en curso)
**Fecha**: 2026-08-03
**Registro GCC**: D016 / C064
**Interacción previa**: Auditoría de arquitectura de bgustforge + evaluación de estrategia de documentación (solicitud del usuario de guardar plan e interacción en GCC)

---

## 1. Contexto y Objetivo

Documentación completa, verificada y consistente que permita a un inversor (ángel) evaluar el proyecto con evidencia real:

- Cada microservicio: **qué hace, por qué se concibió, para qué sirve, alcance, qué puedes hacer con él**.
- Puntos de calidad y **diferenciación de mercado**.
- Basada en **evidencia del código real** (grounded), sin alucinaciones — un inversor verifica en el due diligence.

**Naming comercial del producto: DIFERIDO.** La denominación (BaaS / AI PaaS / orquestador / plataforma) se decidirá DESPUÉS de la auditoría formal y de cerrar los gaps arquitectónicos. Este plan documenta hechos, no etiquetas comerciales.

## 2. Principios Rectores

1. **Evidencia sobre marketing**: toda afirmación verificada contra el código (`file:line`).
2. **B-GUST como marca paraguas**: `bgustecosystem` es la marca de todo lo que B-GUST / bgustdev desarrolle. Sello en docs: *"Part of the B-GUST Ecosystem — bgustops.com · services@bgustops.com"*.
3. **Bilingüe, inglés prioritario** para todo lo dirigido al inversionista.
4. **Generación grounded**: lectura directa del código real; no se usa el pipeline Repomix/Ollama como motor (evaluado y descartado por riesgo de alucinación).
5. **mdBook existente se potencia, NO se descarta**.
6. **Tooling de revisión**: llama.cpp (`llama-server`) + modelos locales (Qwen2.5-7B, Ministral-3-3B). Rol: solo revisión de borradores. 100% local/privado.
7. **Gaps arquitectónicos se documentan como roadmap, no se corrigen en esta fase** (sin cambios de código).

## 3. Taxonomía Oficial (base de toda la doc)

`bgustecosystem/` es SOLO directorio contenedor y marca paraguas. El producto es `bgustforge`.

| Capa | Directorios | Rol |
|---|---|---|
| Marca / contenedor | raíz del monorepo | Workspace + paraguas de marca B-GUST |
| **Producto (la Forja)** | `bgustforge/` | Gateway multi-tenant, orquestador Docker, planner de recetas, motor de inferencia (radix + paged KV) — **control plane candidato** |
| **Microservicios de la forja (12)** | `bgust-common`, `bgustserver`, `bgustalgorithms`, `bgustflow`, `bgustscraper`, `bgustcrawler`, `bgustdown`, `bgustreadimg`, `bgustengineer`, `bgusttrainer`, `bgustsimulator`, `bgustswarm` | Catálogo de servicios que la Forja administra |
| **Capa visual / ecosistema (FUERA de la forja)** | `bgustcli` (CLI), `bgustui` (TUI), frontend Dioxus (web), `bgustdown-landing`, `bgustreadimg-landing` | Interfaz de gestión y acompañantes |

## 4. Hallazgos de la Auditoría (evidencia)

### bgustforge (lo que es hoy)
- **Reverse proxy** (`src/gateway.rs:25-103`): enruta SOLO 2 de 12 servicios — `/v1/flows`+`/v1/threads` → bgustflow; `/v1/models`+`/v1/predict` → bgustserver. Resto → 404.
- **Orquestador Docker** (`src/gateway.rs:115-210`): crea/elimina contenedores en el daemon Docker local vía Bollard, con WAL a archivo local.
- **Multi-tenant** (`src/gateway.rs:240-258`): extrae tenant como string crudo tras "Bearer " — **sin verificar firma JWT**. Inyecta headers `X-Bgust-Tenant-ID`/`X-Bgust-User-ID`.
- **Planner de recetas** (`src/forge.rs`): validación/estimación en memoria, no ejecuta entrenamiento.
- **Motor de inferencia** (`src/radix_attention.rs`, `src/paged_kv_cache.rs`): estructuras standalone (árbol radix + allocador de bloques), **aún no conectadas** a un servidor de inferencia.

### bgustserver (el backend real)
- API cifrada `/api/v1/execute` (AES-256-GCM + JWT), `/api/v1/projects` CRUD, `/api/v1/simulate/montecarlo`, `/api/v1/dag/{definitions,nodes,edges,graph}`, `/api/v1/connectors` (+health/invoke) — rutas en `src/main.rs:110-122`.

### Registry e infra
- `~/.bgust/ecosystem.registry.enc`: archivo JSON local; hoy 6 servicios registrados (forge=8081, server=3001, flow=5005, algorithms=8088, simulator=8002, scraper=5002). El archivo se llama `.enc` pero es **texto plano** sin clave maestra.
- `docker-compose.yml`: redpanda, surrealdb, minio, mlflow, woodpecker, prometheus, grafana.
- Inconsistencias: typo `bgustrainer` en `bgusttrainer/Cargo.toml:2`; README de bgustforge cita bgustserver :8000 vs código :3000; 4 READMEs faltantes (`bgust-common`, `bgustcli` vacío, `bgustalgorithms`, `bgustswarm`); stubs muertos `docs/book-{es,en}/src/api.md`.

## 5. Evaluación de Denominaciones (sin fijar — para la auditoría formal)

| Denominación | ¿Es hoy? | Qué la bloquea |
|---|---|---|
| Orquestador | Parcial | Solo describe bgustforge, no el ecosistema |
| BaaS | No aún | Auth real (JWT verificado + API keys + provisioning), API de datos, funciones serverless, cuotas/billing, SDK |
| Pipeline | No | No es lineal |
| AI PaaS self-hosted | Aspiracional (lo más cercano) | Cobertura proxy 12/12, control-plane DB, escalado multinodo |

**Gaps a documentar en `docs/architecture_roadmap.md`**: auth JWT real en gateway · cobertura proxy 12/12 · registro distribuido · motor de inferencia conectado · control-plane DB (tenants/projects/keys/quotas) · single-node → cluster.

## 6. Tooling de Documentación

- **llama.cpp**: `llama-server` (API compatible OpenAI) en `/home/august/code/llama.cpp/build/bin/llama-server`.
- **Modelos locales**: `~/.local/share/llm-models/Qwen2.5-7B-Instruct-Q4_K_M.gguf` y `Ministral-3-3B-Instruct-2512-Q4_K_M.gguf`.
- Nota: puerto 8080 ocupado por otro servicio; verificar/levantar endpoint en Fase 0. Ollama NO está instalado.

## 7. Fases

### Fase 0 — Rebaseline post-implementación
- Verificar features finalizadas por el agente en curso; `cargo build --release` y `cargo test --workspace` limpios.
- Reconfirmar puertos/endpoints contra código final. Confirmar/levantar llama-server.

### Fase 1 — Auditoría oficial (fundamento de todo)
- **`docs/architecture_audit_bgustforge.md`**: qué hace cada componente hoy (evidencia `file:line`), evaluación BaaS vs PaaS vs orquestador vs plataforma, sin fijar nombre.
- **`docs/architecture_roadmap.md`**: gaps como hoja de ruta, sin cambios de código.

### Fase 2 — Documentación completa por microservicio (14 crates)
- README + capítulo mdBook con plantilla de 7 secciones: *por qué se concibió · qué hace · alcance (y qué NO hace) · qué puedes hacer con él · arquitectura/dependencias · API real · estado + diferenciación*. Factual.
- Crear READMEs faltantes: `bgust-common`, `bgustcli`, `bgustalgorithms`, `bgustswarm`. Actualizar los 10 restantes.

### Fase 3 — Potenciar el mdBook existente
- Reestructurar TOC por la taxonomía (contenido actual conservado).
- Capítulos nuevos: `inference_engine.md`, `bgustui_guide.md` (TUI+Dioxus+CLI), `bgustswarm.md`, `open_core_licensing.md`, `ci_telemetry.md` + los 2 de Fase 1.
- Eliminar stubs muertos, `mdbook build` limpio, paridad ES/EN.

### Fase 4 — Capa inversor (factual)
- Actualizar `market_comparison_report.md` (branding, modelos vigentes, bgustswarm).
- Nuevos: `market_sizing.md` (TAM/SAM/SOM con fuentes), `company_profile.md`, `compliance_roadmap.md`, `benchmarks.md` (números medidos). Traducir `reporte_ecosistema_bgust.md` a EN.
- Requiere datos del usuario: TAM, entidad legal, equipo, hitos.

### Fase 5 — Consistencia
- Typo `bgustrainer` (documentar), unificar puertos, `status_tracker.md` (GTM + decisiones GCC D0XX), `CHANGELOG.md`, política de mantenimiento en AGENTS.md.

### Fase 6 — Data room del inversionista
- Executive summary EN/ES, pitch de 1 página, exportable PDF.

## 8. Orden de Ejecución

`Fase 0 → Fase 1 (auditoría) → Fase 2 (microservicios) → Fase 3 (mdBook) → Fase 5 → Fase 4 → Fase 6`

## 9. Decisiones de la Interacción (registradas)

1. Alcance: **técnico + capa inversor**.
2. Idioma: **bilingüe, inglés prioritario**.
3. Método: **grounded** (no pipeline Repomix/Ollama como motor).
4. Inconsistencias técnicas: **corregir en documentación**; código solo con aprobación explícita.
5. Taxonomía: `bgustdown` y `bgustreadimg` SÍ son microservicios de la forja; la capa visual vive fuera de la forja.
6. Marca: `bgustecosystem` = paraguas de B-GUST/bgustdev.
7. Tooling: **llama.cpp** en lugar de Ollama.
8. mdBook existente: **potenciar, no descartar**.
9. Auditoría: guardar como documento oficial en `docs/`.
10. Gaps: **documentar como roadmap**, sin tocar código en esta fase.
11. Naming del producto: **diferido** hasta cerrar la auditoría formal.
