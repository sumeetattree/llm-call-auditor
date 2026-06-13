-- sqlx: no-transaction
CREATE UNIQUE INDEX IF NOT EXISTS invocations_request_uid_idx ON invocations (request_uid);

CREATE INDEX IF NOT EXISTS invocations_created_at_id_idx ON invocations (created_at DESC, id DESC);
CREATE INDEX IF NOT EXISTS invocations_provider_idx ON invocations (provider COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS invocations_model_idx ON invocations (model COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS invocations_stop_reason_idx ON invocations (stop_reason COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS invocations_total_tokens_idx ON invocations (total_tokens);
CREATE INDEX IF NOT EXISTS invocations_tool_call_count_idx ON invocations (tool_call_count);
CREATE INDEX IF NOT EXISTS invocations_created_at_idx ON invocations (created_at);
