use serde::Deserialize;
use uuid::Uuid;

use crate::{
    app_context::AppContext,
    models::invocation::Invocation,
    operations::batch_create_invocation::batch_create_invocation,
    types::{AppResult, JsonMap, ToolCall},
};

#[derive(Deserialize)]
pub struct CreateInvocationInput {
    pub request_uid: Uuid,
    pub provider: String,
    pub model: String,
    pub model_parameters: JsonMap,
    pub stop_reason: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: Option<i64>,
    pub cached_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub started_at: i64,
    pub completed_at: Option<i64>,
    pub ttft_ms: Option<i64>,
}

pub async fn create_invocation(
    context: &AppContext,
    input: CreateInvocationInput,
) -> AppResult<Invocation> {
    batch_create_invocation(context, vec![input], Some(1))
        .await?
        .pop()
        .ok_or_else(|| app_error!("batch insert returned no rows"))
}

#[cfg(test)]
mod tests {
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

    use super::*;
    use crate::{app_context::AppContext, types::ToolCall};

    async fn test_context() -> AppContext {
        let options = SqliteConnectOptions::new()
            .filename(":memory:")
            .create_if_missing(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .expect("failed to create in-memory db");

        sqlx::migrate!()
            .run(&pool)
            .await
            .expect("failed to run migrations");

        AppContext::new(pool)
    }

    fn sample_input() -> CreateInvocationInput {
        CreateInvocationInput {
            request_uid: Uuid::new_v4(),
            provider: "anthropic".into(),
            model: "claude-sonnet-4-6".into(),
            model_parameters: serde_json::from_str(r#"{"temperature": 1.0}"#).unwrap(),
            stop_reason: Some("end_turn".into()),
            input_tokens: 100,
            output_tokens: 200,
            total_tokens: Some(300),
            cached_tokens: Some(0),
            reasoning_tokens: Some(0),
            tool_calls: None,
            started_at: 1_000_000_000_000,
            completed_at: Some(1_000_000_005_000),
            ttft_ms: Some(300),
        }
    }

    #[tokio::test]
    async fn test_create_invocation_saves_fields() {
        let context = test_context().await;
        let input = sample_input();
        let request_uid = input.request_uid.to_string();

        let inv = create_invocation(&context, input).await.unwrap();

        assert_eq!(inv.request_uid, request_uid);
        assert_eq!(inv.provider, "anthropic");
        assert_eq!(inv.model, "claude-sonnet-4-6");
        assert_eq!(inv.stop_reason.as_deref(), Some("end_turn"));
        assert_eq!(inv.input_tokens, 100);
        assert_eq!(inv.output_tokens, 200);
        assert_eq!(inv.total_tokens, 300);
        assert_eq!(inv.model_parameters["temperature"], 1.0);
        assert!(inv.tool_calls.is_empty());
    }

    #[tokio::test]
    async fn test_create_invocation_with_tool_calls() {
        let context = test_context().await;
        let mut input = sample_input();
        input.tool_calls = Some(vec![ToolCall {
            id: "call_123".into(),
            name: "search_web".into(),
            args: serde_json::from_str(r#"{"query": "hello"}"#).unwrap(),
        }]);

        let inv = create_invocation(&context, input).await.unwrap();

        assert_eq!(inv.tool_calls.len(), 1);
        assert_eq!(inv.tool_calls[0].id, "call_123");
        assert_eq!(inv.tool_calls[0].args["query"], "hello");
    }
}
