CREATE TABLE settings (
    is_singleton bool PRIMARY KEY DEFAULT TRUE,
    CONSTRAINT only_one_row CHECK (is_singleton = TRUE),
    page_size integer NOT NULL DEFAULT 100,
    feed_poll_interval_secs integer NOT NULL DEFAULT 900,
    http_timeout integer NOT NULL DEFAULT 30,
    http_connect_timeout integer NOT NULL DEFAULT 10,
    http_retries integer NOT NULL DEFAULT 3,
    http_user_agent text
);

INSERT INTO settings DEFAULT VALUES;
