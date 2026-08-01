use crate::forged_backbone::{BackboneFamily, ForgedBackbone, ForgedBackboneMetadata};
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

pub trait BurnTensorLike {
    type Backend: Backend;
    fn to_mean_f32(&self, backend: &Self::Backend) -> Vec<f32>;
}

pub trait Backend: Debug + Copy + Send + Sync + 'static {
    fn name() -> &'static str;
}

pub trait BurnForgedBackbone: Send {
    type B: Backend;
    type Tensor: BurnTensorLike<Backend = Self::B>;
    fn dim(&self) -> usize;
    fn name(&self) -> &str;
    fn family(&self) -> BackboneFamily;
    fn forward_backbone(&self, tokens: &[i32], backend: &Self::B) -> anyhow::Result<Self::Tensor>;
    fn embed_via_burn(&self, tokens: &[i32], backend: &Self::B) -> anyhow::Result<Vec<f32>> {
        let tensor = self.forward_backbone(tokens, backend)?;
        Ok(tensor.to_mean_f32(backend))
    }
}

impl<T: BurnForgedBackbone + ?Sized> ForgedBackboneMetadataProxy for T {
    fn metadata(&self) -> ForgedBackboneMetadata {
        ForgedBackboneMetadata {
            name: self.name().to_string(),
            family: self.family(),
            dim: self.dim(),
        }
    }
}

pub trait ForgedBackboneMetadataProxy {
    fn metadata(&self) -> ForgedBackboneMetadata;
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BurnAdapterDescriptor {
    pub name: String,
    pub family: BackboneFamily,
    pub dim: usize,
    pub backend: String,
    pub version: String,
}

impl BurnAdapterDescriptor {
    pub fn from_burn<B: BurnForgedBackbone + ?Sized>(b: &B) -> Self {
        Self {
            name: b.name().to_string(),
            family: b.family(),
            dim: b.dim(),
            backend: <B::B as Backend>::name().to_string(),
            version: crate::forged_backbone::FORGED_BACKBONE_VERSION.to_string(),
        }
    }
}

pub struct BurnToForgedBridge<B: BurnForgedBackbone> {
    inner: B,
    backend: B::B,
}

impl<B: BurnForgedBackbone> BurnToForgedBridge<B> {
    pub fn new(inner: B, backend: B::B) -> Self {
        Self { inner, backend }
    }
    pub fn inner(&self) -> &B {
        &self.inner
    }
    pub fn backend(&self) -> &B::B {
        &self.backend
    }
}

impl<B: BurnForgedBackbone + Sync> ForgedBackbone for BurnToForgedBridge<B> {
    fn family(&self) -> BackboneFamily {
        self.inner.family()
    }
    fn dim(&self) -> usize {
        self.inner.dim()
    }
    fn embed(&self, text: &str) -> Vec<f32> {
        let tokens = simple_tokenize(text, self.inner.dim());
        match self.inner.embed_via_burn(&tokens, &self.backend) {
            Ok(v) => v,
            Err(_) => fallback_embed(text, self.inner.dim()),
        }
    }
    fn name(&self) -> &str {
        self.inner.name()
    }
}

fn fallback_embed(text: &str, dim: usize) -> Vec<f32> {
    let mut v = vec![0.0; dim];
    for (i, b) in text.bytes().enumerate() {
        v[i % dim] += b as f32 / 255.0;
    }
    v
}

fn simple_tokenize(text: &str, max_len: usize) -> Vec<i32> {
    let mut out: Vec<i32> = text
        .bytes()
        .take(max_len)
        .map(|b| (b % 250) as i32 + 1)
        .collect();
    if out.is_empty() {
        out.push(1);
    }
    out
}

pub trait FromBurn<B: BurnForgedBackbone> {
    fn bridge(inner: B, backend: B::B) -> Box<dyn ForgedBackbone>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forged_backbone::{AdapterKind, BackboneFamily, HybridOrder};

    #[derive(Debug, Clone, Copy)]
    struct DummyBackend;
    impl Backend for DummyBackend {
        fn name() -> &'static str {
            "dummy"
        }
    }

    struct DummyTensor(Vec<f32>);
    impl BurnTensorLike for DummyTensor {
        type Backend = DummyBackend;
        fn to_mean_f32(&self, _backend: &DummyBackend) -> Vec<f32> {
            self.0.clone()
        }
    }

    struct DummyBurn {
        name: String,
        dim: usize,
    }

    impl BurnForgedBackbone for DummyBurn {
        type B = DummyBackend;
        type Tensor = DummyTensor;
        fn dim(&self) -> usize {
            self.dim
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn family(&self) -> BackboneFamily {
            BackboneFamily::Transformer
        }
        fn forward_backbone(&self, tokens: &[i32], _backend: &DummyBackend) -> anyhow::Result<DummyTensor> {
            let mut v = vec![0.0; self.dim];
            for (i, t) in tokens.iter().enumerate() {
                v[i % self.dim] += *t as f32 / 1000.0;
            }
            Ok(DummyTensor(v))
        }
    }

    #[test]
    fn burn_bridge_implements_forged_backbone() {
        let backend = DummyBackend;
        let inner = DummyBurn {
            name: "dummy-burn".into(),
            dim: 8,
        };
        let bridge = BurnToForgedBridge::new(inner, backend);
        assert_eq!(bridge.name(), "dummy-burn");
        assert_eq!(bridge.dim(), 8);
        assert_eq!(bridge.family(), BackboneFamily::Transformer);
        let v = bridge.embed("hello");
        assert_eq!(v.len(), 8);
    }

    #[test]
    fn descriptor_reflects_metadata() {
        let inner = DummyBurn {
            name: "dummy-burn".into(),
            dim: 8,
        };
        let d = BurnAdapterDescriptor::from_burn(&inner);
        assert_eq!(d.backend, "dummy");
        assert_eq!(d.family, BackboneFamily::Transformer);
        assert_eq!(d.dim, 8);
        assert_eq!(d.version, crate::forged_backbone::FORGED_BACKBONE_VERSION);
    }

    #[test]
    fn fallback_embed_dim_matches() {
        let backend = DummyBackend;
        let inner = DummyBurn {
            name: "x".into(),
            dim: 6,
        };
        let bridge = BurnToForgedBridge::new(inner, backend);
        assert_eq!(bridge.embed("").len(), 6);
    }

    #[test]
    fn simple_tokenize_empty() {
        assert_eq!(simple_tokenize("", 4), vec![1]);
        assert_eq!(simple_tokenize("hi", 4).len(), 2);
    }

    #[test]
    fn adapter_kinds_still_compile() {
        let _ = AdapterKind::Procrustes.as_str();
        let _ = HybridOrder::TransformerThenSSM.as_str();
    }
}
