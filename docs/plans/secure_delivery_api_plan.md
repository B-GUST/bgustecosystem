# Plan de Acción: API de Delivery Encriptado y Seguridad Multi-Tenant (Fase 4 - Extensión) 🛡️🔑

Este plan detalla el diseño y la implementación de la API de **"Embedding de Delivery"** en `bgustserver`, incorporando autenticación JWT y un protocolo de cifrado simétrico de payloads en tránsito (Request/Response) llave por llave desde SurrealDB.

---

## 🏛️ 1. Concepto y Arquitectura: End-to-End Encrypted Delivery

El objetivo es proteger la confidencialidad de los datos de entrada y salida de los modelos ML/DL, garantizando que el servidor procese la inferencia en memoria de forma ultra-rápida y que ningún nodo intermedio de red pueda interceptar la información.

```
 ┌──────────────┐                  HTTPS POST /execute                  ┌────────────────┐
 │              ├──────────────────────────────────────────────────────>│                │
 │  API Client  │  Payload: [JWT Token] + [Base64 Encrypted Payload]    │  bgustserver   │
 │              │                                                       │                │
 │  1. Encrypts │<──────────────────────────────────────────────────────┤  1. Valida JWT │
 │     Request  │         Response: [Base64 Encrypted Output]           │  2. Obtiene key│
 │  2. Decrypts │                                                       │     de Surreal │
 │     Response │                                                       │  3. Decrypts   │
 └──────────────┘                                                       │  4. Runs LEGO  │
                                                                        │  5. Encrypts   │
                                                                        └────────────────┘
```

---

## 🛠️ 2. Componentes de Seguridad y Mecánica

### A. Autenticación por JWT (Axum Middleware)
*   **Mecánica:** Un middleware extractor en Axum validará las peticiones dirigidas al endpoint `/execute` mediante firma criptográfica HMAC-SHA256.
*   **Claims del JWT:** El token contendrá claims estructurados:
    ```json
    {
      "sub": "user_id",
      "client_id": "bugust",
      "project_id": "bertlegal",
      "exp": 1785890000
    }
    ```

### B. Diccionario de Llaves de Encriptación en SurrealDB
Cada inquilino/proyecto tendrá una clave simétrica de 256 bits generada de forma única y almacenada de forma segura:
```surrealql
CREATE client_keys:bugust CONTENT {
    client_id: "bugust",
    project_id: "bertlegal",
    encryption_key: "clave_secreta_de_32_bytes_en_hexadecimal",
    algorithm: "AES-256-GCM"
};
```

### C. Protocolo de Cifrado Simétrico: AES-256-GCM
*   **¿Por qué AES-GCM?:** Es un cifrado AEAD (Authenticated Encryption with Associated Data). Proporciona confidencialidad y autenticidad (previene que el payload sea manipulado). Utiliza instrucciones AES-NI a nivel de CPU para una ejecución en microsegundos.
*   **Request Cifrada:** El cliente enviará un JSON estructurado:
    ```json
    {
      "nonce": "12_bytes_de_vector_de_inicializacion_hex",
      "ciphertext": "datos_de_configuracion_y_tokens_encriptados_base64"
    }
    ```
*   **Desencriptación e Inferencia:**
    1.  `bgustserver` extrae el `client_id` del JWT.
    2.  Lee la llave criptográfica de SurrealDB.
    3.  Desencripta `ciphertext` usando el `nonce` y la llave simétrica en memoria.
    4.  Deserializa los parámetros a la estructura de entrada LEGO.
    5.  Ejecuta el bloque LEGO asignado al proyecto de forma local.
*   **Response Cifrada:** El servidor genera un nuevo `nonce`, cifra la respuesta serializada y la envía en el cuerpo del response HTTP de igual manera.

---

## 📅 3. Roadmap de Implementación

### Paso 1: Manifiesto de Dependencias (`bgustserver/Cargo.toml`)
Añadir soporte para criptografía y tokens JWT:
*   `jsonwebtoken = "9.3.0"`
*   `aes-gcm = "0.10.3"`
*   `base64 = "0.22.0"`

### Paso 2: Middleware Extractor JWT y Cripto en `bgustserver`
*   Implementar extractor Axum `JwtClaims`.
*   Desarrollar funciones auxiliares `decrypt_payload` y `encrypt_payload` usando AES-256-GCM.

### Paso 3: Integración de Inferencia LEGO Segura
*   Exponer ruta `POST /api/v1/execute` en `bgustserver` que orqueste la desencriptación, llame al bloque dinámico correspondiente (por ejemplo enrutando hacia `bgusttrainer` o ejecutándolo directo en local), y devuelva la respuesta encriptada.
