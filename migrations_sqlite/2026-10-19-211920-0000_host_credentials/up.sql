CREATE TABLE host_credentials (
    id integer NOT NULL PRIMARY KEY AUTOINCREMENT,
    host text NOT NULL UNIQUE,
    kind text NOT NULL CHECK (kind IN ('basic_auth', 'custom_header')),
    name text NOT NULL,
    secret text NOT NULL,
    created_at timestamp NOT NULL DEFAULT (strftime ('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

