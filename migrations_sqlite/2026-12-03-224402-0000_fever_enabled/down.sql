ALTER TABLE local_users
    DROP COLUMN fever_api_key_hash;

ALTER TABLE local_instance
    DROP COLUMN fever_enabled;

