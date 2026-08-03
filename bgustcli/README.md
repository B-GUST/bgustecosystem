# `bgustcli` — Interfaz de Línea de Comandos de B-GUST Ecosystem

**Part of the B-GUST Ecosystem — bgustops.com · services@bgustops.com**

---

## 1. 🎯 Propósito & Concepción
`bgustcli` es la herramienta oficial de línea de comandos (CLI) para administrar, monitorear y desplegar localmente todos los servicios de `bgustecosystem`.

---

## 2. ⚡ ¿Qué hace?
- **Gestión de Demonios**: Comandos `up`, `status`, `stop` para controlar los 10 demonios.
- **Suite E2E**: Ejecución del test de regresión integral `bgustcli e2e`.
- **Subcomandos Especializados**: `swarm`, `algorithms`, `qlora`, `moe-stream`.

---

## 3. 🛑 Alcance & Límites
- **Qué hace**: Proveer UX en terminal para desarrolladores y operadores.
- **Qué NO hace**: Vive fuera de la forja; no ejecuta entrenamiento ni inferencia directamente.

---

## 4. 💡 Casos de Uso
- Despliegue interactivo en 1 línea: `bgustcli up --interactive`.
- Diagnóstico de salud del ecosistema: `bgustcli status`.

---

## 5. 🛠️ Arquitectura & Dependencias
- **Rust Edition 2021**
- `clap`, `tokio`, `reqwest`, `indicatif`.

---

## 6. 🔌 Referencia de API / CLI
- `bgustcli up`
- `bgustcli status`
- `bgustcli swarm`
- `bgustcli e2e`

---

## 7. 🏆 Estado & Diferenciación de Mercado
- **Estado**: Producción (v0.1.0).
- **Diferenciación**: Binario único sin runtime Node/Python, respuesta instantánea (<2ms).
