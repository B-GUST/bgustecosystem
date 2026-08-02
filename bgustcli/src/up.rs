use anyhow::{Context, Result};
use tokio::process::Command;

use crate::process::{DaemonSpec, any_running, spawn_daemon, stop_all};

/// Start docker infra + microservice daemons with dynamic ports and the
/// encrypted registry (using the session master key when unlocked).
pub async fn run() -> Result<()> {
    // 1. Stop any stale daemons we manage.
    if any_running() {
        println!("[up] stale daemons detected — stopping them first");
        stop_all().await?;
    }

    // 2. Docker infra (redpanda, surrealdb, minio, mlflow). Best-effort: a
    // prior run may already have the containers up, so a name conflict is not
    // fatal — the daemons still start and can run in memory-only mode.
    println!("[up] ensuring docker infra...");
    let compose_v2 = Command::new("docker")
        .args(["compose", "version"])
        .output()
        .await
        .is_ok();
    let compose_status = if compose_v2 {
        Command::new("docker")
            .args(["compose", "up", "-d"])
            .status()
            .await
            .context("docker compose up failed — is Docker running?")?
    } else {
        Command::new("docker-compose")
            .args(["up", "-d"])
            .status()
            .await
            .context("docker-compose up failed — is Docker running?")?
    };
    if !compose_status.success() {
        eprintln!(
            "[up] warning: docker compose did not start cleanly (containers may already exist). Continuing..."
        );
    } else {
        println!("[up] docker infra is up");
    }

    // 3. Session master key (in-memory) for encrypted registry writes.
    let key_hex = crate::process::session_key_hex();
    match &key_hex {
        Some(_) => println!("[up] using unlocked session master key (encrypted registry)"),
        None => println!(
            "[up] no session key set — registry will be plaintext. Run `bgustcli secrets unlock` first."
        ),
    }
    let env: Vec<(&'static str, String)> = key_hex
        .as_ref()
        .map(|h| vec![("BGUST_MASTER_KEY", h.clone())])
        .unwrap_or_default();

    // 4. Spawn daemons. Order matters: services that others depend on first.
    let daemons = vec![
        DaemonSpec {
            name: "bgustalgorithms",
            bin: "./target/debug/bgustalgorithms",
            args: &[],
            env: env.clone(),
        },
        DaemonSpec {
            name: "bgustsimulator",
            bin: "./target/debug/bgustsimulator",
            args: &[],
            env: env.clone(),
        },
        DaemonSpec {
            name: "bgustserver",
            bin: "./target/debug/bgustserver",
            args: &[],
            env: env.clone(),
        },
        DaemonSpec {
            name: "bgustflow",
            bin: "./target/debug/bgustflow",
            args: &[],
            env: env.clone(),
        },
        DaemonSpec {
            name: "bgustforge",
            bin: "./target/debug/bgustforge",
            args: &[],
            env: env.clone(),
        },
        DaemonSpec {
            name: "bgustscraper",
            bin: "./target/debug/bgustscraper",
            args: &["--daemon"],
            env: env.clone(),
        },
    ];

    for spec in &daemons {
        match spawn_daemon(spec).await {
            Ok(pid) => println!("  ✔ {} started (pid {pid})", spec.name),
            Err(e) => eprintln!("  ✘ {} failed: {e}", spec.name),
        }
    }

    // 5. Brief wait so services register before returning.
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    println!("[up] done. Run `bgustcli status` to verify.");
    Ok(())
}
