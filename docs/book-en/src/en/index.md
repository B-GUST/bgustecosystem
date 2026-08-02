# bgustecosystem — Introduction

Welcome to the **bgustecosystem** documentation. This book is the canonical reference for the
architecture, microservices, and Forge recipe language that powers the local-first ML/DL pipeline
of the B-GUST organization.

## What is bgustecosystem?

A set of independent Rust microservices that together form a complete ingestion → ETL → training →
serving stack, governed by a strict **local-only / offline-first / Rust-first** policy.

| Layer | Microservice | Purpose |
|-------|--------------|---------|
| Gateway | `bgustforge` | API gateway, Docker jobs, Forge recipe planner |
| Inference | `bgustserver` | JWT + AES-256-GCM secure inference delivery |
| Workflow | `bgustflow` | DAG orchestrator with persisted node-status timeline |
| Simulation | `bgustsimulator` | Monte Carlo, Nash equilibrium, binarization prediction |
| ETL | `bgustengineer` | Multi-tenant ETL, dynamic tokenization, Parquet export |
| Training | `bgusttrainer` | Multi-task BERT (MLM, NER, classification) |
| Scraping | `bgustscraper` / `bgustcrawler` | Triple-engine scraper + distributed orchestrator |

## Where to start

- Read [Architecture](architecture.md) for the layered view.
- Browse [Microservices](microservices.md) to find the one you need.
- For training/inference design, see [Forge Recipes](forge.md).
- For deployment constraints, see [Local-First Policy](local-first.md).
