use serde::{Deserialize, Serialize};

pub const FORGED_BACKBONE_VERSION: &str = "2.0.0";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum BackboneFamily {
    Transformer,
    SSM,
    Hybrid,
}

impl BackboneFamily {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transformer => "Transformer",
            Self::SSM => "SSM",
            Self::Hybrid => "Hybrid",
        }
    }
}

pub trait ForgedBackbone: Send + Sync {
    fn family(&self) -> BackboneFamily;
    fn dim(&self) -> usize;
    fn embed(&self, text: &str) -> Vec<f32>;
    fn name(&self) -> &str;
}

pub struct ForgedBackboneMetadata {
    pub name: String,
    pub family: BackboneFamily,
    pub dim: usize,
}

impl<T: ForgedBackbone + ?Sized> From<&T> for ForgedBackboneMetadata {
    fn from(b: &T) -> Self {
        Self {
            name: b.name().to_string(),
            family: b.family(),
            dim: b.dim(),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum AdapterKind {
    Procrustes,
    KMeans,
    DecisionTree,
}

impl AdapterKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Procrustes => "Procrustes",
            Self::KMeans => "KMeans",
            Self::DecisionTree => "DecisionTree",
        }
    }
}

pub trait BackboneAdapter: Send + Sync {
    fn kind(&self) -> AdapterKind;
    fn source_dim(&self) -> usize;
    fn target_dim(&self) -> usize;
    fn fit(&mut self, source: &[Vec<f32>], target: &[Vec<f32>]) -> anyhow::Result<()>;
    fn translate(&self, embedding: &[f32]) -> Vec<f32>;
    fn is_fitted(&self) -> bool;
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum HybridOrder {
    TransformerThenSSM,
    SSMThenTransformer,
}

impl HybridOrder {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TransformerThenSSM => "Transformer→SSM",
            Self::SSMThenTransformer => "SSM→Transformer",
        }
    }
}

pub struct HybridSequencer<B1: ForgedBackbone, B2: ForgedBackbone, A: BackboneAdapter> {
    pub first: B1,
    pub second: B2,
    pub adapter: A,
    pub order: HybridOrder,
}

