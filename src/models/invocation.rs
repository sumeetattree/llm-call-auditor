use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    app_error::AppError,
    types::{AppResult, JsonMap, ToolCall},
};

#[derive(Debug, Serialize, FromRow)]
pub struct Invocation {
    pub id: Uuid,
    pub request_uid: String,
    pub provider: String,
    pub model: String,
    #[sqlx(json)]
    pub model_parameters: JsonMap,
    pub stop_reason: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub cached_tokens: i64,
    pub reasoning_tokens: i64,
    #[sqlx(json)]
    pub tool_calls: Vec<ToolCall>,
    pub created_at: i64,
}

#[derive(PartialEq, Eq, Hash, Deserialize, Copy, Clone)]
#[serde(rename_all = "snake_case")]
pub enum InvocationSchema {
    Table,
    Id,
    RequestUid,
    Provider,
    Model,
    ModelParameters,
    StopReason,
    InputTokens,
    OutputTokens,
    TotalTokens,
    CachedTokens,
    ReasoningTokens,
    ToolCalls,
    ToolCallCount,
    CreatedAt,
}

impl InvocationSchema {
    #[inline]
    pub fn columns() -> [InvocationSchema; 14] {
        [
            Self::Id,
            Self::RequestUid,
            Self::Provider,
            Self::Model,
            Self::ModelParameters,
            Self::StopReason,
            Self::InputTokens,
            Self::OutputTokens,
            Self::TotalTokens,
            Self::CachedTokens,
            Self::ReasoningTokens,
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
            Self::StopReason => "stop_reason",
            Self::InputTokens => "input_tokens",
            Self::OutputTokens => "output_tokens",
            Self::TotalTokens => "total_tokens",
            Self::CachedTokens => "cached_tokens",
            Self::ReasoningTokens => "reasoning_tokens",
            Self::ToolCalls => "tool_calls",
            Self::ToolCallCount => "tool_call_count",
            Self::CreatedAt => "created_at",
        }
    }
}

impl Invocation {
    #[inline]
    pub fn created_at_utc(&self) -> AppResult<OffsetDateTime> {
        OffsetDateTime::from_unix_timestamp(self.created_at).map_err(|_e| {
            AppError::InternalServerError("invalid unix timestamp in invocations.created_at".into())
        })
    }
}
