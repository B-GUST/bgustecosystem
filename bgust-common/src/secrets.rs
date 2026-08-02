//! Secret material handling: master key management and file encryption.
//!
//! Modeled after SSH key handling: a 32-byte master key is stored at rest
//! encrypted with a passphrase (Argon2id -> AES-256-GCM). A long-running
//! process (e.g. the `bgustcli` session) unlocks the key once and keeps it
//! only in memory, mirroring `ssh-agent` semantics. Child services receive the
//! key through an environment variable and never write it to disk in the clear.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use anyhow::{anyhow, Context, Result};
use argon2::password_hash::rand_core::RngCore;
use argon2::password_hash::SaltString;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use rand::rngs::OsRng;
use std::fs;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

const MAGIC: &[u8; 5] = b"BGST1";
const MASTER_KEY_LEN: usize = 32;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const ARGON_M_COST: u32 = 19456;
const ARGON_T_COST: u32 = 2;
const ARGON_P_COST: u32 = 1;

/// In-memory holder for the unlocked master key. Zeroizes on drop.
#[derive(Clone)]
pub struct SecretsManager {
    key: Zeroizing<Vec<u8>>,
}

impl std::fmt::Debug for SecretsManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretsManager { key: [REDACTED] }")
    }
}

impl SecretsManager {
    /// Unlock the master key from an already-derived byte string (session handoff).
    pub fn from_bytes(key: &[u8]) -> Result<Self> {
        if key.len() != MASTER_KEY_LEN {
            return Err(anyhow!(
                "master key must be {MASTER_KEY_LEN} bytes, got {}",
                key.len()
            ));
        }
        Ok(Self {
            key: Zeroizing::new(key.to_vec()),
        })
    }

    /// Derive the master key from a passphrase (Argon2id), validating it against
    /// the stored `master.key.enc` if present.
    pub fn unlock(passphrase: &str, key_file: &Path) -> Result<Self> {
        let master = if key_file.exists() {
            derive_master_key(passphrase, key_file)?
        } else {
            anyhow::bail!(
                "master key file {} not found; run `bgustcli secrets init` first",
                key_file.display()
            );
        };
        Ok(Self {
            key: Zeroizing::new(master),
        })
    }

    /// Whether a key is available to this process through the environment
    /// (set by the `bgustcli` session on spawn).
    pub fn from_env() -> Option<Result<Self>> {
        match std::env::var("BGUST_MASTER_KEY") {
            Ok(hex) => {
                let raw = hex_to_bytes(&hex)?;
                Some(Self::from_bytes(&raw))
            }
            Err(_) => None,
        }
    }

    pub fn encrypt_file(&self, path: &Path, data: &[u8]) -> Result<()> {
        let ct = encrypt_with_key(&self.key, data)?;
        write_encrypted_file(path, &ct)?;
        Ok(())
    }

    pub fn decrypt_file(&self, path: &Path) -> Result<Vec<u8>> {
        let blob = read_encrypted_blob(path)?;
        decrypt_with_key(&self.key, &blob)
    }

    pub fn encrypt_str(&self, data: &str) -> Result<String> {
        let ct = encrypt_with_key(&self.key, data.as_bytes())?;
        Ok(B64.encode(ct))
    }

    pub fn decrypt_str(&self, b64: &str) -> Result<String> {
        let blob = B64
            .decode(b64.trim())
            .context("invalid base64 ciphertext")?;
        let pt = decrypt_with_key(&self.key, &blob)?;
        String::from_utf8(pt).context("decrypted payload is not valid UTF-8")
    }

    /// Decrypt a raw nonce||ciphertext blob (no file header).
    pub fn decrypt_blob(&self, blob: &[u8]) -> Result<Vec<u8>> {
        decrypt_with_key(&self.key, blob)
    }

    /// Encrypt a payload into a raw nonce||ciphertext blob (no file header).
    pub fn encrypt_blob(&self, data: &[u8]) -> Result<Vec<u8>> {
        encrypt_with_key(&self.key, data)
    }

    /// Export the session key as hex (used by `bgustcli secrets unlock` to
    /// hand the key to spawned child processes).
    pub fn export_key_hex(&self) -> String {
        bytes_to_hex(&self.key)
    }
}

