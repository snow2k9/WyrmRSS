CREATE TABLE post_archive (
    id integer PRIMARY KEY,
    title text,
    url text,
    authors text,
    published_at timestamptz NOT NULL DEFAULT NOW(),
    description text,
    content text,
    tag text,
    tag_color text,
    archived_at timestamptz NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_post_archive_published_at ON post_archive (published_at DESC);

CREATE INDEX idx_post_archive_title_trgm ON post_archive USING gin (title gin_trgm_ops);

ALTER TABLE posts
    ADD COLUMN is_archived boolean NOT NULL DEFAULT FALSE;

