use sqlx::{QueryBuilder, Sqlite};
use uuid::Uuid;

use crate::{
    app_context::AppContext,
    app_error::AppError,
    models::invocation::{Invocation, InvocationSchema},
    operations::create_invocation::CreateInvocationInput,
    types::{AppResult, InvocationStatus},
};

const DEFAULT_BATCH_SIZE: usize = 1000;

struct PreparedRow {
    id: Uuid,
    request_uid: String,
    provider: String,
    model: String,
    model_parameters: String,
    stop_reason: Option<String>,
    input_tokens: i64,
    output_tokens: i64,
    total_tokens: i64,
    cached_tokens: i64,
    reasoning_tokens: i64,
    tool_calls: String,
    status: InvocationStatus,
    started_at: i64,
    completed_at: Option<i64>,
    ttft_ms: Option<i64>,
}

impl TryFrom<CreateInvocationInput> for PreparedRow {
    type Error = AppError;

    fn try_from(input: CreateInvocationInput) -> Result<Self, Self::Error> {
        let model_parameters = serde_json::to_string(&input.model_parameters)
            .map_err(|e| app_error!(InvalidArgument, "{e:?}"))?;
        let tool_calls = serde_json::to_string(&input.tool_calls.unwrap_or_default())
            .map_err(|e| app_error!(InvalidArgument, "{e:?}"))?;
        let total_tokens = input
            .total_tokens
            .unwrap_or(input.input_tokens + input.output_tokens);

        let status = if input.completed_at.is_some() {
            InvocationStatus::Completed
        } else {
            InvocationStatus::InProgress
        };

        Ok(Self {
            id: Uuid::now_v7(),
            request_uid: input.request_uid.to_string(),
            provider: input.provider,
            model: input.model,
            model_parameters,
            stop_reason: input.stop_reason,
            input_tokens: input.input_tokens,
            output_tokens: input.output_tokens,
            total_tokens,
            cached_tokens: input.cached_tokens.unwrap_or(0),
            reasoning_tokens: input.reasoning_tokens.unwrap_or(0),
            tool_calls,
            status,
            started_at: input.started_at,
            completed_at: input.completed_at,
            ttft_ms: input.ttft_ms,
        })
    }
}

pub async fn batch_create_invocation(
    context: &AppContext,
    inputs: Vec<CreateInvocationInput>,
    batch_size: Option<usize>,
) -> AppResult<Vec<Invocation>> {
    if inputs.is_empty() {
        return Ok(vec![]);
    }

    let batch_size = batch_size.unwrap_or(DEFAULT_BATCH_SIZE).max(1);
    let pool = context.pool();

    let rows = inputs
        .into_iter()
        .map(PreparedRow::try_from)
        .collect::<Result<Vec<_>, _>>()?;

    use InvocationSchema::*;
    let col_list = [
        Id,
        RequestUid,
        Provider,
        Model,
        ModelParameters,
        Status,
        StopReason,
        InputTokens,
        OutputTokens,
        TotalTokens,
        CachedTokens,
        ReasoningTokens,
        ToolCalls,
        StartedAt,
        CompletedAt,
        TtftMs,
    ]
    .map(InvocationSchema::as_str)
    .join(", ");

    let insert_prefix = format!("INSERT INTO {} ({col_list}) ", Table.as_str());

    let mut all = Vec::with_capacity(rows.len());

    for batch in rows.chunks(batch_size) {
        let mut qb = QueryBuilder::<Sqlite>::new(&insert_prefix);

        qb.push_values(batch, |mut b, row| {
            b.push_bind(row.id)
                .push_bind(&row.request_uid)
                .push_bind(&row.provider)
                .push_bind(&row.model)
                .push_bind(&row.model_parameters)
                .push_bind(row.status)
                .push_bind(&row.stop_reason)
                .push_bind(row.input_tokens)
                .push_bind(row.output_tokens)
                .push_bind(row.total_tokens)
                .push_bind(row.cached_tokens)
                .push_bind(row.reasoning_tokens)
                .push_bind(&row.tool_calls)
                .push_bind(row.started_at)
                .push_bind(row.completed_at)
                .push_bind(row.ttft_ms);
        });

        qb.push(" RETURNING *");

        let mut results = qb.build_query_as::<Invocation>().fetch_all(pool).await?;
        all.append(&mut results);
    }

    Ok(all)
}