/// Generate a fresh master key and persist it encrypted with `passphrase`.
pub fn init_master_key(passphrase: &str, key_file: &Path) -> Result<()> {
    if key_file.exists() {
        anyhow::bail!("master key file {} already exists", key_file.display());
    }
    if let Some(dir) = key_file.parent() {
        fs::create_dir_all(dir).ok();
    }
    let mut master = Zeroizing::new(vec![0u8; MASTER_KEY_LEN]);
    OsRng.fill_bytes(&mut master);

    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    let mut derived = [0u8; MASTER_KEY_LEN];
    hash_passphrase(passphrase, &salt, &mut derived)?;

    let nonce = random_nonce();
    let cipher = Aes256Gcm::new_from_slice(&derived)
        .map_err(|e| anyhow!("invalid derived key: {e}"))?;
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), master.as_slice())
        .map_err(|e| anyhow!("encrypt failed: {e}"))?;

    let mut blob = Vec::with_capacity(16 + MASTER_KEY_LEN + ct.len());
    blob.extend_from_slice(MAGIC);
    blob.push(1u8);
    blob.extend_from_slice(&salt);
    blob.extend_from_slice(&m_cost_bytes());
    blob.extend_from_slice(&t_cost_bytes());
    blob.push(ARGON_P_COST as u8);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ct);

    write_private(key_file, &blob)?;
    Ok(())
}

/// Validate a passphrase against `key_file`, returning the master key bytes.
fn derive_master_key(passphrase: &str, key_file: &Path) -> Result<Vec<u8>> {
    let blob = fs::read(key_file)
        .with_context(|| format!("cannot read master key file {}", key_file.display()))?;
    if blob.len() < 8 || &blob[0..5] != MAGIC {
        return Err(anyhow!("not a bgust master key file: {}", key_file.display()));
    }
    let mut offset = 6usize;
    let salt: &[u8] = &blob[offset..offset + SALT_LEN];
    offset += SALT_LEN;
    let m_cost = u32::from_le_bytes(blob[offset..offset + 4].try_into().unwrap());
    offset += 4;
    let t_cost = u32::from_le_bytes(blob[offset..offset + 4].try_into().unwrap());
    offset += 4;
    let p_cost = blob[offset] as u32;
    offset += 1;
    let nonce: &[u8] = &blob[offset..offset + NONCE_LEN];
    offset += NONCE_LEN;
    let ct = &blob[offset..];

    let mut derived = [0u8; MASTER_KEY_LEN];
    let params = argon2::Params::new(m_cost, t_cost, p_cost, Some(MASTER_KEY_LEN))
        .map_err(|e| anyhow!("invalid argon2 params: {e}"))?;
    let argon = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    argon
        .hash_password_into(passphrase.as_bytes(), salt, &mut derived)
        .map_err(|e| anyhow!("argon2 failed: {e}"))?;

    let cipher = Aes256Gcm::new_from_slice(&derived)
        .map_err(|e| anyhow!("invalid derived key: {e}"))?;
    cipher
        .decrypt(Nonce::from_slice(nonce), ct)
        .map_err(|_| anyhow!("invalid passphrase for master key file"))
}

fn hash_passphrase(passphrase: &str, salt: &[u8], out: &mut [u8; MASTER_KEY_LEN]) -> Result<()> {
    let params = argon2::Params::new(ARGON_M_COST, ARGON_T_COST, ARGON_P_COST, Some(MASTER_KEY_LEN))
        .map_err(|e| anyhow!("invalid argon2 params: {e}"))?;
    let argon = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    argon
        .hash_password_into(passphrase.as_bytes(), salt, out)
        .map_err(|e| anyhow!("argon2 failed: {e}"))
}

fn encrypt_with_key(key: &[u8], data: &[u8]) -> Result<Vec<u8>> {
    let nonce = random_nonce();
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| anyhow!("invalid key: {e}"))?;
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), data)
        .map_err(|e| anyhow!("encrypt failed: {e}"))?;
    let mut blob = Vec::with_capacity(ct.len() + NONCE_LEN);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ct);
    Ok(blob)
}

