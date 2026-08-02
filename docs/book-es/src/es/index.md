# bgustecosystem — Introducción

Bienvenido a la documentación del **bgustecosystem**. Este libro es la referencia canónica para la
arquitectura, los microservicios y el lenguaje de recetas Forge que impulsan el pipeline ML/DL
local-first de la organización B-GUST.

## ¿Qué es bgustecosystem?

Un conjunto de microservicios independientes en Rust que juntos forman una pila completa de
ingesta → ETL → entrenamiento → serving, gobernada por una política estricta de
**local-only / offline-first / Rust-first**.

| Capa | Microservicio | Propósito |
|------|---------------|-----------|
| Gateway | `bgustforge` | API gateway, jobs Docker, planificador de recetas Forge |
| Inferencia | `bgustserver` | Entrega segura de inferencia con JWT + AES-256-GCM |
| Workflow | `bgustflow` | Orquestador DAG con línea de tiempo persistida por nodo |
| Simulación | `bgustsimulator` | Monte Carlo, equilibrio de Nash, predicción de binarización |
| ETL | `bgustengineer` | ETL multi-inquilino, tokenización dinámica, exportación Parquet |
| Entrenamiento | `bgusttrainer` | BERT multi-tarea (MLM, NER, clasificación) |
| Scraping | `bgustscraper` / `bgustcrawler` | Scraper triple-motor + orquestador distribuido |

## Por dónde empezar

- Lee [Arquitectura](architecture.md) para la vista por capas.
- Recorre [Microservicios](microservices.md) para encontrar el que necesitas.
- Para diseño de entrenamiento/inferencia, consulta [Recetas Forge](forge.md).
- Para restricciones de despliegue, consulta [Política Local-First](local-first.md).
