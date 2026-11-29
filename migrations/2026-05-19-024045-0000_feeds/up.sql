CREATE TABLE feeds (
    id serial PRIMARY KEY,
    title text NOT NULL,
    url text NOT NULL UNIQUE,
    ttl integer NOT NULL DEFAULT 900,
    url_filter text[] NOT NULL DEFAULT '{}',
    last_fetched_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT NOW()
);

