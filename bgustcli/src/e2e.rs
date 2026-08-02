use anyhow::Result;
use crate::{api, up};

pub async fn run() -> Result<()> {
    println!();
    println!("==================================================");
    println!("  bgustecosystem E2E demo (no heavy models)");
    println!("==================================================");

    // 1. Bring the stack up (infra + daemons) if nothing is running.
    if !crate::process::any_running() {
        println!("\n[1/5] Stack not running — starting it...");
        up::run().await?;
    } else {
        println!("\n[1/5] Stack already running — skipping `up`.");
    }

    // 2. Health of all registered connectors.
    println!("\n[2/5] Service health...");
    api::status().await?;

    // 3. Monte Carlo simulation.
    println!("\n[3/6] Monte Carlo simulation...");
    api::simulate(1000, 0.72, 0.002, 150).await?;

    // 4. Unsloth QLoRA manual autograd & Colibri MoE Stream.
    println!("\n[4/6] Low-resource QLoRA step & MoE Disk Streaming...");
    api::qlora(2, 16.0, 0.05).await?;
    api::moe_stream(8, 2).await?;

    // 5. Legal pipeline flow (ForgeModelNode is simulated, no heavy model).
    println!("\n[5/6] Legal processing pipeline...");
    api::flow("legal_processing_pipeline", true).await?;

    // 6. Final status.
    println!("\n[6/6] Final status...");
    api::status().await?;

    println!();
    println!("✔ E2E demo completed.");
    Ok(())
}
