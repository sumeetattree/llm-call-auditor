use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

use crate::types::{InvocationStatus, JsonMap, ToolCall};

#[derive(Debug, Serialize, FromRow)]
pub struct Invocation {
    pub id: Uuid,
    pub request_uid: String,
    pub provider: String,
    pub model: String,
    #[sqlx(json)]
    pub model_parameters: JsonMap,
    pub status: InvocationStatus,
    pub stop_reason: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub cached_tokens: i64,
    pub reasoning_tokens: i64,
    pub started_at: i64,
    pub completed_at: Option<i64>,
    pub duration_ms: Option<i64>,
    pub ttft_ms: Option<i64>,
    #[sqlx(json)]
    pub tool_calls: Vec<ToolCall>,
    pub tool_call_count: i64,
    pub created_at: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct InvocationPreview {
    pub id: Uuid,
    pub provider: String,
    pub model: String,
    pub status: InvocationStatus,
    pub stop_reason: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub cached_tokens: i64,
    pub reasoning_tokens: i64,
    pub duration_ms: Option<i64>,
    pub ttft_ms: Option<i64>,
    pub tool_call_count: i64,
    pub created_at: i64,
}
impl From<&InvocationPreview> for serde_json::Value {
    fn from(value: &InvocationPreview) -> Self {
        serde_json::json!(value)
    }
}

#[derive(Deserialize, Serialize, schemars::JsonSchema, Copy, Clone)]
#[serde(rename_all = "snake_case")]
pub enum InvocationSchema {
    Table,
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
    StartedAt,
    CompletedAt,
    DurationMs,
    TtftMs,
    ToolCalls,
    ToolCallCount,
    CreatedAt,
}

impl InvocationSchema {
    #[inline]
    pub fn columns() -> [InvocationSchema; 19] {
        [
            Self::Id,
            Self::RequestUid,
            Self::Provider,
            Self::Model,
            Self::ModelParameters,
            Self::Status,
            Self::StopReason,
            Self::InputTokens,
            Self::OutputTokens,
            Self::TotalTokens,
            Self::CachedTokens,
            Self::ReasoningTokens,
            Self::StartedAt,
            Self::CompletedAt,
            Self::DurationMs,
            Self::TtftMs,
            Self::ToolCalls,
            Self::ToolCallCount,
            Self::CreatedAt,
        ]
    }

    /// column name prefixed with table
    #[inline]
    pub fn col(&self) -> String {
        format!("{}.{}", InvocationSchema::Table.as_str(), self.as_str())
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Table => "invocations",
            Self::Id => "id",
            Self::RequestUid => "request_uid",
            Self::Provider => "provider",
            Self::Model => "model",
            Self::ModelParameters => "model_parameters",
            Self::Status => "status",
            Self::StopReason => "stop_reason",
            Self::InputTokens => "input_tokens",
            Self::OutputTokens => "output_tokens",
            Self::TotalTokens => "total_tokens",
            Self::CachedTokens => "cached_tokens",
            Self::ReasoningTokens => "reasoning_tokens",
            Self::StartedAt => "started_at",
            Self::CompletedAt => "completed_at",
            Self::DurationMs => "duration_ms",
            Self::TtftMs => "ttft_ms",
            Self::ToolCalls => "tool_calls",
            Self::ToolCallCount => "tool_call_count",
            Self::CreatedAt => "created_at",
        }
    }
}

impl std::fmt::Display for InvocationSchema {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
