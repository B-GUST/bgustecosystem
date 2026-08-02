# Recetas Forge

Forge es el **lenguaje de recetas** para ensamblar backbones de ML/DL. Está implementado en
`bgust-common::forged_backbone` y expuesto vía HTTP en `bgustforge`.

## Abstracciones núcleo

| Trait | Propósito |
|-------|-----------|
| `ForgedBackbone` | Un modelo que devuelve embeddings dado un texto. Reporta `family()` (Transformer / SSM / Hybrid) y `dim()`. |
| `BackboneAdapter` | Traduce embeddings entre dos espacios. Implementa `fit()` sobre muestras emparejadas y `translate()`. Tipos: `Procrustes`, `KMeans`, `DecisionTree`. |
| `HybridSequencer` | Compone dos backbones (p. ej. BERT → Mamba) vía un adapter. El orden se fija en construcción. |
| `DistillationRecipe` | Config declarativa de `teacher_name`, `student_family`, `temperature`, `epochs`, `batch_size`, `lr`. `validate()` rechaza hiperparámetros inválidos. |

## Superficie HTTP

```http
GET  /v1/forge/recipes
GET  /v1/forge/adapters
POST /v1/forge/recipes/plan
Content-Type: application/json
{
  "teacher_name": "bert-legal",
  "student_family": "SSM",
  "temperature": 2.0,
  "epochs": 3,
  "batch_size": 16,
  "lr": 1e-4,
  "adapter_kind": "Procrustes",
  "hybrid_order": "Transformer→SSM"
}
```

La respuesta del plan incluye un `recipe_id` generado, `estimated_steps` y el estado de validación.

## Adaptadores

- **Procrustes** — rotación ortogonal que minimiza la distancia Frobenius al cuadrado entre
  embeddings alineados. Funciona mejor cuando ambos espacios son densos y de dimensión comparable.
- **KMeans** — cuantiza el embedding teacher al centroide más cercano del student. Útil cuando el
  student es un modelo de espacio de estados discreto.
- **DecisionTree** — proyección simbólica para interpretabilidad.

## Secuenciación híbrida

```rust
use bgust_common::forged_backbone::{HybridSequencer, HybridOrder, BackboneFamily};

let sequencer = HybridSequencer::new(bert, mamba, adapter, HybridOrder::TransformerThenSSM);
let y: Vec<f32> = sequencer.forward("el recurso de amparo es procedente");
```
