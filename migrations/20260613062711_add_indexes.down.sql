-- sqlx: no-transaction

DROP INDEX IF EXISTS invocations_request_uid_idx;
DROP INDEX IF EXISTS invocations_provider_duration_ms_id_idx;
DROP INDEX IF EXISTS invocations_model_idx;
DROP INDEX IF EXISTS invocations_tool_call_count_started_at_id_idx;
DROP INDEX IF EXISTS invocations_model_stop_reason_id_idx;
DROP INDEX IF EXISTS invocations_output_tokens_id_idx;
