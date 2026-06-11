# 🌌 Propuesta de Arquitectura: La Forja de Modelos (bgustforge)
## Sistema Modular de Aprendizaje y Mapeo Semántico Multi-Arquitectura

Esta propuesta técnica evalúa la viabilidad y detalla el diseño para convertir **bgustforge** en un motor modular híbrido ("Forja"), donde arquitecturas (BERT, Mamba), algoritmos clásicos (Linfa/Smartcore) y mapeos de representación (Embedding Translators) se combinen dinámicamente como bloques de construcción atómicos guiados por SurrealDB.

---

## 🏛️ 1. Filosofía de la "Forja": Átomos, Moléculas y Recetas

Para cambiar el paradigma de entrenamiento tradicional (monolítico), redefinimos el flujo de ejecución en tres capas conceptuales:

```
  ┌────────────────────────────────────────────────────────────────────────┐
  │ 1. ÁTOMOS (Bloques de Cómputo Base)                                    │
  │  [Encoder (BERT)]   [SSM (Mamba)]   [Cluster (K-Means)]   [Proj (MLP)] │
  └───────────────────────────────────┬────────────────────────────────────┘
                                      │ Combinación Dinámica
                                      ▼
  ┌────────────────────────────────────────────────────────────────────────┐
  │ 2. MOLÉCULAS (Pipelines Compuestos)                                    │
  │  [BERT-Extractor + Mamba-Processor]      [Distil: BERT ➔ Mamba]        │
  └───────────────────────────────────┬────────────────────────────────────┘
                                      │ Enrutamiento y Orquestación
                                      ▼
  ┌────────────────────────────────────────────────────────────────────────┐
  │ 3. RECETAS (Configuración Declarativa en SurrealDB)                    │
  │  { project_id: "translation", active_atoms: [...], loss: "procrustes" }│
  └────────────────────────────────────────────────────────────────────────┘
```

1. **Átomos:** Componentes de procesamiento de grano fino expuestos a través de **Traits en Rust**. Ejemplos: `Tokenize`, `Encode`, `SequenceProcess`, `Project`, `Cluster`, `Loss`.
2. **Moléculas:** Combinaciones de átomos estructuradas mediante grafos de ejecución dinámicos (usando crates como `petgraph` en Rust).
3. **Recetas:** La declaración en SurrealDB que especifica la combinación exacta de átomos, sus hiperparámetros y el flujo de gradiente entre ellos.

---

## 🔬 2. Análisis de Viabilidad y Estado del Ecosistema

Dada la base de código actual de **bgustforge**, la viabilidad de esta transición es **Alta (8.5/10)**.

