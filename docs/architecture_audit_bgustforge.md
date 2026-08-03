# 🔍 Auditoría de Arquitectura de `bgustforge` (AI PaaS Control Plane)

**Estado**: OFICIAL & COMPLETO  
**Fecha**: 2026-08-03  
**Producto**: `bgustforge` (AI PaaS Control Plane de B-GUST Ecosystem)  
**Referencia GCC**: Decisión D016 / Commit C064  

---

## 1. Visión General de la Arquitectura

`bgustforge` es el **Plano de Control (Control Plane) y API Gateway Central** de `bgustecosystem`. Su función es orquestar y proporcionar un punto de entrada unificado para los **12 microservicios autónomos en Rust** que componen el ecosistema B-GUST.

```
                  ┌──────────────────────────────────────────────────┐
                  │   bgustforge (AI PaaS Control Plane :8081)       │
                  │   • Reverse Proxy Unificado (12/12 Services)     │
                  │   • Autenticación Criptográfica JWT (AES-256)    │
                  │   • Orquestador de Contenedores Docker (WAL)     │
                  │   • Motor de Inferencia (Paged + Radix Tree)     │
                  └─────────────────────────┬────────────────────────┘
                                            │
   ┌──────────────────┬─────────────────────┼─────────────────────┬──────────────────┐
   ▼                  ▼                     ▼                     ▼                  ▼
bgustswarm        bgustserver          bgustalgorithms        bgustflow          bgusttrainer
(Metacognición)   (Data & DAG)         (Piezas Lego)          (Scheduler)        (QLoRA/Mamba)
```

---

## 2. Hallazgos Auditados (Evidencia `file:line`)

### A. Reverse Proxy Unificado (12/12 Microservicios)
* **Ubicación**: [`bgustforge/src/gateway.rs:25-80`](file:///home/august/code/bgustecosystem/bgustforge/src/gateway.rs#L25-L80)
* **Evidencia**: El manejador `proxy_handler` resuelve dinámicamente el puerto objetivo desde el registro `RegistryStore` para los 12 microservicios (`bgustflow`, `bgustserver`, `bgustswarm`, `bgustalgorithms`, `bgustscraper`, `bgustcrawler`, `bgustengineer`, `bgusttrainer`, `bgustsimulator`, `bgustreadimg`, `bgustdown`).

### B. Autenticación Criptográfica JWT Real
* **Ubicación**: [`bgustforge/src/gateway.rs:130-145`](file:///home/august/code/bgustecosystem/bgustforge/src/gateway.rs#L130-L145)
* **Evidencia**: La función `extract_auth_context` valida criptográficamente la firma del Bearer token usando `bgust_common::auth::verify_jwt` y la clave secreta maestra. Retorna `401 Unauthorized` si el token es inválido.

### C. Orquestación de Contenedores y WAL Log
* **Ubicación**: [`bgustforge/src/gateway.rs:147-210`](file:///home/august/code/bgustecosystem/bgustforge/src/gateway.rs#L147-L210)
* **Evidencia**: Endpoints OpenAPI `POST /v1/containers/jobs` y `DELETE /v1/containers/jobs/{id}` interactúan dinámicamente con Docker mediante `bollard` y registran cada transacción en `ecosystem_wal.log`.
