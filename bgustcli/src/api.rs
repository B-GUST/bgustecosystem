use anyhow::{anyhow, Context, Result};
use bgust_common::registry::{RegistryStore, ServiceRegistration};
use serde_json::{Value, json};
use std::time::Duration;

fn store() -> RegistryStore {
    RegistryStore::default()
}

/// Resolve a service's base_url from the registry, falling back to a known
/// default port.
fn resolve(registry: &RegistryStore, name: &str, default_port: u16) -> String {
    registry
        .get(name)
        .ok()
        .flatten()
        .map(|svc| svc.base_url)
        .unwrap_or_else(|| format!("http://127.0.0.1:{default_port}"))
}

async fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

pub async fn status() -> Result<()> {
    let registry = store();
    let services = registry.list().unwrap_or_default();
    let client = http_client().await;

    println!("=== bgustecosystem status ===");
    if services.is_empty() {
        println!("  (no services registered — run `bgustcli up`)");
    }

    for svc in &services {
        print_service_health(&client, svc).await;
    }

    // Always show the standard set, even if some are not registered yet.
    let expected = [
        ("bgustalgorithms", 8088u16),
        ("bgustserver", 3000u16),
        ("bgustflow", 5005),
        ("bgustsimulator", 8002),
        ("bgustforge", 8080),
        ("bgustscraper", 5002),
    ];
    for (name, port) in expected {
        if services.iter().any(|s| s.name == name) {
            continue;
        }
        let svc = ServiceRegistration {
            name: name.to_string(),
            base_url: format!("http://127.0.0.1:{port}"),
            health_path: if name == "bgustsimulator" || name == "bgustscraper" {
                "/docs".to_string()
            } else if name == "bgustserver" {
                "/".to_string()
            } else {
                "/health".to_string()
            },
            openapi_path: "/api/openapi.json".to_string(),
            description: String::new(),
            tags: Vec::new(),
            pid: None,
            started_at: String::new(),
        };
        print_service_health(&client, &svc).await;
    }

    println!(
        "=== registry: {} (encrypted: {}) ===",
        registry.path().display(),
        registry.is_encrypted()
    );
    Ok(())
}

async fn print_service_health(client: &reqwest::Client, svc: &ServiceRegistration) {
    let health_path = if svc.health_path.is_empty() {
        "/"
    } else {
        &svc.health_path
    };
    let url = format!("{}{}", svc.base_url, health_path);
    let start = std::time::Instant::now();
    match client.get(&url).send().await {
        Ok(resp) => {
            let ms = start.elapsed().as_millis();
            let status = if resp.status().is_success() {
                "UP".to_string()
            } else {
                format!("HTTP {}", resp.status().as_u16())
            };
            println!("  ● {:<16} {:>6}   {} ({ms}ms)", svc.name, status, url);
        }
        Err(e) => {
            println!("  ○ {:<16}  DOWN   {}  ({e})", svc.name, url);
        }
    }
}

pub async fn simulate(
    iterations: usize,
    base_success_rate: f64,
    token_cost_per_doc: f64,
    num_docs: usize,
) -> Result<()> {
    let registry = store();
    let base = resolve(&registry, "bgustsimulator", 8002);
    let url = format!("{base}/api/v1/simulate");
    let client = http_client().await;

    let payload = json!({
        "iterations": iterations,
        "base_success_rate": base_success_rate,
        "token_cost_per_doc": token_cost_per_doc,
        "num_docs": num_docs,
    });

    println!("→ POST {url}");
    let resp = client
        .post(&url)
        .json(&payload)
        .send()
        .await
        .context("calling bgustsimulator (is it up? run `bgustcli up`)")?;
    let body: Value = resp
        .json()
        .await
        .unwrap_or_else(|_| Value::Null);
    println!("{}", serde_json::to_string_pretty(&body).unwrap_or_default());
    Ok(())
}

