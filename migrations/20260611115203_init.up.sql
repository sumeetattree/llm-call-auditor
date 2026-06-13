-- sqlx: no-transaction

CREATE TABLE IF NOT EXISTS invocations (
    id BLOB PRIMARY KEY,
    request_uid TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    model_parameters TEXT NOT NULL DEFAULT '{}',
    stop_reason TEXT,
    input_tokens INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0,
    total_tokens INTEGER NOT NULL DEFAULT 0,
    cached_tokens INTEGER NOT NULL DEFAULT 0,
    reasoning_tokens INTEGER NOT NULL DEFAULT 0,
    tool_calls TEXT,
    tool_call_count INTEGER NOT NULL
        GENERATED ALWAYS AS (COALESCE(json_array_length(tool_calls), 0)) STORED,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;
