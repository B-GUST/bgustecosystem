# 🖥️ Consola de Administración Visual (`bgustui`)

`bgustui` es la consola interactiva en terminal (TUI) desarrollada en Rust con Ratatui para la gestión y monitoreo en vivo de los 10 microservicios de `bgustecosystem`.

---

## 1. 🚀 Ejecución

```bash
cargo run -p bgustui
```

---

## 2. 📊 Capacidades Monitoreadas

- **Estado de Microservicios**: Inspección en vivo del registro de microservicios (`bgustalgorithms`, `bgustswarm`, `bgustserver`, `bgustflow`, `bgustforge`, `bgustscraper`, etc.).
- **Sesiones MCP**: Monitoreo de herramientas activas del Model Context Protocol.
- **Seguridad**: Validación de llaves maestras de sesión AES-256-GCM.