pub async fn flow(flow_id: &str, poll: bool) -> Result<()> {
    let registry = store();
    let base = resolve(&registry, "bgustflow", 5005);
    let create_url = format!("{base}/v1/threads");
    let client = http_client().await;

    let payload = json!({
        "flow_id": flow_id,
        "initial_context": {
            "client_id": "bugust",
            "project_id": "bertlegal",
            "domain": "legal",
        }
    });

    println!("→ POST {create_url}");
    let resp = client
        .post(&create_url)
        .json(&payload)
        .send()
        .await
        .context("calling bgustflow (is it up? run `bgustcli up`)")?;
    let status = resp.status().as_u16();
    let body: Value = resp
        .json()
        .await
        .unwrap_or_else(|_| Value::Null);
    println!("HTTP {status}");
    println!("{}", serde_json::to_string_pretty(&body).unwrap_or_default());

    if poll {
        let thread_id = body
            .get("execution_id")
            .or_else(|| body.get("thread_id"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("no execution id in response"))?;
        poll_execution(&client, &base, thread_id).await?;
    }
    Ok(())
}

async fn poll_execution(client: &reqwest::Client, base: &str, thread_id: &str) -> Result<()> {
    let url = format!("{base}/v1/threads/{thread_id}/state");
    println!("→ polling {url}");
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let resp = client.get(&url).send().await;
        let body: Value = match resp {
            Ok(r) => r.json().await.unwrap_or(Value::Null),
            Err(_) => continue,
        };
        println!("  {}", serde_json::to_string(&body).unwrap_or_default());
        if let Some(status) = body.get("status").and_then(|v| v.as_str()) {
            if status != "RUNNING" && status != "running" {
                println!("✔ execution finished with status: {status}");
                return Ok(());
            }
        }
    }
    anyhow::bail!("timed out polling execution {thread_id}")
}

pub async fn crawl(url: &str) -> Result<()> {
    let registry = store();
    let base = resolve(&registry, "bgustserver", 3000);
    let full_url = format!("{base}/crawl");
    let client = http_client().await;

    println!("→ POST {full_url}  url={url}");
    let resp = client
        .post(&full_url)
        .json(&json!({ "url": url }))
        .send()
        .await
        .context("calling bgustserver /crawl (needs Redpanda + bgustserver up)")?;
    let body: Value = resp
        .json()
        .await
        .unwrap_or_else(|_| Value::Null);
    println!("{}", serde_json::to_string_pretty(&body).unwrap_or_default());
    Ok(())
}

pub async fn algorithms(name: Option<&str>, run: bool, payload: Option<&str>) -> Result<()> {
    let registry = store();
    let base = resolve(&registry, "bgustalgorithms", 8088);
    let client = http_client().await;

    if let Some(algo_name) = name {
        if run {
            let url = format!("{base}/algorithms/{algo_name}/run");
            let json_payload: Value = if let Some(p) = payload {
                serde_json::from_str(p).context("Failed to parse input payload JSON")?
            } else {
                json!({ "params": {}, "data": {} })
            };
            println!("→ POST {url}");
            let resp = client
                .post(&url)
                .json(&json_payload)
                .send()
                .await
                .context("calling bgustalgorithms /run (is it up? run `bgustcli up`)")?;
            let body: Value = resp.json().await.unwrap_or_else(|_| Value::Null);
            println!("{}", serde_json::to_string_pretty(&body).unwrap_or_default());
        } else {
            let url = format!("{base}/algorithms/{algo_name}");
            println!("→ GET {url}");
            let resp = client
                .get(&url)
                .send()
                .await
                .context("calling bgustalgorithms (is it up? run `bgustcli up`)")?;
            let body: Value = resp.json().await.unwrap_or_else(|_| Value::Null);
            println!("{}", serde_json::to_string_pretty(&body).unwrap_or_default());
        }
    } else {
        let url = format!("{base}/algorithms");
        println!("→ GET {url}");
        let resp = client
            .get(&url)
            .send()
            .await
            .context("calling bgustalgorithms (is it up? run `bgustcli up`)")?;
        let body: Value = resp.json().await.unwrap_or_else(|_| Value::Null);
        println!("{}", serde_json::to_string_pretty(&body).unwrap_or_default());
    }

    Ok(())
}

