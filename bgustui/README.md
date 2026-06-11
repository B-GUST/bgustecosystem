# bgustui 💻

**El Panel de Administración y Consola de Pruebas Reactiva en Rust para el Ecosistema BGUST.**

`bgustui` es una aplicación de interfaz de usuario de escritorio y web moderna construida de forma nativa en Rust con **Dioxus v0.5**. Sirve como la consola de administración y el "Playground" interactivo del ecosistema, permitiendo a los desarrolladores y operadores configurar bloques del modelo, gestionar llaves criptográficas y validar la entrega segura de inferencias cifradas del lado del cliente.

---

## 🌟 Características Clave

*   **Playground de Entrega Segura (Client-Side Encryption):**
    *   Simula la solicitud y recepción de inferencias de modelos de forma ultra segura.
    *   Implementa cifrado y descifrado de cargas útiles en caliente usando **AES-256-GCM** del lado del cliente.
    *   Muestra de forma visual las cargas en crudo enviadas, las cargas cifradas en tránsito y el resultado descifrado final.
*   **Generador y Firmador de Tokens JWT:**
    *   Genera tokens de autorización con firmas criptográficas válidas en Rust usando `jsonwebtoken` para interactuar con APIs seguras.
*   **Panel de Configuración de Modelos (Lego Blocks):**
    *   Administra visualmente las reglas y los bloques activos de cada microservicio en `SurrealDB`.
*   **Interfaz de Usuario Premium y Reactiva:**
    *   Estilo moderno y profesional diseñado para optimizar flujos de trabajo de ingeniería de datos y ML.

---

## 🏗️ Flujo de Criptografía Segura (Playground)

```
 [ Cliente bgustui ]                                [ Servidor bgustserver ]
          │                                                    │
          │ ─── 1. Solicita Inferencia (Firma JWT) ──────────> │
          │                                                    │ (Valida JWT y
          │                                                    │  extrae clave)
          │                                                    │
          │ <── 2. Retorna Payload Cifrado (AES-GCM + Nonce) ─ │
          │
  (Descifra usando
   clave simétrica)
          │
          ▼
   [ Data Visible ]
```

---

## 🚀 Requisitos e Instalación

### Requisitos Previos

*   [Rust](https://rustup.rs/) (Edición 2021)
*   [Dioxus CLI](https://dioxuslabs.com/) para ejecutar el servidor web de desarrollo.
    ```bash
    cargo install dioxus-cli
    ```

### Pasos de Instalación y Ejecución

1.  **Clonar el repositorio:**
    ```bash
    git clone https://github.com/B-GUST/bgustui.git
    cd bgustui
    ```

2.  **Iniciar en modo desarrollo (Web):**
    ```bash
    dx serve
    ```
    O compilar y correr de forma nativa nativo como aplicación de escritorio:
    ```bash
    cargo run --features desktop
    ```

---

## 📜 Licencia

Este proyecto está bajo la licencia MIT.
