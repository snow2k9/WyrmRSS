-- Feed icons live in a separate table so the blob never gets pulled with
-- the feed rows every list query selects.
CREATE TABLE feed_icons (
    feed_id integer PRIMARY KEY REFERENCES feeds (id) ON DELETE CASCADE,
    data bytea,
    content_type text,
    checked_at timestamptz NOT NULL DEFAULT NOW()
);

