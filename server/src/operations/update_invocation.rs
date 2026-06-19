use uuid::Uuid;

use crate::{
    app_context::AppContext,
    models::invocation::Invocation,
    types::{AppResult, InvocationStatus},
    utils::unix_timestamp_millis,
};

pub struct UpdateInvocationInput {
    pub id: Uuid,
    pub completed_at: Option<i64>,
    pub ttft_ms: Option<i64>,
}

pub async fn update_invocation(
    context: &AppContext,
    input: UpdateInvocationInput,
) -> AppResult<Invocation> {
    let completed_at = input
        .completed_at
        .unwrap_or_else(|| unix_timestamp_millis() as i64);

    let row = sqlx::query_as::<_, Invocation>(
        "UPDATE invocations SET completed_at = ?, ttft_ms = ?, status = ? WHERE id = ? RETURNING *",
    )
    .bind(completed_at)
    .bind(input.ttft_ms)
    .bind(InvocationStatus::Completed)
    .bind(input.id)
    .fetch_optional(context.pool())
    .await?
    .ok_or_else(|| app_error!(NotFound, "invocation {} not found", input.id))?;

    Ok(row)
}
