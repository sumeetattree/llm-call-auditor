use rmcp::{
    self, ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, Content, ErrorData},
    tool, tool_handler, tool_router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    app_context::AppContext,
    models::invocation::InvocationPreview,
    operations::{
        self,
        list_invocations::{InvocationFilter, InvocationOrder, RangeFilter, StringFilter},
        update_invocation::UpdateInvocationInput,
    },
    types::{JsonMap, ToolCall},
};

#[derive(Deserialize, schemars::JsonSchema)]
pub struct CreateInvocationInput {
    pub request_uid: Uuid,
    pub provider: String,
    pub model: String,
    pub model_parameters: JsonMap,
    pub stop_reason: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    /// If omitted, computed as `input_tokens + output_tokens`.
    pub total_tokens: Option<i64>,
    pub cached_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
    pub tool_calls: Option<Vec<ToolCall>>,
    /// Unix timestamp ms when the request was sent.
    pub started_at: i64,
    /// Unix timestamp ms when the response was fully received.
    pub completed_at: Option<i64>,
    /// Time-to-first-token in milliseconds.
    pub ttft_ms: Option<i64>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct ListInvocationsInput {
    pub filters: Option<ListInvocationsFilters>,
    /// Sort order. Defaults to id desc.
    pub order: Option<InvocationOrder>,
    /// Maximum results to return (default: 20, max: 50).
    pub limit: Option<i64>,
    /// Opaque cursor returned from a previous response for pagination.
    pub cursor: Option<String>,
}

/// Filters are ANDed together. All fields are optional.
#[derive(Deserialize, schemars::JsonSchema)]
pub struct ListInvocationsFilters {
    /// Exact match on provider (e.g. "anthropic", "openai").
    pub provider: Option<String>,
    /// Exact match on model name.
    pub model: Option<String>,
    /// Exact match on stop reason.
    pub stop_reason: Option<String>,
    /// Return only invocations with output_tokens >= this value.
    pub min_output_tokens: Option<i64>,
    /// Return only invocations with output_tokens <= this value.
    pub max_output_tokens: Option<i64>,
    /// Return only invocations with non-zero tool_call_count.
    pub has_tool_calls: Option<bool>,
    /// Return only invocations with duration_ms >= this value.
    pub min_duration_ms: Option<i64>,
    /// Return only invocations with duration_ms <= this value.
    pub max_duration_ms: Option<i64>,
    /// Return only invocations started after this unix timestamp ms (inclusive).
    pub started_after: Option<i64>,
    /// Return only invocations started before this unix timestamp ms (inclusive).
    pub started_before: Option<i64>,
}

#[derive(Serialize)]
pub struct ListInvocationsOutput {
    /// markdown formatted tabular data for this page
    pub data: String,
    /// Opaque cursor to pass in the next request to fetch the next page.
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct CommitInvocationInput {
    pub id: Uuid,
    /// Unix timestamp ms when the response was fully received.
    pub completed_at: Option<i64>,
    /// Time-to-first-token in milliseconds.
    pub ttft_ms: Option<i64>,
}

impl From<CommitInvocationInput> for UpdateInvocationInput {
    fn from(input: CommitInvocationInput) -> Self {
        Self {
            id: input.id,
            completed_at: input.completed_at,
            ttft_ms: input.ttft_ms,
        }
    }
}

impl From<ListInvocationsInput> for operations::list_invocations::ListInvocationsInput {
    fn from(input: ListInvocationsInput) -> Self {
        Self {
            filters: input.filters.map(Into::into),
            order: input.order,
            limit: input.limit,
            cursor: input.cursor,
        }
    }
}

impl From<ListInvocationsFilters> for InvocationFilter {
    fn from(f: ListInvocationsFilters) -> Self {
        Self {
            provider: f.provider.map(StringFilter::Eq),
            model: f.model.map(StringFilter::Eq),
            stop_reason: f.stop_reason.map(StringFilter::Eq),
            output_tokens: match (f.min_output_tokens, f.max_output_tokens) {
                (Some(min), _) => Some(RangeFilter::Gte(min)),
                (None, Some(max)) => Some(RangeFilter::Lte(max)),
                (None, None) => None,
            },
            tool_call_count: match f.has_tool_calls {
                Some(true) => Some(RangeFilter::Gte(1)),
                _ => None,
            },
            duration_ms: match (f.min_duration_ms, f.max_duration_ms) {
                (Some(min), _) => Some(RangeFilter::Gte(min)),
                (None, Some(max)) => Some(RangeFilter::Lte(max)),
                (None, None) => None,
            },
            started_at: match (f.started_after, f.started_before) {
                (Some(after), _) => Some(RangeFilter::Gte(after)),
                (None, Some(before)) => Some(RangeFilter::Lte(before)),
                (None, None) => None,
            },
        }
    }
}

fn invocations_to_markdown(invocations: &[InvocationPreview]) -> String {
    if invocations.is_empty() {
        return "_No invocations found._".to_owned();
    }

    let mut out = String::from(
        "| id | provider | model | stop_reason | in_tok | out_tok | total_tok | cached_tok | reasoning_tok | duration_ms | ttft_ms | tool_calls | created_at |\n\
         |---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );

    for inv in invocations {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            inv.id,
            inv.provider,
            inv.model,
            inv.stop_reason.as_deref().unwrap_or("-"),
            inv.input_tokens,
            inv.output_tokens,
            inv.total_tokens,
            inv.cached_tokens,
            inv.reasoning_tokens,
            inv.duration_ms
                .map_or_else(|| "-".to_owned(), |v| v.to_string()),
            inv.ttft_ms
                .map_or_else(|| "-".to_owned(), |v| v.to_string()),
            inv.tool_call_count,
            inv.created_at,
        ));
    }

