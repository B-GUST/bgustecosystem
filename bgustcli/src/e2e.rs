use anyhow::Result;
use crate::{api, up};

pub async fn run() -> Result<()> {
    println!();
    println!("==================================================");
    println!("  bgustecosystem E2E demo (no heavy models)");
    println!("==================================================");

    // 1. Bring the stack up (infra + daemons) if nothing is running.
    if !crate::process::any_running() {
        println!("\n[1/7] Stack not running — starting it...");
        up::run().await?;
    } else {
        println!("\n[1/7] Stack already running — skipping `up`.");
    }

    // 2. Health of all registered connectors.
    println!("\n[2/7] Service health...");
    api::status().await?;

    // 3. Monte Carlo simulation.
    println!("\n[3/7] Monte Carlo simulation...");
    api::simulate(1000, 0.72, 0.002, 150).await?;

    // 4. Unsloth QLoRA manual autograd & Colibri MoE Stream.
    println!("\n[4/7] Low-resource QLoRA step & MoE Disk Streaming...");
    api::qlora(2, 16.0, 0.05).await?;
    api::moe_stream(8, 2).await?;

    // 5. Metacognitive Swarm Execution
    println!("\n[5/7] Metacognitive Agent Swarm execution...");
    api::swarm("august_heuristics", "e2e_task_001", Some("Refactor pipeline with zero-tolerance rules")).await?;

    // 6. bgustforge AI PaaS Control Plane & Inference
    println!("\n[6/7] bgustforge Control Plane & Paged/Radix Inference...");
    let _ = api::forge_inference("Hello B-GUST AI PaaS Engine").await;

    // 7. Final status.
    println!("\n[7/7] Final status...");
    api::status().await?;

    println!();
    println!("✔ E2E demo completed.");
    Ok(())
}
