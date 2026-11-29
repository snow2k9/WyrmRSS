CREATE TABLE sessions (
    token_hash text PRIMARY KEY,
    expires_at timestamptz NOT NULL,
    last_seen_at timestamptz NOT NULL
);

CREATE INDEX idx_sessions_expires_at ON sessions (expires_at);

