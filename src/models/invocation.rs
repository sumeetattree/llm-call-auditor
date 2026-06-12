use serde::Serialize;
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
    pub request_uid: Uuid,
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
    pub tool_calls: Option<Vec<ToolCall>>,
    pub created_at: i64,
}

impl Invocation {
    pub fn created_at_utc(&self) -> AppResult<OffsetDateTime> {
        OffsetDateTime::from_unix_timestamp(self.created_at).map_err(|_e| {
            AppError::InternalServerError("invalid unix timestamp in invocations.created_at".into())
        })
    }
}
