//! Dynamic service registry with encrypted-at-rest storage.
//!
//! Services resolve a free port at startup (`bind_available`) and self-register
//! their real endpoint into a shared registry file. The file is encrypted with
//! the session master key (see `crate::secrets`) so a plain `cat` reveals
//! nothing. When no master key is available (e.g. local dev without a session),
//! the store transparently falls back to a plaintext JSON file.

use crate::secrets::SecretsManager;
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServiceRegistration {
    pub name: String,
    pub base_url: String,
    #[serde(default)]
    pub health_path: String,
    #[serde(default)]
    pub openapi_path: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub pid: Option<u32>,
    #[serde(default)]
    pub started_at: String,
}

impl ServiceRegistration {
    pub fn health_url(&self) -> String {
        format!("{}{}", self.base_url, self.health_path)
    }

    pub fn openapi_url(&self) -> String {
        format!("{}{}", self.base_url, self.openapi_path)
    }
}

/// Try to bind `preferred`, walking upward through `range` ports until one is
/// free. Returns the first port that binds (listener dropped immediately, so the
/// caller is responsible for binding its real socket on the returned port).
pub fn bind_available(preferred: u16, range: u16) -> u16 {
    for port in preferred..preferred.saturating_add(range) {
        if TcpListener::bind(("127.0.0.1", port)).is_ok()
            || TcpListener::bind(("0.0.0.0", port)).is_ok()
        {
            return port;
        }
    }
    preferred
}

/// Central registry file path (`.bgust/registry.enc` by default).
pub fn default_registry_file() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".bgust/ecosystem.registry.enc")
}

/// Encrypted-at-rest registry store. Safe to clone; each instance reads the
/// current file on every access.
#[derive(Clone, Debug)]
pub struct RegistryStore {
    path: PathBuf,
    manager: Option<SecretsManager>,
}

impl RegistryStore {
    /// Build a store over the default path, using the session key if available.
    pub fn default() -> Self {
        Self::new(default_registry_file(), SecretsManager::from_env().and_then(|r| r.ok()))
    }

