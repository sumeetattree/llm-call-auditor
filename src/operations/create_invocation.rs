use serde::Deserialize;
use uuid::Uuid;

use crate::{
    app_context::AppContext,
    app_error::AppError,
    models::invocation::Invocation,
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

    let id = Uuid::new_v4();
    let model_parameters = serde_json::to_string(&input.model_parameters)
        .map_err(|e| AppError::InvalidArgument(e.to_string()))?;
    let tool_calls = input
        .tool_calls
        .map(|tc| serde_json::to_string(&tc))
        .transpose()
        .map_err(|e| AppError::InvalidArgument(e.to_string()))?;

    let invocation = sqlx::query_as::<_, Invocation>(
        "
INSERT INTO invocations (id, request_uid, provider, model, model_parameters, stop_reason, input_tokens, output_tokens, total_tokens, cached_tokens, reasoning_tokens, tool_calls)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
RETURNING *
        ",
    )
    .bind(id)
    .bind(input.request_uid)
    .bind(input.provider)
    .bind(input.model)
    .bind(model_parameters)
    .bind(input.stop_reason)
    .bind(input.input_tokens)
    .bind(input.output_tokens)
    .bind(input.total_tokens)
    .bind(input.cached_tokens)
    .bind(input.reasoning_tokens)
    .bind(tool_calls)
    .fetch_one(pool)
    .await?;

    Ok(invocation)
}
