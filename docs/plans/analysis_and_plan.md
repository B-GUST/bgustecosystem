# Plan de Implementación Definitivo: `bgustdown-img` y `bgustdown-landing` 📋

Este documento detalla los pasos acordados para mejorar el preprocesamiento de imágenes en `bgustdown-img` (utilizando binarización adaptativa local de alta fidelidad) y actualizar la landing page `bgustdown-landing` para destacar su valor en optimización de tokens y pipelines ETL.

---

## 🛠️ 1. Módulo `bgustdown-img` (Futuro `bgustreadimg`)

Implementaremos el **Algoritmo de Binarización Adaptativa de Sauvola** en Rust. Este algoritmo es el estándar de la industria para limpieza de documentos escaneados e imágenes con sombras/iluminación no uniforme.

### A. Algoritmo de Sauvola (Matemática Local en Rust)
Para cada píxel $(x,y)$, calcularemos el umbral dinámico $T(x,y)$ usando una ventana deslizante (ej. $25 \times 25$ píxeles):
$$T(x,y) = m(x,y) \cdot \left( 1 + k \cdot \left( \frac{s(x,y)}{R} - 1 \right) \right)$$
Donde:
*   $m(x,y)$ es la media local de brillo.
*   $s(x,y)$ es la desviación estándar local.
*   $R = 128$ (rango dinámico para imágenes de 8 bits).
*   $k = 0.2$ (parámetro de control de contraste de bordes).

### B. Interfaz Dinámica desde JS (NAPI-RS)
Modificaremos `preprocess_image` para aceptar un objeto de configuración opcional:
```typescript
export interface PreprocessConfig {
  windowSize?: number; // Tamaño de ventana local (defecto: 25)
  k?: number;          // Sensibilidad del contraste (defecto: 0.2)
  targetWidth?: number;// Ancho máximo de redimensionamiento (defecto: 1920)
}
```

### C. Versionado y Estructura
*   Actualizar [Cargo.toml](file:///home/august/code/bgust-nlp-ecosystem/bgustdown-img/Cargo.toml) y [package.json](file:///home/august/code/bgust-nlp-ecosystem/bgustdown-img/package.json) a la versión **`0.1.4`**.
*   Añadir `.gitignore` estándar para ignorar `target/`, `node_modules/` y `.GCC/`.

---

## 💻 2. Módulo `bgustdown-landing` (Next.js)

Actualizaremos la landing page para enfocarla en el valor integral de **`bgustdown`** como optimizador de costos de LLMs y motor ETL.

### A. Bumping de Versión
*   Cambiar todas las referencias de versión a **`v0.1.4`** en [page.tsx](file:///home/august/code/bgust-nlp-ecosystem/bgustdown-landing/src/app/page.tsx).

### B. Nueva Sección Visual: "Optimizador de Contexto & Pipeline ETL"
Añadiremos secciones interactivas usando Tailwind CSS y React en [page.tsx](file:///home/august/code/bgust-nlp-ecosystem/bgustdown-landing/src/app/page.tsx):

1.  **Métrica de Reducción de Tokens (Token Saving Calculator):**
    *   Una tarjeta visual interactiva que compare el consumo de tokens de un archivo PDF nativo sucio frente a un Markdown limpio procesado por `bgustdown`, mostrando un ahorro de hasta **~70% en costos de llamadas de API de LLMs**.
2.  **Visualizador de Pipeline ETL:**
    *   Un diagrama visual con animaciones de transiciones de datos:
        `Origen Sucio (PDF/Excel) -> Limpieza & Tokenización (bgustdown) -> Apache Arrow (Tabular) / Markdown (Texto) -> Base de datos Vectorial / LLM`.
3.  **Simulación de Consola de Limpieza de Datos:**
    *   Una consola de comandos interactiva que muestre en tiempo real la eliminación de ruido en las celdas, conversión de fechas a estándares ISO y el formateo de tablas complejas.
4.  **Slider de Binarización de Documento:**
    *   Una comparativa de imagen interactiva mostrando cómo se limpia y binariza un documento escaneado ruidoso para mejorar la precisión del OCR del PDF.
