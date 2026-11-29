CREATE TABLE sessions (
    token_hash text NOT NULL PRIMARY KEY,
    expires_at timestamp NOT NULL,
    last_seen_at timestamp NOT NULL
);

CREATE INDEX idx_sessions_expires_at ON sessions (expires_at);

