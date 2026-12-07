-- Set to true to serve the Fever API at /fever/.
ALTER TABLE local_instance
    ADD COLUMN fever_enabled boolean NOT NULL DEFAULT FALSE;

-- sha256 of the Fever api_key, md5("username:fever password"). NULL until the user sets a Fever password.
ALTER TABLE local_users
    ADD COLUMN fever_api_key_hash text;

