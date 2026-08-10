mod api;
mod e2e;
mod process;
mod secrets;
mod up;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "bgustcli",
    version,
    about = "Orchestrate the bgustecosystem microservices",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Lift infrastructure + microservices with dynamic ports and an encrypted registry
    Up {
        /// Interactively select microservices to launch
        #[arg(short, long)]
        interactive: bool,
    },
    /// Show registered services and their health
    Status,
    /// Run a Monte Carlo simulation against bgustsimulator
    Simulate {
        /// Number of Monte Carlo iterations
        #[arg(long, default_value_t = 1000)]
        iterations: usize,
        /// Base success rate (0..1)
        #[arg(long, default_value_t = 0.72)]
        success_rate: f64,
        /// Token cost per document
        #[arg(long, default_value_t = 0.002)]
        token_cost: f64,
        /// Number of documents to process
        #[arg(long, default_value_t = 150)]
        num_docs: usize,
    },
    /// Execute the default legal pipeline on bgustflow
    Flow {
        /// Flow id to run (defaults to legal_processing_pipeline)
        #[arg(long, default_value = "legal_processing_pipeline")]
        flow_id: String,
        /// Poll the execution state until completion
        #[arg(long)]
        poll: bool,
    },
    /// Queue a crawl task through bgustserver (Redpanda)
    Crawl { url: String },
    /// Run the full no-heavy-models demo (status -> simulate -> flow -> status)
    E2e,
    /// Manage or execute algorithms in bgustalgorithms
    Algorithms {
        /// Algorithm name to inspect or run (e.g. bfs, pagerank, cosine_similarity, nash_equilibrium)
        #[arg(long)]
        name: Option<String>,
        /// Execute the algorithm with input payload
        #[arg(long)]
        run: bool,
        /// JSON payload string for execution
        #[arg(long)]
        payload: Option<String>,
    },
    /// Run Unsloth-style QLoRA step with manual autograd
    Qlora {
        #[arg(long, default_value_t = 2)]
        rank: usize,
        #[arg(long, default_value_t = 16.0)]
        alpha: f64,
        #[arg(long, default_value_t = 0.05)]
        lr: f64,
    },
    /// Run Colibri-style MoE Expert Disk-Streaming
    MoeStream {
        #[arg(long, default_value_t = 8)]
        experts: usize,
        #[arg(long, default_value_t = 2)]
        top_k: usize,
    },
    /// Run Metacognitive Swarm task execution
    Swarm {
        #[arg(long, default_value = "august_heuristics")]
        profile: String,
        #[arg(long, default_value = "task_001")]
        task_id: String,
        #[arg(long)]
        problem: Option<String>,
    },
    /// Run bgustforge inference chat prompt
    ForgeInference {
        #[arg(long, default_value = "Explicar la arquitectura de bgustforge")]
        prompt: String,
    },
    /// Stop all daemons started by `bgustcli up`
    Stop,
    /// Manage the session master key and encrypted files
    Secrets {
        #[command(subcommand)]
        action: secrets::SecretsCommand,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Up { interactive } => {
            if interactive {
                up::run_interactive().await
            } else {
                up::run().await
            }
        }
        Command::Status => api::status().await,
        Command::Algorithms { name, run, payload } => api::algorithms(name.as_deref(), run, payload.as_deref()).await,
        Command::Qlora { rank, alpha, lr } => api::qlora(rank, alpha, lr).await,
        Command::MoeStream { experts, top_k } => api::moe_stream(experts, top_k).await,
        Command::Swarm { profile, task_id, problem } => api::swarm(&profile, &task_id, problem.as_deref()).await,
        Command::ForgeInference { prompt } => api::forge_inference(&prompt).await,
        Command::Simulate {
            iterations,
            success_rate,
            token_cost,
            num_docs,
        } => api::simulate(iterations, success_rate, token_cost, num_docs).await,
        Command::Flow { flow_id, poll } => api::flow(&flow_id, poll).await,
        Command::Crawl { url } => api::crawl(&url).await,
        Command::E2e => e2e::run().await,
        Command::Stop => process::stop_all().await,
        Command::Secrets { action } => secrets::run(action),
    }
}
