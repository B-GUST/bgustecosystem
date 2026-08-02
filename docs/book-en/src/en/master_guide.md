# B-GUST Ecosystem Master Guide (Executive & Audit Documentation)

For full audit and investor documentation, consult the official document at [`docs/master_ecosystem_guide_and_architecture.md`](file:///home/august/code/bgustecosystem/docs/master_ecosystem_guide_and_architecture.md).

---

## Executive Summary

**`bgustecosystem`** is a 100% **Offline-First / Local-First** AI and MLOps modular ecosystem written in **pure native Rust**.

### Highlights for Investors and Auditors:
1. **Zero-API Governance**: Absolute data privacy, GDPR compliance, and total elimination of recurring third-party API costs (OpenAI, Anthropic).
2. **Extreme Resource Efficiency**:
   - Local adapter training via manual analytical gradient derivation (**under 100MB VRAM overhead**).
   - Massive Mixture-of-Experts (MoE) 30B+ inference on entry-level GPUs (6GB VRAM) via NVMe SSD disk streaming.
3. **Decoupled Hexagonal Architecture**:
   - 9 autonomous microservices operating independently or orchestrated in a swarm.

---

## Microservices & Endpoints Overview

| Microservice | Default Port | Primary Purpose | Key Endpoints |
| :--- | :--- | :--- | :--- |
| **`bgustserver`** | `3000` | Gateway API & Redpanda/Kafka Bus | `POST /crawl`, `POST /simulate`, `GET /health` |
| **`bgustalgorithms`** | `8088` | 13 Pure Analytical Algorithms | `GET /algorithms`, `POST /algorithms/{name}/run` |
| **`bgusttrainer`** | `5001` | Deep Learning Training (BERT/Mamba/ISA) | Model Checkpoints, QLoRA Manual Autograd |
| **`bgustforge`** | `5002` | Model Forge & Isomorphic Translators | `GET /recipes`, `POST /plan` |
| **`bgustflow`** | `5005` | DAG Execution Engine | `POST /v1/threads`, `GET /v1/threads/{id}/state` |
| **`bgustsimulator`** | `8085` | Preventive Diagnostics (Monte Carlo/Nash) | `POST /simulate` |
| **`bgustcrawler`** | Daemon | Distributed Ingestion & Stealth Scraping | Redpanda Topic Consumer |
| **`bgustreadimg`** | Interface | Multimodal OCR Engine for Documents | Extraction Pipelines |
| **`bgustcli`** | Binary | Interactive CLI Orchestrator | `bgustcli up --interactive`, `bgustcli status` |

---

## Installation & Deployment

```bash
# Build full workspace
cargo build --release

# Interactive deployment (select microservices)
./target/release/bgustcli up --interactive

# Run an individual microservice in isolated mode
./target/release/bgustalgorithms
```
