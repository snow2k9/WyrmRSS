CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE TABLE posts (
    id serial PRIMARY KEY,
    feed_id integer NOT NULL REFERENCES feeds (id) ON DELETE CASCADE,
    title text,
    url text,
    authors text,
    published_at timestamptz NOT NULL DEFAULT NOW(),
    updated_at timestamptz,
    description text,
    content text,
    is_favorite boolean NOT NULL DEFAULT FALSE,
    is_read boolean NOT NULL DEFAULT FALSE,
    CONSTRAINT unique_post_per_feed UNIQUE (feed_id, url)
);

CREATE INDEX idx_posts_feed_id ON posts (feed_id);

CREATE INDEX idx_posts_published_at ON posts (published_at DESC);

CREATE INDEX idx_posts_title_trgm ON posts USING gin (title gin_trgm_ops);

