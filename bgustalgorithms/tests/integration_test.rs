use bgustalgorithms::algorithms::AlgorithmCatalog;
use bgustalgorithms::traits::AlgorithmInput;
use serde_json::json;
use std::collections::HashMap;

#[test]
fn test_bfs_algorithm() {
    let catalog = AlgorithmCatalog::new();
    let algo = catalog.get("bfs").expect("BFS algorithm must be registered");

    let mut edges = HashMap::new();
    edges.insert("A".to_string(), vec!["B".to_string(), "C".to_string()]);
    edges.insert("B".to_string(), vec!["D".to_string()]);

    let input = AlgorithmInput {
        params: HashMap::new(),
        data: json!({
            "start": "A",
            "target": "D",
            "edges": edges
        }),
    };

    let output = algo.run(input).expect("BFS run failed");
    assert!(output.success);
    let shortest_path: Option<Vec<String>> = serde_json::from_value(output.result["shortest_path"].clone()).unwrap();
    assert_eq!(shortest_path, Some(vec!["A".to_string(), "B".to_string(), "D".to_string()]));
}

#[test]
fn test_linear_regression() {
    let catalog = AlgorithmCatalog::new();
    let algo = catalog.get("linear_regression").expect("linear_regression must be registered");

    let input = AlgorithmInput {
        params: HashMap::new(),
        data: json!({
            "x": vec![1.0, 2.0, 3.0, 4.0, 5.0],
            "y": vec![2.0, 4.0, 6.0, 8.0, 10.0],
            "learning_rate": 0.05,
            "epochs": 500
        }),
    };

    let output = algo.run(input).expect("Linear regression run failed");
    assert!(output.success);
    assert!(output.result["r2_score"].as_f64().unwrap() > 0.95);
}

#[test]
fn test_cosine_similarity() {
    let catalog = AlgorithmCatalog::new();
    let algo = catalog.get("cosine_similarity").expect("cosine_similarity must be registered");

    let input = AlgorithmInput {
        params: HashMap::new(),
        data: json!({
            "vector_a": vec![1.0, 0.0, 1.0],
            "vector_b": vec![1.0, 0.0, 1.0]
        }),
    };

    let output = algo.run(input).expect("Cosine similarity run failed");
    assert!(output.success);
    assert!((output.result["similarity"].as_f64().unwrap() - 1.0).abs() < 1e-5);
}

#[test]
fn test_sentiment_lexicon() {
    let catalog = AlgorithmCatalog::new();
    let algo = catalog.get("sentiment_lexicon").expect("sentiment_lexicon must be registered");

    let input = AlgorithmInput {
        params: HashMap::new(),
        data: json!({
            "text": "Este proyecto fue un exito excelente y muy bueno"
        }),
    };

    let output = algo.run(input).expect("Sentiment lexicon run failed");
    assert!(output.success);
    assert_eq!(output.result["sentiment"], "Positivo");
}

#[test]
fn test_nash_equilibrium() {
    let catalog = AlgorithmCatalog::new();
    let algo = catalog.get("nash_equilibrium").expect("nash_equilibrium must be registered");

    let input = AlgorithmInput {
        params: HashMap::new(),
        data: json!({
            "matrix": {
                "row_payoffs": vec![vec![1.0, -1.0], vec![-1.0, 1.0]],
                "col_payoffs": vec![vec![-1.0, 1.0], vec![1.0, -1.0]]
            },
            "max_iterations": 200
        }),
    };

    let output = algo.run(input).expect("Nash equilibrium run failed");
    assert!(output.success);
}

#[test]
fn test_monte_carlo_risk() {
    let catalog = AlgorithmCatalog::new();
    let algo = catalog.get("monte_carlo_risk").expect("monte_carlo_risk must be registered");

    let input = AlgorithmInput {
        params: HashMap::new(),
        data: json!({
            "iterations": 100,
            "base_success_rate": 0.8,
            "token_cost_per_doc": 0.01,
            "num_docs": 10
        }),
    };

    let output = algo.run(input).expect("Monte Carlo risk run failed");
    assert!(output.success);
}

#[test]
fn test_moe_expert_streamer() {
    let catalog = AlgorithmCatalog::new();
    let algo = catalog.get("moe_expert_streamer").expect("moe_expert_streamer must be registered");

    let input = AlgorithmInput {
        params: HashMap::new(),
        data: json!({
            "input_dim": 4,
            "num_experts": 8,
            "top_k": 2,
            "gating_weights": vec![
                vec![0.1, 0.2, 0.3, 0.4],
                vec![0.4, 0.3, 0.2, 0.1],
                vec![0.5, 0.1, 0.1, 0.1],
                vec![0.1, 0.5, 0.1, 0.1],
                vec![0.1, 0.1, 0.5, 0.1],
                vec![0.1, 0.1, 0.1, 0.5],
                vec![0.2, 0.2, 0.2, 0.2],
                vec![0.3, 0.3, 0.1, 0.1]
            ],
            "input_vector": vec![1.0, 2.0, 3.0, 4.0]
        }),
    };

    let output = algo.run(input).expect("MoE expert streamer run failed");
    assert!(output.success);
    let top_k_indices: Vec<usize> = serde_json::from_value(output.result["top_k_indices"].clone()).unwrap();
    assert_eq!(top_k_indices.len(), 2);
}
