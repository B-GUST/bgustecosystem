# `bgust-common` — Crate Compartido del Ecosistema B-GUST

**Part of the B-GUST Ecosystem — bgustops.com · services@bgustops.com**

---

## 1. 🎯 Propósito & Concepción
`bgust-common` se concibió como la librería central de cimientos en Rust compartida entre los 12 microservicios. Evita la duplicación de código de autenticación, configuración y registro.

---

## 2. ⚡ ¿Qué hace?
- **Autenticación Criptográfica JWT**: Emisión y validación segura de tokens con claims multi-tenant.
- **Registro Distribuido Local**: Gestión atómica del archivo de registro `~/.bgust/ecosystem.registry.enc`.
- **Configuración por Env**: Carga dinámica de variables de entorno con valores por defecto.
- **Esquemas OpenAPI**: Exportación de tipos `ToSchema` con `utoipa`.

---

## 3. 🛑 Alcance & Límites
- **Qué hace**: Proveer estructuras compartidas, utilidades criptográficas y cliente de registro.
- **Qué NO hace**: No levanta servidores HTTP ni ejecuta lógica de negocio.

---

## 4. 💡 Casos de Uso
- Importar `bgust_common::auth::validate_jwt` en cualquier microservicio.
- Usar `RegistryStore` para descubrir puertos de servicios vecinos en runtime.

---

## 5. 🛠️ Arquitectura & Dependencias
- **Rust Edition 2021**
- `jsonwebtoken`, `argon2`, `aes-gcm`, `serde`, `utoipa`.

---

## 6. 🔌 Referencia de API
- `bgust_common::auth::create_jwt(sub: &str) -> Result<String>`
- `bgust_common::auth::validate_jwt(token: &str) -> Result<Claims>`
- `bgust_common::registry::RegistryStore::default().list()`

---

## 7. 🏆 Estado & Diferenciación de Mercado
- **Estado**: Producción (v0.2.0) en uso por los 12 microservicios.
- **Diferenciación**: 100% nativo en Rust, zero-copy, sin dependencias externas pesadas.
