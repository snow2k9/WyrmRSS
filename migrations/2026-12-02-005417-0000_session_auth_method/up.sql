CREATE TYPE auth_method AS ENUM (
    'password',
    'oidc'
);

-- Existing sessions count as password sign-ins
ALTER TABLE sessions
    ADD COLUMN auth_method auth_method NOT NULL DEFAULT 'password',
    ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();

ALTER TABLE sessions
    ALTER COLUMN auth_method DROP DEFAULT;

