# BGUST-NLP Ecosystem AI Skill ⚙️

Este archivo contiene las directrices maestras de comportamiento, seguridad y optimización de contexto para los agentes de IA (incluyendo Antigravity) que operan en este ecosistema.

> [!IMPORTANT]
> Lee y alinea tu comportamiento con este documento al inicio de cada sesión para evitar el desperdicio de tokens y asegurar consistencia.

---

## 🚦 1. Control de Ámbito (Scope Restriction)

Para optimizar el uso de tokens de contexto y evitar la contaminación de información entre proyectos:
*   **Solo consulta el espacio de trabajo activo:** Al ejecutar herramientas de búsqueda o lectura de directorios, limítate **estrictamente** al directorio actual de ejecución (`/home/august/code/bgust-nlp-ecosystem` y sus subdirectorios).
*   **Prohibición de rutas externas:** No intentes listar, leer o referenciar archivos de directorios ajenos (como `intellideep-code` o `/home/august/.gemini/antigravity-cli/brain`), salvo que el usuario lo solicite explícitamente.

---

## 🧠 2. Memoria Dinámica mediante GCC

El ecosistema utiliza GCC para gestionar el historial dinámico de cambios. Al iniciar:
1.  Lee el archivo [.GCC/index.yaml](file:///home/august/code/bgust-nlp-ecosystem/.GCC/index.yaml) para entender el historial de commits, intenciones de cambios, ramas virtuales y decisiones de diseño tomadas previamente.
2.  Consulta [.GCC/.bridge-log](file:///home/august/code/bgust-nlp-ecosystem/.GCC/.bridge-log) para verificar los identificadores de cambios más recientes.

---

## 🛡️ 3. Protocolo de Seguridad Estricta (Pre-Commit / Pre-Push)

Antes de realizar cualquier commit o empujar cambios a repositorios remotos en GitHub:
1.  **Auditoría de Ubicación:** Verifica el directorio exacto (`pwd`) y la rama activa (`git branch --show-current`).
2.  **Reporte Estructurado:** Detén tu ejecución y presenta al usuario un reporte detallado con el siguiente formato exacto:
    ```markdown
    📍 Directorio actual: [Ruta completa del módulo]
    🌿 Rama activa: [Nombre de la rama]
    📦 Archivos a modificar/subir:
       - [Archivo 1]
       - [Archivo 2]
    ```
3.  **Confirmación Humana obligatoria:** Haz la pregunta explícita: **`¿Confirma que estos datos son correctos para proceder con el commit/push?`**. No ejecutes ninguna acción de git commit o push hasta recibir confirmación afirmativa directa del usuario.

---

## 📦 4. Estándar de Distribución (Dual Cargo & NAPI)

Para módulos híbridos como `bgustdown` que se distribuyen por múltiples canales:
*   **Dual Crate:** El [Cargo.toml](file:///home/august/code/bgust-nlp-ecosystem/bgustdown/Cargo.toml) de compilación principal debe mantener `crate-type = ["rlib", "cdylib"]` para permitir ser usado como dependencia de Rust (`rlib`) y a la vez generar los bindings de Node.js (`cdylib`).
*   **Sincronización:** Los archivos de distribución en la carpeta `docs/` (`docs/crates/` y `docs/npm/`) deben mantener consistencia de versión con la raíz del proyecto.