fn decrypt_with_key(key: &[u8], blob: &[u8]) -> Result<Vec<u8>> {
    if blob.len() <= NONCE_LEN {
        return Err(anyhow!("ciphertext too short"));
    }
    let (nonce, ct) = blob.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| anyhow!("invalid key: {e}"))?;
    cipher
        .decrypt(Nonce::from_slice(nonce), ct)
        .map_err(|e| anyhow!("decrypt failed (wrong key?): {e}"))
}

/// Persist a generic encrypted blob: nonce || ciphertext.
fn write_encrypted_file(path: &Path, blob: &[u8]) -> Result<()> {
    let mut out = Vec::with_capacity(blob.len() + 6);
    out.extend_from_slice(MAGIC);
    out.push(0u8);
    out.extend_from_slice(blob);
    write_private(path, &out)?;
    Ok(())
}

/// Read a generic encrypted file produced by `write_encrypted_file`.
pub fn read_encrypted_blob(path: &Path) -> Result<Vec<u8>> {
    let raw = fs::read(path)
        .with_context(|| format!("cannot read {}", path.display()))?;
    if raw.len() < 6 || &raw[0..5] != MAGIC || raw[5] != 0u8 {
        return Err(anyhow!("{} is not a bgust encrypted file", path.display()));
    }
    Ok(raw[6..].to_vec())
}

fn write_private(path: &Path, data: &[u8]) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, data)?;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(0o600);
    fs::set_permissions(path, perms)?;
    Ok(())
}

fn random_nonce() -> [u8; NONCE_LEN] {
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce);
    nonce
}

fn m_cost_bytes() -> [u8; 4] {
    ARGON_M_COST.to_le_bytes()
}

fn t_cost_bytes() -> [u8; 4] {
    ARGON_T_COST.to_le_bytes()
}

/// Encode bytes as hex (used for the session handoff env var).
pub fn bytes_to_hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hex_to_bytes(hex: &str) -> Option<Vec<u8>> {
    let hex = hex.trim();
    if hex.len() % 2 != 0 {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect()
}

/// Validate a passphrase and produce an Argon2id PHC hash for storing key
/// fingerprints alongside the encrypted key file.
pub fn hash_passphrase_phc(passphrase: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::default();
    argon
        .hash_password(passphrase.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| anyhow!("argon2 failed: {e}"))
}

pub fn verify_passphrase_phc(passphrase: &str, phc: &str) -> Result<bool> {
    let parsed = PasswordHash::new(phc).map_err(|e| anyhow!("invalid phc: {e}"))?;
    Ok(Argon2::default()
        .verify_password(passphrase.as_bytes(), &parsed)
        .is_ok())
}

/// Default path for the encrypted master key (`.bgust/secrets/master.key.enc`).
pub fn default_key_file() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".bgust/secrets/master.key.enc")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_encrypt_decrypt_file() {
        let dir = std::env::temp_dir().join(format!("bgust-secrets-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let key_file = dir.join("master.key.enc");
        init_master_key("test-pass", &key_file).unwrap();

        let mgr = SecretsManager::unlock("test-pass", &key_file).unwrap();
        let target = dir.join("registry.enc");
        let payload = b"{\"services\":[]}";
        mgr.encrypt_file(&target, payload).unwrap();

        let raw = fs::read(&target).unwrap();
        assert!(raw.windows(payload.len()).any(|w| w == payload) == false);

        let dec = mgr.decrypt_file(&target).unwrap();
        assert_eq!(dec, payload);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn wrong_passphrase_rejected() {
        let dir = std::env::temp_dir().join(format!("bgust-secrets-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let key_file = dir.join("master.key.enc");
        init_master_key("good", &key_file).unwrap();
        assert!(SecretsManager::unlock("bad", &key_file).is_err());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn env_hex_roundtrip() {
        let mut key = [0u8; MASTER_KEY_LEN];
        OsRng.fill_bytes(&mut key);
        let hex = bytes_to_hex(&key);
        let decoded = hex_to_bytes(&hex).unwrap();
        assert_eq!(decoded, key);
    }
}