impl<B1, B2, A> HybridSequencer<B1, B2, A>
where
    B1: ForgedBackbone,
    B2: ForgedBackbone,
    A: BackboneAdapter,
{
    pub fn new(first: B1, second: B2, adapter: A, order: HybridOrder) -> Self {
        Self { first, second, adapter, order }
    }

    pub fn forward(&self, text: &str) -> Vec<f32> {
        let intermediate = self.first.embed(text);
        let translated = self.adapter.translate(&intermediate);
        self.second.embed(&format!("{:?}", translated))
    }

    pub fn dims(&self) -> (usize, usize) {
        (self.first.dim(), self.second.dim())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DistillationRecipe {
    pub teacher_name: String,
    pub student_family: BackboneFamily,
    pub temperature: f32,
    pub epochs: u32,
    pub batch_size: u32,
    pub lr: f32,
}

impl DistillationRecipe {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.temperature <= 0.0 {
            anyhow::bail!("temperature must be > 0");
        }
        if self.epochs == 0 {
            anyhow::bail!("epochs must be > 0");
        }
        if self.batch_size == 0 {
            anyhow::bail!("batch_size must be > 0");
        }
        if self.lr <= 0.0 {
            anyhow::bail!("lr must be > 0");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyBackbone {
        name: String,
        family: BackboneFamily,
        dim: usize,
    }

    impl ForgedBackbone for DummyBackbone {
        fn family(&self) -> BackboneFamily { self.family }
        fn dim(&self) -> usize { self.dim }
        fn embed(&self, text: &str) -> Vec<f32> {
            let mut v = vec![0.0; self.dim];
            for (i, b) in text.bytes().enumerate() {
                v[i % self.dim] += b as f32 / 255.0;
            }
            v
        }
        fn name(&self) -> &str { &self.name }
    }

    struct IdentityAdapter {
        src: usize,
        dst: usize,
        fitted: bool,
    }

    impl BackboneAdapter for IdentityAdapter {
        fn kind(&self) -> AdapterKind { AdapterKind::Procrustes }
        fn source_dim(&self) -> usize { self.src }
        fn target_dim(&self) -> usize { self.dst }
        fn fit(&mut self, _source: &[Vec<f32>], _target: &[Vec<f32>]) -> anyhow::Result<()> {
            self.fitted = true;
            Ok(())
        }
        fn translate(&self, embedding: &[f32]) -> Vec<f32> {
            if embedding.len() == self.dst {
                return embedding.to_vec();
            }
            let mut out = vec![0.0; self.dst];
            for (i, v) in embedding.iter().enumerate() {
                out[i % self.dst] += *v;
            }
            out
        }
        fn is_fitted(&self) -> bool { self.fitted }
    }

    #[test]
    fn test_family_as_str() {
        assert_eq!(BackboneFamily::Transformer.as_str(), "Transformer");
        assert_eq!(BackboneFamily::SSM.as_str(), "SSM");
        assert_eq!(BackboneFamily::Hybrid.as_str(), "Hybrid");
    }

    #[test]
    fn test_adapter_kinds() {
        assert_eq!(AdapterKind::Procrustes.as_str(), "Procrustes");
        assert_eq!(AdapterKind::KMeans.as_str(), "KMeans");
        assert_eq!(AdapterKind::DecisionTree.as_str(), "DecisionTree");
    }

    #[test]
    fn test_hybrid_order() {
        assert_eq!(HybridOrder::TransformerThenSSM.as_str(), "Transformer→SSM");
        assert_eq!(HybridOrder::SSMThenTransformer.as_str(), "SSM→Transformer");
    }

    #[test]
    fn test_distillation_recipe_validate_ok() {
        let r = DistillationRecipe {
            teacher_name: "bert-base".into(),
            student_family: BackboneFamily::SSM,
            temperature: 2.0,
            epochs: 3,
            batch_size: 16,
            lr: 1e-4,
        };
        assert!(r.validate().is_ok());
    }

    #[test]
    #[should_panic]
    fn test_distillation_recipe_invalid_temperature() {
        let r = DistillationRecipe {
            teacher_name: "x".into(),
            student_family: BackboneFamily::SSM,
            temperature: 0.0,
            epochs: 1,
            batch_size: 1,
            lr: 1e-3,
        };
        r.validate().unwrap();
    }

    #[test]
    fn test_backbone_basic() {
        let b = DummyBackbone {
            name: "test".into(),
            family: BackboneFamily::Transformer,
            dim: 4,
        };
        assert_eq!(b.name(), "test");
        assert_eq!(b.family(), BackboneFamily::Transformer);
        assert_eq!(b.dim(), 4);
        let v = b.embed("hi");
        assert_eq!(v.len(), 4);
    }

    #[test]
    fn test_adapter_fit_and_translate() {
        let mut a = IdentityAdapter { src: 4, dst: 8, fitted: false };
        assert!(!a.is_fitted());
        a.fit(&[], &[]).unwrap();
        assert!(a.is_fitted());
        let out = a.translate(&[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(out.len(), 8);
    }

    #[test]
    fn test_hybrid_sequencer_forward() {
        let b1 = DummyBackbone { name: "bert".into(), family: BackboneFamily::Transformer, dim: 4 };
        let b2 = DummyBackbone { name: "mamba".into(), family: BackboneFamily::SSM, dim: 8 };
        let mut adapter = IdentityAdapter { src: 4, dst: 8, fitted: false };
        adapter.fit(&[], &[]).unwrap();
        let seq = HybridSequencer::new(b1, b2, adapter, HybridOrder::TransformerThenSSM);
        assert_eq!(seq.dims(), (4, 8));
        let out = seq.forward("test");
        assert_eq!(out.len(), 8);
    }
}
