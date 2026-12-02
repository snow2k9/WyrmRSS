-- Existing sessions count as password sign-ins
ALTER TABLE sessions
    ADD COLUMN auth_method text NOT NULL DEFAULT 'password';

ALTER TABLE sessions
    ADD COLUMN created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
