use anyhow::{anyhow, Context, Result};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command;

pub const PID_FILE: &str = ".bgust-pids";
pub const LOG_DIR: &str = "logs";

#[derive(Debug, Clone)]
pub struct DaemonSpec {
    pub name: &'static str,
    pub bin: &'static str,
    pub args: &'static [&'static str],
    pub env: Vec<(&'static str, String)>,
}

/// Spawn a daemon detached from the terminal, persisting its PID and piping
/// stdout/stderr into `logs/<name>.log`.
pub async fn spawn_daemon(spec: &DaemonSpec) -> Result<u32> {
    std::fs::create_dir_all(LOG_DIR).context("creating logs dir")?;
    let log_path = PathBuf::from(LOG_DIR).join(format!("{}.log", spec.name));

    let mut cmd = Command::new(spec.bin);
    cmd.args(spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(std::fs::File::create(&log_path)?))
        .stderr(Stdio::from(std::fs::File::create(format!("{}.err.log", log_path.display()))?))
        .env("RUST_LOG", "info");

    for (k, v) in &spec.env {
        cmd.env(k, v);
    }

    let child = cmd.spawn().with_context(|| {
        format!(
            "failed to spawn {} (run `cargo build --workspace` first?)",
            spec.name
        )
    })?;
    let pid = child.id().ok_or_else(|| anyhow!("no pid for {}", spec.name))?;
    append_pid(pid)?;
    Ok(pid)
}

fn append_pid(pid: u32) -> Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(PID_FILE)?;
    writeln!(file, "{pid}")?;
    Ok(())
}

/// Kill every PID recorded in the PID file (best-effort) and remove the file.
pub async fn stop_all() -> Result<()> {
    let pids = read_pids()?;
    for pid in pids {
        if pid == std::process::id() {
            continue;
        }
        let _ = Command::new("kill").arg(pid.to_string()).output().await;
    }
    if std::path::Path::new(PID_FILE).exists() {
        std::fs::remove_file(PID_FILE)?;
    }
    Ok(())
}

pub fn read_pids() -> Result<Vec<u32>> {
    let content = match std::fs::read_to_string(PID_FILE) {
        Ok(c) => c,
        Err(_) => return Ok(Vec::new()),
    };
    Ok(content
        .lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .collect())
}

/// Whether any daemons recorded in the PID file are still alive.
pub fn any_running() -> bool {
    read_pids()
        .map(|pids| {
            pids.into_iter().any(|pid| {
                std::path::Path::new(&format!("/proc/{pid}")).exists()
            })
        })
        .unwrap_or(false)
}

/// The hex session key, if the caller holds one (set on the child env).
pub fn session_key_hex() -> Option<String> {
    std::env::var("BGUST_MASTER_KEY").ok()
}
