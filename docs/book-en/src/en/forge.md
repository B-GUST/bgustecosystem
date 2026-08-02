# Forge Recipes

Forge is the **recipe language** for assembling ML/DL backbones. It is implemented in
`bgust-common::forged_backbone` and surfaced via HTTP in `bgustforge`.

## Core abstractions

| Trait | Purpose |
|-------|---------|
| `ForgedBackbone` | A model that returns embeddings given text. Reports `family()` (Transformer / SSM / Hybrid) and `dim()`. |
| `BackboneAdapter` | Translates embeddings between two spaces. Implements `fit()` over paired samples and `translate()`. Kinds: `Procrustes`, `KMeans`, `DecisionTree`. |
| `HybridSequencer` | Composes two backbones (e.g. BERT → Mamba) via an adapter. Order is fixed at construction. |
| `DistillationRecipe` | Declarative config for `teacher_name`, `student_family`, `temperature`, `epochs`, `batch_size`, `lr`. `validate()` rejects bad hyperparameters. |

## HTTP surface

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

The plan response includes a generated `recipe_id`, `estimated_steps`, and validation status.

## Adapters

- **Procrustes** — orthogonal rotation that minimizes squared Frobenius distance between aligned
  embeddings. Best when both spaces are dense and well-matched in dimensionality.
- **KMeans** — quantizes the teacher embedding to the nearest student centroid. Useful when the
  student is a discrete state-space model.
- **DecisionTree** — symbolic projection for interpretability.

## Hybrid sequencing

```rust
use bgust_common::forged_backbone::{HybridSequencer, HybridOrder, BackboneFamily};

let sequencer = HybridSequencer::new(bert, mamba, adapter, HybridOrder::TransformerThenSSM);
let y: Vec<f32> = sequencer.forward("el recurso de amparo es procedente");
```
