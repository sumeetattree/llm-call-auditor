-- sqlx: no-transaction
CREATE UNIQUE INDEX IF NOT EXISTS invocations_request_uid_idx
    ON invocations (request_uid);

-- fastest/slowest per provider
CREATE INDEX IF NOT EXISTS invocations_provider_duration_ms_id_idx
    ON invocations (provider COLLATE NOCASE, duration_ms DESC, id);

-- historical per model
CREATE INDEX IF NOT EXISTS invocations_model_idx
    ON invocations (model COLLATE NOCASE, started_at DESC, id);

-- For finding runaway loops or agents stuck in tool execution cycles
CREATE INDEX invocations_tool_call_count_started_at_id_idx
    ON invocations (tool_call_count DESC, started_at DESC, id);

-- For debugging truncated responses or safety-filter issues per model
CREATE INDEX invocations_model_stop_reason_id_idx
    ON invocations (model, stop_reason, id);

-- For tracking down the most expensive queries
CREATE INDEX invocations_output_tokens_id_idx
    ON invocations (output_tokens DESC, id);
