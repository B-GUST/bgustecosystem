# `bgustalgorithms` — Forja de Algoritmos Reutilizables

**Part of the B-GUST Ecosystem — bgustops.com · services@bgustops.com**

---

## 1. 🎯 Propósito & Concepción
`bgustalgorithms` aísla los algoritmos puros no-neuronales como piezas lego desacopladas para ser reutilizadas en N proyectos simultáneos.

---

## 2. ⚡ ¿Qué hace?
- **Catálogo de 12 Algoritmos**: BFS, DFS, Greedy, PriorityQueue, PageRank, HMM, LinearRegression, LogisticRegression, CosineSimilarity, SentimentLexicon, NashEquilibrium, MonteCarloRisk.
- **MoE Disk Streaming**: Transmisión mmap2 de expertos cuantizados a INT4.

---

## 3. 🛑 Alcance & Límites
- **Qué hace**: Invocación algorítmica pura con soporte multi-tenant.
- **Qué NO hace**: No contiene modelos neuronales pesados (aislados en `bgusttrainer`).

---

## 4. 💡 Casos de Uso
- Ejecución de PageRank para grafos de conocimiento.
- Simulación Monte Carlo de riesgos sin sobrecarga de ML.

---

## 5. 🛠️ Arquitectura & Dependencias
- **Rust Edition 2021**
- `axum`, `utoipa`, `memmap2`, `faer`, `nalgebra`.

---

## 6. 🔌 Referencia de API
- `GET /v1/algorithms`: Lista el catálogo con metadatos.
- `POST /v1/algorithms/{name}/run`: Ejecuta el algoritmo especificado.

---

## 7. 🏆 Estado & Diferenciación de Mercado
- **Estado**: Producción (v0.2.0) en puerto `8088`.
- **Diferenciación**: Ejecución ultra-rápida en CPU con SIMD AVX2.
