# Plan de Migración: `bgustui` de TUI Ratatui a Consola Web Fullstack Dioxus 0.7

Registro GCC: D019 / C066
Estado: APPROVED
Fecha: 2026-08-03

---

## 1. Objetivo

Convertir `bgustui` (hoy una TUI de terminal con Ratatui) en la **capa visual de bgustforge**: una consola web fullstack construida con **Dioxus 0.7** que sea amigable para usuarios no técnicos. Queda una división clara de producto:

- **`bgustcli`** → CLI operativo (automatización, scripts, CI).
- **`bgustui`** → frontal visual (dashboard web, monitoreo y playground).

Se elimina la redundancia actual (dos superficies de terminal), se depreca la TUI y se limpia la dependencia `dioxus 0.5` sin uso en `bgustserver`.

## 2. Estado actual (comparativa bgustui vs bgustcli)

| Aspecto | `bgustui` (TUI) | `bgustcli` (CLI) |
|---|---|---|
| Rol | Consola de terminal (ratatui 0.26.3 + crossterm 0.27.0) | Orquesta operativa: `up`, `status`, `simulate`, `flow`, `crawl`, `algorithms`, `qlora`, `moe_stream`, `swarm`, `stop`, `secrets`, `e2e` |
| Listado de servicios | Estático; se lee 1 vez al arrancar; título "10 total" hardcodeado (`bgustui/src/main.rs:74`) | `status` hace health checks reales UP/DOWN + latencia + fallback de servicios esperados (`bgustcli/src/api.rs:28-104`) |
| Veredicto | **Redundante con `bgustcli status`**; sin refresh en vivo ni health checks | Ya cubre toda la funcionalidad de la TUI; nada que migrar al CLI |

### Backend disponible para la UI (`bgustserver` — API Gateway)

- `GET /api/v1/connectors` — catálogo de microservicios (`connectors.rs:142`).
- `GET /api/v1/connectors/health` — health checks de todos (`connectors.rs:164`).
- `POST /api/v1/connectors/{name}/invoke` — proxy de invocación (`connectors.rs:221`).
- `POST /api/v1/simulate/montecarlo`, `GET/POST /api/v1/projects`, `POST /api/v1/dag/*`, `POST /crawl`, `POST /api/v1/execute` (inferencia cifrada AES-256-GCM + JWT).
- `connectors.rs:92` ya registra a bgustui como "Console UI (Dioxus/WebView)" en `http://127.0.0.1:5173`.

### Cambios de ecosistema relevantes (ago 2026)

| Dep | Versión actual | Última estable | Impacto |
|---|---|---|---|
| dioxus | 0.5.6 (en bgustserver, sin uso) | **0.7.9** (0.8-alpha existe) | Breaking: API de signals, router, fullstack (server functions, `LaunchBuilder`, axum 0.8) |
| ratatui | 0.26.3 | 0.30.2 | Ya no necesario si se depreca la TUI |
| crossterm | 0.27.0 | 0.29.0 | Ídem |

## 3. Fases

### Fase 1 — Reescribir `bgustui` como consola web fullstack (Dioxus 0.7)

1. **`bgustui/Cargo.toml`**: quitar `ratatui` y `crossterm`; añadir:
   - `dioxus = { version = "0.7", features = ["fullstack"] }`
   - `dioxus-logger`, `serde`, `serde_json`, `reqwest` (para server functions)
   - mantener `bgust-common` y tokio. Seguir como miembro del workspace raíz.
2. **Estructura**:
   - `dioxus.toml` (config de build web).
   - `src/main.rs` — servidor fullstack (axum) que sirve el bundle wasm + API.
   - `src/web.rs` — entrypoint cliente `#[cfg(target_arch = "wasm32")]`.
   - `src/app.rs` — componente raíz + router.
   - `src/components/` — `dashboard.rs`, `services.rs`, `simulator.rs`, `flows.rs`, `crawler.rs`, `algorithms.rs`, `forge.rs`, `playground.rs`, `swarm.rs`.
   - `src/api.rs` — **server functions** de Dioxus que hacen proxy al gateway. El navegador solo habla con el puerto de bgustui (evita CORS y centraliza puertos).
3. **Paneles ("capa visual de bgustforge")**:
   - Dashboard: health en vivo de los microservicios (polling a `/api/v1/connectors/health`), badges UP/DOWN, latencia, URL, estado del registry (encrypted, updated_at).
   - Simulador Monte Carlo (form → bgustsimulator).
   - Flows (run `legal_processing_pipeline` + poll de estado → bgustflow).
   - Crawler (queue URL → bgustserver `/crawl`).
   - Algorithms (listar/ejecutar → bgustalgorithms).
   - Forge Playground: chat contra `/v1/inference/chat` (bgustforge) + playground JWT/AES-256-GCM.
   - Quick actions: swarm, qlora, moe_stream.

### Fase 2 — Consolidar en un solo CLI

- No hay que mover nada de la TUI al CLI (`status` ya la cubre).
- Cablear `forge_inference` (hoy dead code, `bgustcli/src/api.rs:344`, ausente del enum de `main.rs`) como subcomando `bgustcli forge-inference` para paridad CLI/UI.
- Actualizar la descripción del crate: "one CLI + one visual frontend".

### Fase 3 — Limpiar `bgustserver`

- Eliminar `dioxus = { version = "0.5", features = ["fullstack"] }` (`bgustserver/Cargo.toml:16`) — dependencia muerta (0 referencias en src).
- Actualizar la entrada de bgustui en `connectors.rs` (descripción y puerto 5173 ya coinciden).
- Regenerar `Cargo.lock`.

### Fase 4 — Docs y verificación

- Actualizar `docs/book-en/src/en/bgustui_guide.md` (de TUI a consola web), `docs/plans/consolidated_roadmap.md` (Fase 5: Dioxus 0.7) y `README.md`.
- Requisitos de build web: CLI `dx` de Dioxus y target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`).
- Verificación:
  - `cargo build -p bgustui -p bgustcli -p bgustserver`
  - `cargo clippy`
  - `cargo test -p bgust-common`
  - E2E manual: `bgustcli up` → abrir la consola web → `bgustcli status` / `bgustcli e2e`.

## 4. Referencias

- `bgustui/src/main.rs` (TUI actual), `bgustui/Cargo.toml`.
- `bgustcli/src/api.rs`, `bgustcli/src/main.rs`.
- `bgustserver/src/connectors.rs`, `bgustserver/src/main.rs`, `bgustserver/Cargo.toml`.
- `docs/book-en/src/en/bgustui_guide.md`, `docs/plans/consolidated_roadmap.md`.
