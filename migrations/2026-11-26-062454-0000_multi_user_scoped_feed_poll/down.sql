ALTER TABLE local_instance
    DROP COLUMN manual_poll_interval_secs;

ALTER TABLE local_users
    DROP COLUMN last_manual_poll_at;

