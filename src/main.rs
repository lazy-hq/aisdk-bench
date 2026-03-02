use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BenchmarkResult {
    name: String,
    library: String,
    scenario: String,
    latency_ms: f64,
    memory_peak_mb: f64,
    throughput_ops_per_sec: f64,
    binary_size_mb: f64,
}

fn get_binary_size_mb() -> Result<f64> {
    let binary_path = std::env::current_exe()?;
    let bytes = std::fs::metadata(binary_path)?.len();
    Ok(bytes as f64 / (1024.0 * 1024.0))
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let binary_size_mb = get_binary_size_mb()?;
    
    // Load existing results or create new HashMap
    let mut results: HashMap<String, BenchmarkResult> = load_results("benchmark_results.json")?;

    // AISDK Q&A
    #[cfg(feature = "aisdk-qa")]
    {
        let latency_ms = run_aisdk_qa().await?;
        results.insert(
            "aisdk-qa".to_string(),
            BenchmarkResult {
                name: "aisdk_qa".to_string(),
                library: "aisdk".to_string(),
                scenario: "Basic Q&A".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // AISDK Q&A Streaming
    #[cfg(feature = "aisdk-qa-streaming")]
    {
        let latency_ms = run_aisdk_qa_streaming().await?;
        results.insert(
            "aisdk-qa-streaming".to_string(),
            BenchmarkResult {
                name: "aisdk_qa_streaming".to_string(),
                library: "aisdk".to_string(),
                scenario: "Q&A Streaming".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // AISDK Embedding
    #[cfg(feature = "aisdk-embedding")]
    {
        let latency_ms = run_aisdk_embedding().await?;
        results.insert(
            "aisdk-embedding".to_string(),
            BenchmarkResult {
                name: "aisdk_embedding".to_string(),
                library: "aisdk".to_string(),
                scenario: "Embedding".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // AISDK Embedding Full
    #[cfg(feature = "aisdk-embedding-full")]
    {
        let latency_ms = run_aisdk_embedding_full().await?;
        results.insert(
            "aisdk-embedding-full".to_string(),
            BenchmarkResult {
                name: "aisdk_embedding_full".to_string(),
                library: "aisdk".to_string(),
                scenario: "Embedding Full".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // RIG Q&A
    #[cfg(feature = "rig-qa")]
    {
        let latency_ms = run_rig_qa().await?;
        results.insert(
            "rig-qa".to_string(),
            BenchmarkResult {
                name: "rig_qa".to_string(),
                library: "rig".to_string(),
                scenario: "Basic Q&A".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // RIG Q&A Streaming
    #[cfg(feature = "rig-qa-streaming")]
    {
        let latency_ms = run_rig_qa_streaming().await?;
        results.insert(
            "rig-qa-streaming".to_string(),
            BenchmarkResult {
                name: "rig_qa_streaming".to_string(),
                library: "rig".to_string(),
                scenario: "Q&A Streaming".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // RIG Embedding
    #[cfg(feature = "rig-embedding")]
    {
        let latency_ms = run_rig_embedding().await?;
        results.insert(
            "rig-embedding".to_string(),
            BenchmarkResult {
                name: "rig_embedding".to_string(),
                library: "rig".to_string(),
                scenario: "Embedding".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // RIG Embedding Full
    #[cfg(feature = "rig-embedding-full")]
    {
        let latency_ms = run_rig_embedding_full().await?;
        results.insert(
            "rig-embedding-full".to_string(),
            BenchmarkResult {
                name: "rig_embedding_full".to_string(),
                library: "rig".to_string(),
                scenario: "Embedding Full".to_string(),
                latency_ms,
                memory_peak_mb: 0.0,
                throughput_ops_per_sec: 1000.0 / latency_ms,
                binary_size_mb,
            }
        );
    }

    // Print results
    print_table(&results);
    save_json(&results, "benchmark_results.json")?;

    Ok(())
}

fn print_table(results: &HashMap<String, BenchmarkResult>) {
    println!("\n{}", "=".repeat(140));
    println!(
        "{:<25} {:<15} {:<20} {:<15} {:<15} {:<20} {:<15}",
        "Feature", "Library", "Scenario", "Latency (ms)", "Memory (MB)", "Throughput (ops/sec)", "Binary (MB)"
    );
    println!("{}", "=".repeat(140));

    // Sort by key for consistent output
    let mut keys: Vec<&String> = results.keys().collect();
    keys.sort();

    for key in keys {
        let result = &results[key];
        println!(
            "{:<25} {:<15} {:<20} {:<15.2} {:<15.2} {:<20.2} {:<15.2}",
            key,
            result.library,
            result.scenario,
            result.latency_ms,
            result.memory_peak_mb,
            result.throughput_ops_per_sec,
            result.binary_size_mb,
        );
    }

    println!("{}", "=".repeat(140));
}

fn load_results(path: &str) -> Result<HashMap<String, BenchmarkResult>> {
    if std::path::Path::new(path).exists() {
        let content = std::fs::read_to_string(path)?;
        let results: HashMap<String, BenchmarkResult> = serde_json::from_str(&content)?;
        Ok(results)
    } else {
        Ok(HashMap::new())
    }
}

fn save_json(results: &HashMap<String, BenchmarkResult>, path: &str) -> Result<()> {
    let json = serde_json::to_string_pretty(&results)?;
    std::fs::write(path, json)?;
    println!("Results saved to {}", path);
    Ok(())
}

// ============================================================================
// AISDK Implementations
// ============================================================================

#[cfg(feature = "aisdk-qa")]
async fn run_aisdk_qa() -> Result<f64> {
    use aisdk::core::LanguageModelRequest;
    use aisdk::providers::openai::OpenAI;

    let start = Instant::now();

    let model = OpenAI::gpt_5_nano();

    let mut request = LanguageModelRequest::builder()
        .model(model)
        .prompt("What is 2 + 2?")
        .build();

    let _response = request.generate_text().await?;

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(feature = "aisdk-qa-streaming")]
async fn run_aisdk_qa_streaming() -> Result<f64> {
    use aisdk::core::LanguageModelRequest;
    use aisdk::providers::openai::OpenAI;
    use futures::StreamExt;

    let start = Instant::now();

    let model = OpenAI::gpt_5_nano();

    let mut request = LanguageModelRequest::builder()
        .model(model)
        .prompt("What is 2 + 2?")
        .build();

    let response = request.stream_text().await?;
    let mut stream = response.stream;

    while let Some(_) = stream.next().await {
        // Consume stream
    }

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(feature = "aisdk-embedding")]
async fn run_aisdk_embedding() -> Result<f64> {
    use aisdk::core::embedding_model::EmbeddingModelRequest;
    use aisdk::providers::openai::{OpenAI, TextEmbedding3Small};

    let start = Instant::now();

    let model: OpenAI<TextEmbedding3Small> = OpenAI::text_embedding_3_small();

    let request = EmbeddingModelRequest::builder()
        .model(model)
        .input(vec!["Hello world".to_string()])
        .build();

    let _response = request.embed().await?;

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(feature = "aisdk-embedding-full")]
async fn run_aisdk_embedding_full() -> Result<f64> {
    use aisdk::core::embedding_model::EmbeddingModelRequest;
    use aisdk::providers::openai::{OpenAI, TextEmbedding3Small};

    let start = Instant::now();

    let model: OpenAI<TextEmbedding3Small> = OpenAI::text_embedding_3_small();

    let request = EmbeddingModelRequest::builder()
        .model(model)
        .input(vec!["Hello world".to_string()])
        .build();

    let _response = request.embed().await?;

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

// ============================================================================
// RIG Implementations
// ============================================================================

#[cfg(feature = "rig-qa")]
async fn run_rig_qa() -> Result<f64> {
    use rig::client::{CompletionClient, ProviderClient};
    use rig::completion::Prompt;
    use rig::providers::openai;

    let client = openai::Client::from_env();
    let agent = client.agent(openai::GPT_4O).build();

    let start = Instant::now();

    let _response = agent.prompt("What is 2 + 2?").await?;

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(feature = "rig-qa-streaming")]
async fn run_rig_qa_streaming() -> Result<f64> {
    use rig::client::{CompletionClient, ProviderClient};
    use rig::providers::openai;
    use rig::streaming::StreamingPrompt;
    use futures::StreamExt;

    let client = openai::Client::from_env();
    let agent = client.agent(openai::GPT_4O).build();

    let start = Instant::now();

    let mut stream = agent.stream_prompt("What is 2 + 2?").await;

    while let Some(_) = stream.next().await {
        // Consume stream
    }

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(feature = "rig-embedding")]
async fn run_rig_embedding() -> Result<f64> {
    use rig::client::{EmbeddingsClient, ProviderClient};
    use rig::embeddings::EmbeddingModel;
    use rig::providers::openai;

    let client = openai::Client::from_env();

    let start = Instant::now();

    let _embedding = client
        .embedding_model(openai::TEXT_EMBEDDING_3_SMALL)
        .embed_texts(vec!["Hello world".to_string()])
        .await?;

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(feature = "rig-embedding-full")]
async fn run_rig_embedding_full() -> Result<f64> {
    use rig::client::{EmbeddingsClient, ProviderClient};
    use rig::embeddings::EmbeddingModel;
    use rig::providers::openai;

    let client = openai::Client::from_env();

    let start = Instant::now();

    let _embedding = client
        .embedding_model(openai::TEXT_EMBEDDING_3_SMALL)
        .embed_texts(vec!["Hello world".to_string()])
        .await?;

    Ok(start.elapsed().as_secs_f64() * 1000.0)
}
