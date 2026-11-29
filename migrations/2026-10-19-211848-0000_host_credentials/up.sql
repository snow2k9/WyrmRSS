CREATE TYPE host_credential_kind AS ENUM (
    'basic_auth',
    'custom_header'
);

CREATE TABLE host_credentials (
    id serial PRIMARY KEY,
    host text NOT NULL UNIQUE,
    kind host_credential_kind NOT NULL,
    name text NOT NULL,
    secret text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT NOW()
);

