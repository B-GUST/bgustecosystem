use anyhow::{anyhow, Context, Result};
use clap::Subcommand;
use rpassword::prompt_password;
use std::path::{Path, PathBuf};

use bgust_common::secrets::{SecretsManager, default_key_file, init_master_key};

#[derive(Subcommand, Debug)]
pub enum SecretsCommand {
    /// Create the encrypted master key (prompts for a passphrase)
    Init,
    /// Unlock the master key and print the session hex key for export
    Unlock,
    /// Encrypt a file (e.g. .env, registry) with the session master key
    Encrypt {
        /// File to encrypt in place (original content replaced by ciphertext)
        file: PathBuf,
    },
    /// Decrypt a file produced by `encrypt`, writing a sibling `.plain` file
    Decrypt {
        /// Encrypted file
        file: PathBuf,
    },
}

pub fn run(action: SecretsCommand) -> Result<()> {
    match action {
        SecretsCommand::Init => init(),
        SecretsCommand::Unlock => unlock(),
        SecretsCommand::Encrypt { file } => encrypt_file(&file),
        SecretsCommand::Decrypt { file } => decrypt_file(&file),
    }
}

fn init() -> Result<()> {
    let key_file = default_key_file();
    if key_file.exists() {
        anyhow::bail!(
            "master key already exists at {} — remove it to re-initialize",
            key_file.display()
        );
    }
    let passphrase = prompt_password("New passphrase (master key): ")?;
    if passphrase.is_empty() {
        anyhow::bail!("passphrase cannot be empty");
    }
    let confirm = prompt_password("Confirm passphrase: ")?;
    if passphrase != confirm {
        anyhow::bail!("passphrases do not match");
    }
    init_master_key(&passphrase, &key_file)?;
    println!("✔ master key created at {}", key_file.display());
    println!("  next: `bgustcli secrets unlock` to start a session");
    Ok(())
}

fn unlock() -> Result<()> {
    let key_file = default_key_file();
    let passphrase = prompt_password("Passphrase: ")?;
    let mgr = SecretsManager::unlock(&passphrase, &key_file)?;

    // Prove the key works by round-tripping a probe payload.
    let probe = mgr.encrypt_blob(b"bgust-probe")?;
    let back = mgr.decrypt_blob(&probe)?;
    if back != b"bgust-probe" {
        anyhow::bail!("session key verification failed");
    }

    println!(
        "✔ session unlocked. Export for children:\n  export BGUST_MASTER_KEY={}",
        mgr.export_key_hex()
    );
    Ok(())
}

fn encrypt_file(file: &Path) -> Result<()> {
    let mgr = manager_from_session()?;
    let data = std::fs::read(file).with_context(|| format!("reading {}", file.display()))?;
    mgr.encrypt_file(file, &data)?;
    println!("✔ encrypted {}", file.display());
    Ok(())
}

fn decrypt_file(file: &Path) -> Result<()> {
    let mgr = manager_from_session()?;
    let plain = mgr.decrypt_file(file)?;
    let out_path = file.with_extension("plain");
    std::fs::write(&out_path, &plain)?;
    println!("✔ decrypted {} -> {}", file.display(), out_path.display());
    Ok(())
}

fn manager_from_session() -> Result<SecretsManager> {
    match SecretsManager::from_env() {
        Some(Ok(mgr)) => Ok(mgr),
        Some(Err(e)) => Err(anyhow!("invalid session key: {e}")),
        None => {
            let passphrase = prompt_password("Session passphrase (BGUST_MASTER_KEY not set): ")?;
            SecretsManager::unlock(&passphrase, &default_key_file())
        }
    }
}
