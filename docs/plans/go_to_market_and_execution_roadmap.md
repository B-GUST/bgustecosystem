# Plan Maestro de Fases de Ejecución y Salida al Mercado: `bgustecosystem`

**Estado**: MASTER GO-TO-MARKET ROADMAP & EXECUTION PLAN  
**Fecha**: 2026-08-02  
**Autor**: Antigravity AI & B-GUST Engineering  
**Referencia GCC**: Decisión D015 / Commit C057  

---

## 1. Visión General de la Salida al Mercado

Este plan maestro consolida **todos los elementos pendientes** del ecosistema `bgustecosystem` (motores de inferencia, orquestación CI/CD, telemetría, consola de administración, empaquetado dual de licencias y vitrina web) bajo un principio irrenunciable: **Documentación Impecable de Nivel Auditoría e Inversionista**.

```
 ┌────────────────────────────────────────────────────────────────────────┐
 │                    MASTER GO-TO-MARKET ROADMAP                         │
 ├────────────────────────────────────────────────────────────────────────┤
 │ FASE 1: Motor de Inferencia Avanzado (vLLM Paged + SGLang Radix)       │
 │ FASE 2: Orquestación de CI/CD (Woodpecker) & Telemetría (OTel/Prom)   │
 │ FASE 3: Consola de Administración Visual / TUI (`bgustui`)             │
 │ FASE 4: Empaquetado Open Core (Crates.io MIT + Script `install.sh` BSL)│
 │ FASE 5: Vitrina Web & Playground Interactivo (`B-GUST Studio`)         │
 │ FASE 6: Suite de Documentación Maestra (Libros mdBook & Rustdoc)       │
 └────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Desglose Fase por Fase

### **FASE 1: Motor de Inferencia Avanzado (`bgustforge` / `bgustinference`)**
* **Objetivo**: Incorporar la ingeniería inversa de vLLM y SGLang en Rust (Decisión D014).
* **Entregables**:
  - `PagedKvCache` y `BlockAllocator` (gestión de VRAM en páginas de 16 tokens sin fragmentación).
  - `RadixAttentionTree` (caché de prefijos de System Prompts compartida entre agentes de `bgustswarm`).
  - Pruebas de integración de inferencia con latencia pre-fill **0 ms**.
* **Documentación**: Capítulo `docs/book-es/src/es/inference_engine.md` detallando la matemática de PagedAttention y RadixAttention.

---

### **FASE 2: Orquestación de CI/CD con Woodpecker CI y Telemetría Offline**
* **Objetivo**: Implementar la infraestructura de automatización y observabilidad local (Decisión D013).
* **Entregables**:
  - `docker-compose.yml` actualizado con `woodpecker-server` (puerto `8000`), `otel-collector`, `prometheus` y `grafana`.
  - Definición de pipelines en `.woodpecker/` (`ingest.yml`, `train.yml`, `moe.yml`, `swarm.yml`, `e2e.yml`).
  - Exportadores `/metrics` Prometheus y trazado OTLP en `bgust-common`.
* **Documentación**: Guía de despliegue de observabilidad y CI/CD en `docs/plans/woodpecker_pipeline_orchestration_and_telemetry_plan.md`.

---

### **FASE 3: Consola de Administración Visual / TUI (`bgustui`)**
* **Objetivo**: Resolver la brecha diferida D007 empaquetando una interfaz de consola interactiva en Rust (Dioxus / Ratatui) para monitorear el ecosistema.
* **Entregables**:
  - Crate binario `bgustui` para visualización en terminal de los 10 microservicios en vivo.
  - Panel criptográfico de llaves AES-256-GCM y sesiones MCP activas.
* **Documentación**: Manual de usuario de la consola en `docs/book-es/src/es/bgustui_guide.md`.

---

### **FASE 4: Empaquetado Open Core (Crates.io MIT + Script `install.sh` BSL)**
* **Objetivo**: Preparar el sistema de distribución dual para desarrolladores y empresas (Decisión D012).
* **Entregables**:
  - Publicación/Preparación de crates MIT en `crates.io` (`bgustcli`, `bgustalgorithms`, `bgust-common`, `bgustdown`, `bgustreadimg`).
  - Script universal `scripts/install.sh` que autodetecta OS (Linux/macOS/Windows) y descarga los binarios release del stack BSL 1.1.
  - Headers de licencias explícitas (MIT vs BSL 1.1) en todos los crates.
* **Documentación**: Matriz legal de licencias y manual de instalación en `docs/plans/business_model_and_monetization_blueprint.md`.

---

### **FASE 5: Vitrina Web & Playground Interactivo (`B-GUST Studio`)**
* **Objetivo**: Construir el portal web de impacto para captación de clientes B2B e inversionistas.
* **Entregables**:
  - Landing page estática/dinámica ultra moderna con diseño premium.
  - Simulador de Autopsia Cognitiva de 5 dimensiones.
  - Calculadora interactiva de Ahorro de Costos de API ($ vs OpenAI Cloud).
  - Terminal interactiva embebida (*asciinema*) mostrando la suite E2E.
* **Documentación**: Guía de marca, arquitectura de la vitrina y pitch deck de inversión.

---

### **FASE 6: Suite de Documentación Maestra (Libros mdBook & Rustdoc)**
* **Objetivo**: Garantizar que la documentación sea el pilar más sólido de todo el proyecto, comprensible para auditores, inversionistas y desarrolladores.
* **Entregables**:
  - Libro de arquitectura en español (`docs/book-es`) y en inglés (`docs/book-en`) 100% actualizados y compilados.
  - Generación de documentación interna Rustdoc (`cargo doc --workspace --no-deps`).
  - Guía ejecutiva descargable en PDF/Markdown para auditores e inversionistas.

---

## 3. Protocolo de Garantía de Calidad por Fase

Cada una de las 6 fases se ejecutará bajo el siguiente protocolo rígido:
1. `cargo check --workspace` sin errores de compilación.
2. `cargo test --workspace` con 100% de aserciones aprobadas.
3. Actualización de la memoria en **GCC** (`.GCC/index.yaml`) con el timeline del commit.
4. Git commit + Push a los repositorios remotos.
5. Documentación exhaustiva en Markdown y compilación de los libros mdBook.