### Fortalezas del Ecosistema Actual:
* **Abstracción Modular Existente:** El microservicio [bgusttrainer/src/lego.rs](file:///home/august/code/bgustforge/bgusttrainer/src/lego.rs) ya cuenta con una estructura enum `LegoBlock` que encapsula bloques independientes (BERT, Mamba, MonteCarlo, Regresión Lineal/Logística, etc.) ejecutados bajo demanda.
* **Orquestación Guiada por Datos:** Ya tenemos un esquema en SurrealDB (`project_modules`) que dicta qué bloques activar para cada proyecto, lo que facilita la migración a un modelo de configuración de "Recetas".
* **Base Criptográfica y Cacheable:** La API segura de `bgustserver` puede recibir y descifrar representaciones en formatos vectoriales densos (Parquet/Arrow), sirviendo como el puente ideal de transporte de embeddings.

### Brechas a Resolver (Roadmap de Refactorización):
* **Fino Grano (Desacoplamiento):** Actualmente, el bloque `BERT` en `lego.rs` realiza todo el proceso (cómputo del encoder, heads y cálculo de pérdida) internamente. Es necesario separar el *backbone* (Encoder) del *head* (Loss/Task).
* **Flujo de Gradientes Híbrido:** Para realizar destilación entre un modelo en Burn (Rust) y otro algoritmo, debemos estandarizar el paso de tensores intermedios con gradiente habilitado.

---

## 🛠️ 3. Especificación Técnica de Casos de Uso Avanzados

### A. Destilación de Conocimiento (Transformer BERT ➔ Mamba SSM)
Permite transferir la capacidad de extracción de un BERT grande (Teacher) a un modelo recursivo lineal Mamba (Student), optimizando el rendimiento de inferencia local.

* **Mecánica:**
  * El átomo `Teacher` (BERT) corre en modo congelado (`no_grad`) generando logits y representaciones intermedias (embeddings de tokens).
  * El átomo `Student` (Mamba) calcula su pasada normal acumulando gradientes.
  * El átomo `DistillationLoss` computa dos pérdidas:
    1. **Hard Loss (CrossEntropy):** Pérdida de predicción directa en etiquetas reales.
    2. **Soft Loss (KL-Divergence / MSE):** Compara los logits o embeddings intermedios del estudiante con los del maestro usando una temperatura $T$.
* **Ecuación de Pérdida combinada:**
  $$\mathcal{L} = \alpha T^2 \mathcal{L}_{KL}(\text{Student}, \text{Teacher}) + (1 - \alpha) \mathcal{L}_{CE}(\text{Student}, \text{Labels})$$

### B. Híbrido Secuencial (BERT como Extractor + Mamba como Procesador)
Combina la gran capacidad de contexto bidireccional local de BERT con el escalado lineal en secuencias largas de Mamba.

```
  Documento Legal ──► [ BERT Encoder ] ──► Secuencia de Embeddings ──► [ Mamba Processor ] ──► Clasificación
```
* **Mecánica:**
  * El texto se tokeniza y pasa por el **BERT Backbone** para extraer embeddings contextualizados de alta fidelidad para cada palabra/frase.
  * En lugar de procesar los tokens de forma aislada, la secuencia de embeddings resultantes se inyecta como entrada continua al **Mamba Backbone**.
  * Mamba procesa la secuencia temporalmente con su recurrencia lineal libre de embeddings posicionales, acumulando la memoria histórica del documento legal.

### C. Traductores de Embeddings Isomórficos (Mapeo Semántico No Lineal)
Permite alinear espacios de representación de diferentes modelos (ej. traducir embeddings de GPT-2 a Gemini o a un espacio legal local) sin limitarse a la similitud de coseno, habilitando enrutamientos complejos.

* **Enfoques de Mapeo Semántico:**
  1. **Alineación Orogonal (Procrustes):** Encuentra una matriz de rotación óptima $W$ que proyecta el espacio $X$ (Origen) al espacio $Y$ (Destino) resolviendo:
     $$\min_{W} \| X W - Y \|_F \quad \text{sujeto a } W^T W = I$$
     *Preserva la distancia métrica original pero en el nuevo espacio.*
  2. **Enrutamiento por Clustering (K-Means/GMM):** El espacio de origen se divide en $K$ clústeres semánticos. Cada clúster tiene asignada una pequeña red neuronal de proyección (MLP) entrenada específicamente para ese dominio conceptual (ej. contratos, penal, laboral).
  3. **Mapeo por Árboles de Decisión / Random Forests:** Traduce coordenadas dimensionales de embeddings de forma no lineal. Útil para mapear discontinuidades semánticas donde la distancia euclidiana no es representativa.

---

## 💻 4. Prototipo de Abstracción en Rust (Traits de la Forja)

Para implementar este paradigma, proponemos la refactorización de `bgusttrainer/src/model.rs` bajo los siguientes Traits modulares:

```rust
use burn::tensor::{Tensor, Backend};

/// Representa a cualquier backbone capaz de procesar tensores de entrada y devolver representaciones densas.
pub trait BackboneAtom<B: Backend, const D_IN: usize, const D_OUT: usize> {
    type Input;
    fn forward_backbone(&self, input: Self::Input) -> Tensor<B, D_OUT>;
}

/// Define la interfaz para realizar traducción o mapeo de vectores en el espacio latente.
pub trait ProjectionAtom<B: Backend> {
    fn project_embeddings(&self, source: Tensor<B, 2>) -> Tensor<B, 2>;
}

/// Permite instanciar clasificadores o regresores clásicos o profundos sobre embeddings.
pub trait DecisionAtom<B: Backend> {
    type Prediction;
    fn predict(&self, embeddings: Tensor<B, 2>) -> Self::Prediction;
}

/// Orquestador de Destilación
pub struct DistillationForge<B: Backend, T, S> 
where
    T: BackboneAtom<B, 2, 3>, // Teacher (ej. BERT)
    S: BackboneAtom<B, 2, 3>, // Student (ej. Mamba)
{
    pub teacher: T,
    pub student: S,
    pub alpha: f64,
    pub temperature: f64,
}
```

---

## 🗄️ 5. Recetas Declarativas: Schema de SurrealDB (`forge_recipes`)

Para configurar y clonar dinámicamente estos pipelines, registramos el esquema en SurrealDB:

```surrealql
-- Definición de tabla para recetas de la forja
DEFINE TABLE forge_recipes SCHEMALESS;

-- Ejemplo: Receta para Destilación de BERT a Mamba
CREATE forge_recipes:distil_bert_mamba CONTENT {
    recipe_id: "distil_bert_mamba",
    description: "Destila conocimiento semántico de RoBERTalex a Mamba local",
    architecture: {
        type: "Distillation",
        teacher: {
            atom: "BERT",
            checkpoint: "models/legal-bert-es/",
            config: { n_layers: 12, d_model: 768 }
        },
        student: {
            atom: "Mamba",
            config: { n_layers: 6, d_model: 256, d_state: 16 }
        }
    },
    training: {
        loss_function: "KL_Divergence",
        alpha: 0.7,
        temperature: 2.0,
        optimizer: { type: "AdamW", lr: 5e-5 }
    }
};

-- Ejemplo: Receta para Traductor Semántico Híbrido (Procrustes + K-Means)
CREATE forge_recipes:translator_gpt2_gemini CONTENT {
    recipe_id: "translator_gpt2_gemini",
    description: "Mapea espacio de embeddings de origen a destino con rotación Procrustes",
    architecture: {
        type: "EmbeddingTranslator",
        source_dim: 768,    -- GPT-2
        target_dim: 3072,   -- Gemini 3.5
        alignment: {
            method: "Procrustes",
            orthogonal_constraint: true
        },
        routing: {
            method: "K-Means",
            clusters: 12
        }
    }
};
```

---

## 📈 6. Conclusión y Recomendación de Viabilidad

La propuesta de la "Forja" de **bgustforge** no solo es viable, sino que se alinea perfectamente con la arquitectura de microservicios Rust offline-first que has construido. Al delegar la orquestación a SurrealDB y modelar los bloques en Rust utilizando Traits en Burn/Candle, obtienes flexibilidad total y rendimiento de nivel de sistema sin el overhead de frameworks monolíticos de Python.

---
*Documento preparado para su evaluación técnica en `docs/plans/forge_vision_proposal.md`.*
