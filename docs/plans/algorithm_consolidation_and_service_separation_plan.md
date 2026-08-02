# Plan de Consolidación de Algoritmos y Separación Estricta de Servicios

**Estado**: PROPOSED / AWAITING USER REVIEW  
**Fecha**: 2026-08-02  
**Autor**: Antigravity AI & B-GUST Engineering  
**Referencia GCC**: Decision D009 / Timeline C038  

---

## 1. Diagnóstico y Auditoría del Ecosistema

Tras auditar los microservicios actuales (`bgusttrainer`, `bgustsimulator`, `bgustflow`, `bgustserver`, `bgustcli`), se identificaron las siguientes brechas de separación de responsabilidades:

### 1.1. `bgusttrainer`
Actualmente mezcla modelos de aprendizaje profundo pesados (Deep Learning) con algoritmos analíticos clásicos:
- ❌ **`CosineSimilarityBlock`**: Similitud vectorial producto punto / norma en `lego.rs`.
- ❌ **`LinearRegressionBlock`**: Gradiente descendente para ajuste lineal $y = wx + b$.
- ❌ **`LogisticRegressionBlock`**: Clasificación binaria con función sigmoide y pérdidas logarítmicas.
- ❌ **`MonteCarloBlock`**: Muestreo sintético y evaluación probabilística.
- ❌ **`SentimentAnalysisBlock`**: Análisis de sentimiento basado en léxico y diccionarios.
- ✅ **`BERTBlock`**, **`MambaBlock`**, **`ISABlock`**, **`DqnBlock`**: Modelos de redes neuronales y RL que sí pertenecen legítimamente a la capa de entrenamiento (`bgusttrainer`).

### 1.2. `bgustsimulator`
- Contiene algoritmos matemáticos puros:
  - **`nash.rs`**: Equilibrio de Nash mediante Fictitious Play en matrices de juego.
  - **`stats.rs`**: Estimación de riesgo Monte Carlo con intervalos de confianza del 95%.
- Estos algoritmos deben estar disponibles en el catálogo de `bgustalgorithms` para ser reutilizados por cualquier otro microservicio, mientras `bgustsimulator` actúa como cliente/orquestador diagnóstico.

### 1.3. `bgustcli`
- El script de infraestructura `bgustcli up` levanta 5 demonios (`bgustsimulator`, `bgustserver`, `bgustflow`, `bgustforge`, `bgustscraper`), pero **omite `bgustalgorithms`**.
- La CLI no posee comandos nativos para interactuar con la API de algoritmos (p. ej. `bgustcli algorithms list` o `bgustcli algorithms run`).

---

## 2. Visión y Principios de Arquitectura por Capas

Para garantizar un diseño modular, de alta mantenibilidad y 100% offline-first:

1. **Capa 1 — Microservicio `bgustalgorithms` (Algoritmos Puros & Analítica Clásica)**:
   - **Responsabilidad Única**: Algoritmos puros, matriciales, probabilísticos, búsqueda en grafos, regresiones clásicas y métricas vectoriales.
   - **Cero dependencias pesadas de GPU/Burn/PyTorch**.
   - Servidor HTTP Axum ligero con puerto dinámico y catálogo en SurrealDB / memoria.

2. **Capa 2 — Microservicio `bgusttrainer` (Entrenamiento & Deep Learning)**:
   - **Responsabilidad Única**: Entrenamiento, destilación y ajuste de hiperparámetros de redes neuronales (BERT, Mamba, ISA, DQN, Safetensors, MLflow).
   - Delegación en `bgustalgorithms` para métricas clásicas (ej. similitud coseno o regresiones auxiliares).

3. **Capa 3 — Microservicio `bgustsimulator` (Diagnóstico & Simulación)**:
   - Evaluador de riesgos para ingesta y flujos. Consume los algoritmos `monte_carlo_risk` y `nash_equilibrium` desde `bgustalgorithms`.

4. **Capa 4 — CLI y Gobernanza (`bgustcli` & GCC)**:
   - Orquestación completa del ciclo de vida (`up`, `status`, `stop`) incluyendo `bgustalgorithms`.
   - Subcomandos de gestión directa de algoritmos.

---

## 3. Plan de Acción por Fases

### **Fase 1: Migración e Implementación en `bgustalgorithms`**
- [ ] Implementar los nuevos algoritmos clásicos en `bgustalgorithms/src/algorithms/`:
  - `linear_regression.rs` (Regresión lineal clásica)
  - `logistic_regression.rs` (Regresión logística clásica)
  - `cosine_similarity.rs` (Métrica de similitud coseno vectorial)
  - `sentiment_lexicon.rs` (Análisis de polaridad basado en reglas/léxico)
  - `nash_equilibrium.rs` (Equilibrio de Nash vía Fictitious Play)
  - `monte_carlo_risk.rs` (Simulación de riesgo y percentiles)
- [ ] Registrar todos los algoritmos en el `AlgorithmCatalog`.

### **Fase 2: Refactorización y Aislamiento de `bgusttrainer` y `bgustsimulator`**
- [ ] Refactorizar `bgusttrainer/src/lego.rs` para eliminar duplicidad de código clásico y consumir `bgustalgorithms` o enfocar el crate exclusivamente en DL/MLflow.
- [ ] Conectar `bgustsimulator` con `bgustalgorithms` para la resolución de simulaciones.

### **Fase 3: Actualización del CLI (`bgustcli`)**
- [ ] Agregar `bgustalgorithms` a la lista de demonios administrados en `bgustcli/src/up.rs`.
- [ ] Agregar el subcomando `bgustcli algorithms` (`list`, `run`, `info`) en `main.rs` y `api.rs`.
- [ ] Incluir `bgustalgorithms` en la verificación de estado (`bgustcli status` y `bgustcli e2e`).

### **Fase 4: Documentación y Registro en GCC**
- [ ] Actualizar la documentación técnica en `docs/` y libros `mdBook`.
- [ ] Registrar la decisión D009 y la entrada C038 en `.GCC/index.yaml`.

---

## 4. Criterios de Aceptación

1. `cargo check --workspace` compila limpiamente sin advertencias críticas.
2. `cargo test -p bgustalgorithms` y `cargo test -p bgustcli` pasan al 100%.
3. `bgustcli up` enciende correctamente `bgustalgorithms` y registra su salud en el registro cifrado.
4. `bgustcli status` muestra a `bgustalgorithms` con estado `UP` y puerto dinámico enlazado.