    pub fn new(path: PathBuf, manager: Option<SecretsManager>) -> Self {
        Self { path, manager }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// True when writes will be encrypted at rest.
    pub fn is_encrypted(&self) -> bool {
        self.manager.is_some()
    }

    pub fn list(&self) -> Result<Vec<ServiceRegistration>> {
        self.read().map(|reg| reg.services)
    }

    pub fn get(&self, name: &str) -> Result<Option<ServiceRegistration>> {
        Ok(self
            .list()?
            .into_iter()
            .find(|s| s.name.eq_ignore_ascii_case(name)))
    }

    /// Insert or update a registration and persist atomically.
    pub fn register(&self, entry: ServiceRegistration) -> Result<()> {
        let mut current = self.read()?;
        current.services.retain(|s| s.name != entry.name);
        current.services.push(entry);
        current.updated_at = now_iso();
        self.write(&current)
    }

    pub fn unregister(&self, name: &str) -> Result<()> {
        let mut current = self.read()?;
        current.services.retain(|s| s.name != name);
        current.updated_at = now_iso();
        self.write(&current)
    }

    pub fn clear(&self) -> Result<()> {
        let mut current = self.read()?;
        current.services.clear();
        current.updated_at = now_iso();
        self.write(&current)
    }

    fn read(&self) -> Result<RegistryFile> {
        if !self.path.exists() {
            return Ok(RegistryFile::empty());
        }
        let raw = fs::read(&self.path)?;
        if raw.is_empty() {
            return Ok(RegistryFile::empty());
        }
        let bytes = if self.is_encrypted() {
            let blob = crate::secrets::read_encrypted_blob(&self.path).context("reading encrypted registry")?;
            let manager = self.manager.as_ref().ok_or_else(|| anyhow!("no key for encrypted registry"))?;
            manager.decrypt_blob(&blob)?
        } else if raw.len() >= 5 && &raw[0..5] == b"BGST1" {
            // Registry was written encrypted in a prior session but no key is
            // available now; do not attempt to parse ciphertext.
            return Ok(RegistryFile::empty());
        } else {
            raw
        };
        serde_json::from_slice(&bytes).with_context(|| "parsing registry file")
    }

    fn write(&self, registry: &RegistryFile) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).ok();
        }
        let bytes = serde_json::to_vec_pretty(registry).context("serializing registry")?;

        let tmp = self.path.with_extension("json.tmp");
        if let Some(manager) = &self.manager {
            manager.encrypt_file(&tmp, &bytes)?;
            fs::rename(&tmp, &self.path)?;
        } else {
            fs::write(&tmp, bytes)?;
            fs::rename(&tmp, &self.path)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RegistryFile {
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub services: Vec<ServiceRegistration>,
}

impl RegistryFile {
    fn empty() -> Self {
        RegistryFile {
            updated_at: now_iso(),
            services: Vec::new(),
        }
    }
}

fn now_iso() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

/// Convenience builder used by microservice mains to self-register with a
/// dynamically allocated port.
pub fn register_service(
    name: &str,
    base_url: &str,
    health_path: &str,
    openapi_path: &str,
    description: &str,
    tags: &[&str],
) -> Result<()> {
    let store = RegistryStore::default();
    store.register(ServiceRegistration {
        name: name.to_string(),
        base_url: base_url.to_string(),
        health_path: health_path.to_string(),
        openapi_path: openapi_path.to_string(),
        description: description.to_string(),
        tags: tags.iter().map(|s| s.to_string()).collect(),
        pid: std::process::id().into(),
        started_at: now_iso(),
    })
}

/// Emit the registry as JSON (used by `bgustcli status`).
pub fn registry_to_json(store: &RegistryStore) -> Result<serde_json::Value> {
    let reg = store
        .read()
        .map_err(|e| anyhow!("registry unavailable: {e}"))?;
    Ok(json!({
        "updated_at": reg.updated_at,
        "encrypted": store.is_encrypted(),
        "services": reg.services,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_available_returns_preferred_when_free() {
        let port = bind_available(33000, 100);
        assert!(port >= 33000 && port < 33100);
    }

    #[test]
    fn plaintext_store_roundtrip() {
        let path = std::env::temp_dir().join(format!("bgust-reg-{}", uuid::Uuid::new_v4()));
        let store = RegistryStore::new(path.clone(), None);
        store
            .register(ServiceRegistration {
                name: "bgustflow".into(),
                base_url: "http://127.0.0.1:5005".into(),
                health_path: "/health".into(),
                openapi_path: "/api/openapi.json".into(),
                description: "flow engine".into(),
                tags: vec!["flow".into()],
                pid: Some(42),
                started_at: "0".into(),
            })
            .unwrap();
        let got = store.get("bgustflow").unwrap().unwrap();
        assert_eq!(got.base_url, "http://127.0.0.1:5005");
        fs::remove_file(&path).ok();
    }

    #[test]
    fn encrypted_store_roundtrip() {
        let dir = std::env::temp_dir().join(format!("bgust-reg-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let key_file = dir.join("master.key.enc");
        crate::secrets::init_master_key("test", &key_file).unwrap();
        let mgr = crate::secrets::SecretsManager::unlock("test", &key_file).unwrap();
        let path = dir.join("registry.enc");
        let store = RegistryStore::new(path.clone(), Some(mgr));
        store
            .register(ServiceRegistration {
                name: "bgustsimulator".into(),
                base_url: "http://127.0.0.1:8002".into(),
                health_path: "/health".into(),
                openapi_path: "/api/openapi.json".into(),
                description: "sim".into(),
                tags: vec!["sim".into()],
                pid: None,
                started_at: "0".into(),
            })
            .unwrap();
        let raw = fs::read(&path).unwrap();
        assert_eq!(raw.windows(6).any(|w| w == b"bgusts"), false);
        let got = store.get("bgustsimulator").unwrap().unwrap();
        assert_eq!(got.description, "sim");
        fs::remove_dir_all(&dir).ok();
    }
}
