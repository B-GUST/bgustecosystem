# Plan Estratégico de Orquestación con Woodpecker CI y Telemetría Offline del Ecosistema

**Estado**: PROPOSAL & ARCHITECTURAL BLUEPRINT (PENDING IMPLEMENTATION)  
**Fecha**: 2026-08-02  
**Autor**: Antigravity AI & B-GUST Engineering  
**Referencia GCC**: Decisión D013 / Commit C055  
**Proyectos**: `Woodpecker CI` (Woodpecker-CI/woodpecker) & OpenTelemetry Rust Ecosystem  

---

## 1. Visión General y Objetivos

Para llevar la madurez operacional de `bgustecosystem` a nivel enterprise sin perder la premisa **100% Local / Offline-First**:

1. **Orquestación de Pipelines con Woodpecker CI**: Integrar Woodpecker CI como el motor nativo de CI/CD e integración de pipelines de datos y entrenamiento (ETL, QLoRA, MoE benchmarks, lanzamientos binarios y regression tests).
2. **Telemetría Integrada del Ecosistema**: Implementar un sistema de observabilidad y telemetría unificada (Trazas OTel, Métricas Prometheus y Logs estructurados de Rust) con cero dependencia de servicios en la nube.

---

## 2. Orquestación de Pipelines con Woodpecker CI

### **¿Por qué Woodpecker CI?**
- **Basado en Contenedores & Declarativo**: Utiliza definiciones `.woodpecker.yml` en grafos dirigidos acíclicos (DAGs).
- **100% Autónomo & Desconectado**: Corre localmente sobre Docker/Podman sin requerir conexión a GitHub Actions ni credenciales externas.
- **Rendimiento Ultraligero**: Consumo mínimo de RAM (<50MB para el servidor), ideal para nuestro perfil de hardware (Ryzen 5 8645HS, RTX 4050, 14GB RAM).

```
┌────────────────────────────────────────────────────────────────────────┐
|                   Docker Compose Local (Port 8000)                      |
|                                                                        |
|  ┌───────────────────────────┐      ┌──────────────────────────────┐   |
|  │   woodpecker-server       │ ───► │      woodpecker-agent        │   |
|  │ (Web UI & Pipeline Engine)│      │  (Runner de Pasos Docker)    │   |
|  └─────────────▲─────────────┘      └──────────────┬───────────────┘   |
└────────────────┼───────────────────────────────────┼───────────────────┘
                 │ (Triggers REST/Webhook)           │ (Ejecuta pasos)
                 │                                   v
┌────────────────┴───────────────────────────────────────────────────────┐
|                       bgustecosystem Microservicios                    |
|                                                                        |
|  • Ingesta ETL (.woodpecker/ingest.yml)    -> bgustcrawler / scraper   |
|  • Entrenamiento (.woodpecker/train.yml)   -> bgusttrainer (QLoRA)     |
|  • MoE Streaming (.woodpecker/moe.yml)     -> bgustforge / algorithms  |
|  • Swarm Metacognitivo (.woodpecker/swarm.yml) -> bgustswarm           |
|  • Build & E2E Test (.woodpecker/e2e.yml)  -> bgustcli e2e             |
└────────────────────────────────────────────────────────────────────────┘
```

---

### **Diseño de Pipelines en Woodpecker CI (`.woodpecker/`)**

#### **Pipeline 1: Ingesta y Procesamiento ETL (`.woodpecker/ingest.yml`)**
```yaml
pipeline:
  crawl:
    image: bgustecosystem/bgustcrawler:latest
    commands:
      - bgustcrawler run --config ./config/legal_crawl.yaml
  parse_ocr:
    image: bgustecosystem/bgustreadimg:latest
    commands:
      - bgustreadimg batch --input /data/pdf_scans --output /data/markdown
```

#### **Pipeline 2: Entrenamiento QLoRA y Destilación (`.woodpecker/train.yml`)**
```yaml
pipeline:
  qlora_step:
    image: bgustecosystem/bgusttrainer:latest
    commands:
      - bgusttrainer qlora --rank 4 --alpha 16 --lr 0.001 --data /data/markdown
  save_adapter:
    image: alpine:latest
    commands:
      - cp /data/adapters/qlora_latest.safetensors ./models/adapters/
```

