use serde::Deserialize;
use sqlx::{QueryBuilder, Sqlite};
use uuid::Uuid;

use crate::{
    app_context::AppContext,
    app_error::AppError,
    models::invocation::{Invocation, InvocationSchema},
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
    pub total_tokens: i64,
    pub cached_tokens: i64,
    pub reasoning_tokens: i64,
    pub tool_calls: Option<Vec<ToolCall>>,
}

pub async fn create_invocation(
    context: &AppContext,
    input: CreateInvocationInput,
) -> AppResult<Invocation> {
    let pool = context.pool();

    let id = Uuid::now_v7();
    let model_parameters = serde_json::to_string(&input.model_parameters)
        .map_err(|e| AppError::InvalidArgument(e.to_string()))?;
    let tool_calls = serde_json::to_string(&input.tool_calls.unwrap_or_default())
        .map_err(|e| AppError::InvalidArgument(e.to_string()))?;

    use InvocationSchema::*;
    let invocation = QueryBuilder::<Sqlite>::new(format!(
        "INSERT INTO {} ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}) VALUES (",
        Table.as_str(),
        Id.as_str(),
        RequestUid.as_str(),
        Provider.as_str(),
        Model.as_str(),
        ModelParameters.as_str(),
        StopReason.as_str(),
        InputTokens.as_str(),
        OutputTokens.as_str(),
        TotalTokens.as_str(),
        CachedTokens.as_str(),
        ReasoningTokens.as_str(),
        ToolCalls.as_str(),
    ))
    .push_bind(id)
    .push(", ")
    .push_bind(input.request_uid.to_string())
    .push(", ")
    .push_bind(input.provider)
    .push(", ")
    .push_bind(input.model)
    .push(", ")
    .push_bind(model_parameters)
    .push(", ")
    .push_bind(input.stop_reason)
    .push(", ")
    .push_bind(input.input_tokens)
    .push(", ")
    .push_bind(input.output_tokens)
    .push(", ")
    .push_bind(input.total_tokens)
    .push(", ")
    .push_bind(input.cached_tokens)
    .push(", ")
    .push_bind(input.reasoning_tokens)
    .push(", ")
    .push_bind(tool_calls)
    .push(") RETURNING *")
    .build_query_as::<Invocation>()
    .fetch_one(pool)
    .await?;

    Ok(invocation)
}

#[cfg(test)]
mod tests {
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

    use super::*;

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
            total_tokens: 300,
            cached_tokens: 0,
            reasoning_tokens: 0,
            tool_calls: None,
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
            args: serde_json::from_str(r#"{"query": "hello"}"#).unwrap(),
        }]);

        let inv = create_invocation(&context, input).await.unwrap();

        assert_eq!(inv.tool_calls.len(), 1);
        assert_eq!(inv.tool_calls[0].id, "call_123");
        assert_eq!(inv.tool_calls[0].args["query"], "hello");
    }
}
