use anyhow::{Context, Result};
use tokio::process::Command;

use crate::process::{DaemonSpec, any_running, spawn_daemon, stop_all};

/// Start docker infra + microservice daemons with dynamic ports and the
/// encrypted registry (using the session master key when unlocked).
pub async fn run_interactive() -> Result<()> {
    use dialoguer::{theme::ColorfulTheme, MultiSelect};

    let all_names = vec![
        "bgustalgorithms",
        "bgustsimulator",
        "bgustserver",
        "bgustflow",
        "bgustforge",
        "bgustswarm",
        "bgustscraper",
        "bgustui",
    ];

    println!("🤖 Selecciona los microservicios que deseas levantar:");
    let defaults = vec![true, true, true, true, true, true, true, true];
    let selections = MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt("Presiona ESPACIO para seleccionar/deseleccionar y ENTER para confirmar")
        .items(&all_names)
        .defaults(&defaults)
        .interact()?;

    let chosen: Vec<String> = selections.into_iter().map(|i| all_names[i].to_string()).collect();
    run_selective(chosen).await
}

pub async fn run() -> Result<()> {
    run_selective(vec![
        "bgustalgorithms".to_string(),
        "bgustsimulator".to_string(),
        "bgustserver".to_string(),
        "bgustflow".to_string(),
        "bgustforge".to_string(),
        "bgustswarm".to_string(),
        "bgustscraper".to_string(),
        "bgustui".to_string(),
    ]).await
}

pub async fn run_selective(services: Vec<String>) -> Result<()> {
    if any_running() {
        println!("[up] stale daemons detected — stopping them first");
        stop_all().await?;
    }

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

    let all_daemons = vec![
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
            name: "bgustswarm",
            bin: "./target/debug/bgustswarm",
            args: &[],
            env: env.clone(),
        },
        DaemonSpec {
            name: "bgustscraper",
            bin: "./target/debug/bgustscraper",
            args: &["--daemon"],
            env: env.clone(),
        },
        DaemonSpec {
            name: "bgustui",
            bin: "./target/debug/bgustui",
            args: &[],
            env: env.clone(),
        },
    ];

    let daemons_to_start: Vec<_> = all_daemons
        .into_iter()
        .filter(|d| services.contains(&d.name.to_string()))
        .collect();

    for spec in &daemons_to_start {
        match spawn_daemon(spec).await {
            Ok(pid) => println!("  ✔ {} started (pid {pid})", spec.name),
            Err(e) => eprintln!("  ✘ {} failed: {e}", spec.name),
        }
    }

    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    println!("[up] done. Run `bgustcli status` to verify.");
    Ok(())
}