#### **Pipeline 3: Metacognitive Swarm & Regression (`.woodpecker/e2e.yml`)**
```yaml
pipeline:
  cargo_check:
    image: rust:1.80-slim
    commands:
      - cargo check --workspace
  workspace_tests:
    image: rust:1.80-slim
    commands:
      - cargo test --workspace
  e2e_flow:
    image: rust:1.80-slim
    commands:
      - cargo run -p bgustcli -- e2e
```

---

## 3. Estrategia de Telemetría Offline del Ecosistema

### **Arquitectura de Observabilidad (OpenTelemetry + Prometheus + Grafana)**

Para monitorear los 10 microservicios de Rust de forma centralizada sin enviar datos a plataformas SaaS tipo Datadog o NewRelic:

```
┌────────────────────────────────────────────────────────────────────────┐
|                      10 Microservicios en Rust                         |
|   (bgustalgorithms, bgustswarm, bgusttrainer, bgustserver, etc.)      |
|                                                                        |
|   `tracing` + `tracing-opentelemetry` + `opentelemetry-otlp`           |
└──────────────────┬─────────────────────────────────┬───────────────────┘
                   │ (Trazas OTLP gRPC 4317)         │ (Métricas /metrics 9090)
                   ▼                                 ▼
┌───────────────────────────────────┐     ┌──────────────────────────────┐
|    OpenTelemetry Collector Local  |     |      Prometheus Server       |
|      (Procesador de Trazas)       |     |     (Recolector Métricas)    |
└──────────────────┬────────────────┘     └──────────────┬───────────────┘
                   │                                     │
                   ▼                                     ▼
┌────────────────────────────────────────────────────────────────────────┐
|                       Grafana Dashboard Local                          |
|  • Métricas de CPU/GPU VRAM, Latencia HTTP, QLoRA Loss y MoE MB/s      |
|  • Grafo de Trazas OTel inter-microservicio (bgustcli -> flow -> swarm)|
└────────────────────────────────────────────────────────────────────────┘
```

---

### **Componentes Técnicos de Telemetría**

1. **Estandarización de `tracing` en Rust**:
   - Cada microservicio incorpora `tracing::info!`, `tracing::warn!`, `tracing::error!`, y anotaciones `#[tracing::instrument]`.
   - Exportador `opentelemetry-otlp` enviando spanes de trazas hacia el OTel Collector local.

2. **Endpoints de Métricas Prometheus (`/metrics`)**:
   - Axum expone `/metrics` en cada servicio utilizando la caja `metrics-exporter-prometheus`.
   - Métricas clave monitoreadas:
     - `bgust_http_requests_total{service="bgustswarm", status="200"}`
     - `bgust_qlora_loss{rank="4"}`
     - `bgust_moe_stream_bytes_per_sec{experts="8"}`
     - `bgust_ram_usage_bytes{service="bgusttrainer"}`

3. **Auditoría Criptográfica en SurrealDB**:
   - Además de Grafana, cada traza metacognitiva (evaluación de agentes en `bgustswarm` y fallas de *zero tolerance*) se registra de forma inmutable en SurrealDB para análisis de discrepancias.

---

## 4. Plan de Acción de Implementación Futura

- [ ] **Fase 1 (Infraestructura Docker)**: Añadir `woodpecker-server`, `woodpecker-agent`, `otel-collector`, `prometheus` y `grafana` al `docker-compose.yml`.
- [ ] **Fase 2 (Pipelines Declarativos)**: Crear la carpeta `.woodpecker/` con los archivos YAML de ingesta, entrenamiento QLoRA y test E2E.
- [ ] **Fase 3 (Telemetría en Rust)**: Integrar `metrics-exporter-prometheus` y `tracing-opentelemetry` en `bgust-common` para herencia automática en todos los microservicios.
- [ ] **Fase 4 (Dashboard Grafana B-GUST)**: Crear el panel de control unificado mostrando throughput de MoE streaming, consumo VRAM/RAM y estado del enjambre metacognitivo.
