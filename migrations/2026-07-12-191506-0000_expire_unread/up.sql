ALTER TABLE settings
    ADD COLUMN expire_read_after_days integer;

ALTER TABLE settings
    ADD COLUMN expire_unread_after_days integer;

