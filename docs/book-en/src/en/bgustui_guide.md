# 🖥️ Visual Administration Console (`bgustui`)

`bgustui` is the web fullstack console built in Rust using **Dioxus 0.7** for live monitoring, interactive inference, and administration of the `bgustforge` visual layer and all `bgustecosystem` microservices.

---

## 1. 🚀 Launch

```bash
# Development server with Dioxus CLI
dx serve --package bgustui

# Or launch via bgustcli daemons
bgustcli up
```

Once running, navigate to `http://127.0.0.1:5173` (or the configured Dioxus fullstack port).

---

## 2. 📊 Monitored Capabilities & Panels

- **Dashboard & Health**: Real-time health checks, latency, and status badges for all ecosystem microservices via `bgustserver`.
- **Forge Playground**: Interactive prompt interface talking directly to the `bgustforge` ultralight inference engine (Paged/Radix Attention).
- **Monte Carlo Simulator**: Stochastic parameter form to run simulations on `bgustsimulator`.
- **DAG Flows**: Execute and poll declarative workflow pipelines on `bgustflow`.
- **Web Crawler**: Submit seed URLs to `bgustserver` / Redpanda crawl queue.
- **Algorithms**: Pure-Rust graph and game theory algorithm runner (`bgustalgorithms`).