pub async fn qlora(rank: usize, alpha: f64, lr: f64) -> Result<()> {
    println!("→ Running Unsloth-style QLoRA step (Rank={rank}, Alpha={alpha}, LR={lr})");
    let input = vec![vec![1.0, 0.5, 0.2, 0.1], vec![0.2, 0.8, 0.1, 0.4]];
    let base_weight = vec![
        vec![0.1, 0.2, 0.3, 0.4],
        vec![0.4, 0.3, 0.2, 0.1],
        vec![0.2, 0.2, 0.2, 0.2],
        vec![0.1, 0.1, 0.1, 0.1],
    ];
    let target = vec![vec![0.5, 0.5, 0.5, 0.5], vec![0.8, 0.8, 0.8, 0.8]];

    let mut adapter = bgustrainer::qlora_manual_autograd::QLoraAdapter::new(4, 4, rank, alpha);
    let (loss, duration_ms) = bgustrainer::qlora_manual_autograd::run_qlora_step(&input, &base_weight, &target, &mut adapter, lr)?;

    println!("✔ QLoRA step finished! Loss: {:.6}, Latency: {} ms", loss, duration_ms);
    Ok(())
}

pub async fn moe_stream(experts: usize, top_k: usize) -> Result<()> {
    println!("→ Running Colibri-style MoE Expert Disk-Streaming (Experts={experts}, Top-K={top_k})");
    let registry = store();
    let base = resolve(&registry, "bgustalgorithms", 8088);
    let client = http_client().await;

    let payload = json!({
        "params": {},
        "data": {
            "input_dim": 4,
            "num_experts": experts,
            "top_k": top_k,
            "gating_weights": (0..experts).map(|e| vec![0.1 * (e + 1) as f64; 4]).collect::<Vec<_>>(),
            "input_vector": vec![1.0, 2.0, 3.0, 4.0]
        }
    });

    let url = format!("{base}/algorithms/moe_expert_streamer/run");
    println!("→ POST {url}");
    let resp = client
        .post(&url)
        .json(&payload)
        .send()
        .await
        .context("calling bgustalgorithms /run moe_expert_streamer")?;
    let body: Value = resp.json().await.unwrap_or_else(|_| Value::Null);
    println!("{}", serde_json::to_string_pretty(&body).unwrap_or_default());
    Ok(())
}

pub async fn swarm(profile_name: &str, task_id: &str, prompt: Option<&str>) -> Result<()> {
    let registry = store();
    let swarm_url = resolve(&registry, "bgustswarm", 5006);
    let client = http_client().await;

    let res = client
        .post(format!("{}/v1/swarm/evaluate", swarm_url))
        .json(&json!({
            "profile_name": profile_name,
            "task_id": task_id,
            "prompt": prompt.unwrap_or("Default E2E prompt")
        }))
        .send()
        .await
        .context("Failed to invoke bgustswarm")?;

    if res.status().is_success() {
        let body: Value = res.json().await?;
        println!("  ✔ bgustswarm Metacognitive DAG execution score: {}", body["final_score"]);
        println!("    Critic Reflection Loop attempts: {}", body["critic_iterations"]);
    } else {
        println!("  ✖ bgustswarm returned status {}", res.status());
    }
    Ok(())
}

pub async fn forge_inference(prompt: &str) -> Result<()> {
    let registry = store();
    let forge_url = resolve(&registry, "bgustforge", 8081);
    let client = http_client().await;

    let res = client
        .post(format!("{}/v1/inference/chat", forge_url))
        .json(&json!({ "prompt": prompt }))
        .send()
        .await
        .context("Failed to connect to bgustforge inference")?;

    if res.status().is_success() {
        let body: Value = res.json().await?;
        println!("  ✔ bgustforge Paged/Radix Inference response: {}", body["response"]);
        println!("    Paged KV free blocks: {}", body["paged_kv"]["free_blocks"]);
    } else {
        println!("  ✖ bgustforge inference returned status {}", res.status());
    }
    Ok(())
}