    out
}

#[derive(Clone)]
pub struct McpServer {
    pub context: AppContext,
}

#[tool_router]
impl McpServer {
    #[tool(description = "Creates a new LLM invocation log.")]
    pub async fn create_invocation(
        &self,
        Parameters(params): Parameters<CreateInvocationInput>,
    ) -> Result<(), rmcp::ErrorData> {
        Ok(operations::create_invocation::create_invocation(
            &self.context,
            operations::create_invocation::CreateInvocationInput {
                request_uid: params.request_uid,
                provider: params.provider,
                model: params.model,
                model_parameters: params.model_parameters,
                stop_reason: params.stop_reason,
                input_tokens: params.input_tokens,
                output_tokens: params.output_tokens,
                total_tokens: params.total_tokens,
                cached_tokens: params.cached_tokens,
                reasoning_tokens: params.reasoning_tokens,
                tool_calls: params.tool_calls,
                started_at: params.started_at,
                completed_at: params.completed_at,
                ttft_ms: params.ttft_ms,
            },
        )
        .await
        .map(|_| ())?)
    }

    #[tool(
        description = "Finalizes an in-flight invocation. Sets completed_at, and optionally ttft_ms, and status (is auto-set to completed)."
    )]
    pub async fn commit_invocation(
        &self,
        Parameters(params): Parameters<CommitInvocationInput>,
    ) -> Result<(), rmcp::ErrorData> {
        operations::update_invocation::update_invocation(&self.context, params.into())
            .await
            .map(|_| ())
            .map_err(ErrorData::from)
    }

    #[tool(description = "
    Retrieves LLM invocations with optional filtering, ordering, and cursor-based pagination.
    Limit defaults to 20 and is capped at 50. Use the returned cursor to fetch subsequent pages.
    ")]
    pub async fn list_invocations(
        &self,
        Parameters(params): Parameters<ListInvocationsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let response = operations::list_invocations::list_invocations(&self.context, params.into())
            .await
            .map_err(ErrorData::from)?;

        let output = ListInvocationsOutput {
            data: invocations_to_markdown(&response.data),
            next_cursor: response.next_cursor,
            has_more: response.has_more,
        };

        let json = serde_json::to_string(&output)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(json)]))
    }
}

#[tool_handler(name = "server", version = "1.0.0")]
impl ServerHandler for McpServer {}
