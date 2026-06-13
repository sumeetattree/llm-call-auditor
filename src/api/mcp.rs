use rmcp::{
    self, ServerHandler, handler::server::wrapper::Parameters, tool, tool_handler, tool_router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    app_context::AppContext,
    operations,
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
    pub total_tokens: i64,
    pub cached_tokens: i64,
    pub reasoning_tokens: i64,
    pub tool_calls: Option<Vec<ToolCall>>,
}



#[derive(Clone)]
pub struct McpServer {
    pub context: AppContext,
}

#[tool_router]
impl McpServer {
    #[tool(description = "Creates a new llm invocation log.")]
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
            },
        )
        .await
        .map(|_| ())?)
    }

    #[tool(description = "Retrieves LLM invocations")]
    pub async fn list_invocations(
        &self,
        Parameters(params): Parameters<ListInvocationsInput>,
    ) -> Result<ListInvocationsResponse, rmcp::ErrorData> {

    }
}

#[tool_handler(name = "llm_call_auditor", version = "1.0.0")]
impl ServerHandler for McpServer {}
