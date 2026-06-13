-- sqlx: no-transaction

DROP INDEX IF EXISTS invocations_request_uid_idx;
DROP INDEX IF EXISTS invocations_created_at_id_idx;
DROP INDEX IF EXISTS invocations_provider_idx;
DROP INDEX IF EXISTS invocations_model_idx;
DROP INDEX IF EXISTS invocations_stop_reason_idx;
DROP INDEX IF EXISTS invocations_total_tokens_idx;
DROP INDEX IF EXISTS invocations_tool_call_count_idx;
DROP INDEX IF EXISTS invocations_created_at_idx;
