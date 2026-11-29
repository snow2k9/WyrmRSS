CREATE TYPE webhook_kind AS ENUM (
    'discord',
    'slack',
    'custom'
);

CREATE TABLE webhooks (
    id serial PRIMARY KEY,
    name text NOT NULL,
    url text NOT NULL,
    kind webhook_kind NOT NULL,
    payload_template text,
    created_at timestamptz NOT NULL DEFAULT NOW()
);

CREATE TABLE feed_webhooks (
    feed_id integer NOT NULL REFERENCES feeds (id) ON DELETE CASCADE,
    webhook_id integer NOT NULL REFERENCES webhooks (id) ON DELETE CASCADE,
    PRIMARY KEY (feed_id, webhook_id)
);

CREATE INDEX idx_feed_webhooks_webhook_id ON feed_webhooks (webhook_id);

