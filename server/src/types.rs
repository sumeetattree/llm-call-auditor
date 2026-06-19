use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::app_error::AppError;

pub type AppResult<T> = Result<T, AppError>;
pub type JsonMap = serde_json::Map<String, Value>;

#[derive(Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub args: JsonMap,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, sqlx::Type,
)]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum InvocationStatus {
    InProgress,
    Completed,
}
