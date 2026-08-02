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
    println!("\n[3/5] Monte Carlo simulation...");
    api::simulate(1000, 0.72, 0.002, 150).await?;

    // 4. Legal pipeline flow (ForgeModelNode is simulated, no heavy model).
    println!("\n[4/5] Legal processing pipeline...");
    api::flow("legal_processing_pipeline", true).await?;

    // 5. Final status.
    println!("\n[5/5] Final status...");
    api::status().await?;

    println!();
    println!("✔ E2E demo completed.");
    Ok(())
}
