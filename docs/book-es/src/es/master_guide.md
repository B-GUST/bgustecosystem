# Guía Maestra del Ecosistema B-GUST (Documentación Ejecutiva y Auditoría)

Para consultar la documentación completa de auditoría e inversión, puedes revisar el documento oficial en [`docs/master_ecosystem_guide_and_architecture.md`](file:///home/august/code/bgustecosystem/docs/master_ecosystem_guide_and_architecture.md).

---

## Resumen Ejecutivo

**`bgustecosystem`** es un ecosistema modular de Inteligencia Artificial y MLOps 100% **Offline-First / Local-First** escrito en **Rust nativo**.

### Puntos Destacados para Inversores y Auditores:
1. **Gobernanza Cero-APIs**: Privacidad absoluta de datos, cumplimiento de RGPD y eliminación completa de costos recurrentes de APIs de terceros (OpenAI, Anthropic).
2. **Optimización Extrema de Recursos**:
   - Entrenamiento local de adaptadores de modelos mediante derivación analítica manual de gradientes QLoRA (**menos de 100MB de overhead de VRAM**).
   - Inferencia de modelos Mixture-of-Experts (MoE) gigantes de más de 30B+ parámetros en tarjetas gráficas de gama de entrada (6GB VRAM) mediante streaming dinámico desde discos NVMe SSD.
3. **Arquitectura Hexagonal Desacoplada**:
   - 9 microservicios autónomos que pueden operar individualmente o coordinados en enjambre.

---

## Catálogo de Microservicios y Endpoints

| Microservicio | Puerto por Defecto | Propósito Principal | Endpoints Principales |
| :--- | :--- | :--- | :--- |
| **`bgustserver`** | `3000` | Gateway API y Bus Redpanda / Kafka | `POST /crawl`, `POST /simulate`, `GET /health` |
| **`bgustalgorithms`** | `8088` | 13 Algoritmos Puros Analíticos | `GET /algorithms`, `POST /algorithms/{name}/run` |
| **`bgusttrainer`** | `5001` | Entrenamiento Deep Learning (BERT/Mamba/ISA) | Model Checkpoints, QLoRA Autograd Manual |
| **`bgustforge`** | `5002` | Forja de Modelos y Traductores Isomórficos | `GET /recipes`, `POST /plan` |
| **`bgustflow`** | `5005` | Motor de Orquestación DAG | `POST /v1/threads`, `GET /v1/threads/{id}/state` |
| **`bgustsimulator`** | `8085` | Diagnóstico Preventivo Monte Carlo / Nash | `POST /simulate` |
| **`bgustcrawler`** | Demon | Ingesta Distribuida y Scraping Stealth | Redpanda Topic Consumer |
| **`bgustreadimg`** | Interfaz | Motor OCR Multimodal para Documentos | Extraction Pipelines |
| **`bgustcli`** | Binary | Orquestación CLI Interactivas | `bgustcli up --interactive`, `bgustcli status` |

---

## Modos de Instalación y Despliegue

```bash
# Compilar todo el workspace
cargo build --release

# Despliegue interactivo (seleccionar microservicios)
./target/release/bgustcli up --interactive

# Ejecutar un microservicio individual en modo aislado
./target/release/bgustalgorithms
```
