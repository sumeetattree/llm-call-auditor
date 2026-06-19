//! Seed the database with random invocation records for local testing.
//!
//! Usage:
//!   cargo run --bin seed             # inserts 50 records
//!   cargo run --bin seed -- 200      # inserts 200 records

use rand::Rng;
use server::{
    app_context::AppContext,
    database,
    operations::{
        batch_create_invocation::batch_create_invocation, create_invocation::CreateInvocationInput,
    },
};
use uuid::Uuid;

const PROVIDERS: &[&str] = &["anthropic", "openai", "google"];

const MODELS: &[(&str, &[&str])] = &[
    (
        "anthropic",
        &["claude-sonnet-4-6", "claude-opus-4-8", "claude-haiku-4-5"],
    ),
    ("openai", &["gpt-4o", "gpt-4o-mini", "o3"]),
    ("google", &["gemini-2.5-pro", "gemini-2.5-flash"]),
];

const STOP_REASONS: &[Option<&str>] = &[
    Some("end_turn"),
    Some("max_tokens"),
    Some("tool_use"),
    Some("stop_sequence"),
    None,
];

const TOOL_NAMES: &[&str] = &[
    "search_web",
    "read_file",
    "write_file",
    "execute_code",
    "query_database",
];

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let count: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(50);

    let pool = database::init().await;
    let context = AppContext::new(pool);

    let mut rng = rand::thread_rng();
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis() as i64;

    println!("Seeding {count} invocations…");

    let inputs: Vec<CreateInvocationInput> = (0..count)
        .map(|i| {
            let provider = PROVIDERS[rng.gen_range(0..PROVIDERS.len())];
            let models = MODELS.iter().find(|(p, _)| *p == provider).unwrap().1;
            let model = models[rng.gen_range(0..models.len())];
            let stop_reason = STOP_REASONS[rng.gen_range(0..STOP_REASONS.len())];

            let input_tokens = rng.gen_range(100_i64..8_000);
            let output_tokens = rng.gen_range(50_i64..4_000);
            let cached_tokens = rng
                .gen_bool(0.3)
                .then(|| rng.gen_range(0..input_tokens / 2));
            let reasoning_tokens = rng.gen_bool(0.2).then(|| rng.gen_range(0_i64..500));

            let age_ms = rng.gen_range(0_i64..30 * 24 * 60 * 60 * 1000);
            let started_at = now_ms - age_ms;
            let duration_ms = rng.gen_range(200_i64..15_000);
            let completed_at = started_at + duration_ms;
            let ttft_ms = rng
                .gen_bool(0.8)
                .then(|| rng.gen_range(50_i64..duration_ms.min(2_000)));

            let tool_calls = if stop_reason == Some("tool_use") || rng.gen_bool(0.25) {
                let n = rng.gen_range(1usize..4);
                (0..n)
                    .map(|_| {
                        let name = TOOL_NAMES[rng.gen_range(0..TOOL_NAMES.len())];
                        server::types::ToolCall {
                            id: format!("call_{}", Uuid::new_v4().simple()),
                            name: name.to_owned(),
                            args: serde_json::from_value(serde_json::json!({
                                "query": format!("sample arg {i}")
                            }))
                            .unwrap(),
                        }
                    })
                    .collect()
            } else {
                vec![]
            };

            CreateInvocationInput {
                request_uid: Uuid::new_v4(),
                provider: provider.to_owned(),
                model: model.to_owned(),
                model_parameters: serde_json::from_value(serde_json::json!({
                    "temperature": format!("{:.1}", rng.gen_range(0.0_f64..=1.0))
                }))
                .unwrap(),
                stop_reason: stop_reason.map(str::to_owned),
                input_tokens,
                output_tokens,
                total_tokens: None,
                cached_tokens,
                reasoning_tokens,
                tool_calls: Some(tool_calls),
                started_at,
                completed_at: Some(completed_at),
                ttft_ms,
            }
        })
        .collect();

    batch_create_invocation(&context, inputs, None).await?;

    println!("Done. Inserted {count} invocations.");
    Ok(())
}
