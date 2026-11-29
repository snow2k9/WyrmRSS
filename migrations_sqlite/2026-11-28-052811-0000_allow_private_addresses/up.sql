-- Lets feeds, icons and webhooks reach loopback and private networks. On by default, desktop is single-user.
ALTER TABLE local_instance
    ADD COLUMN allow_private_addresses boolean NOT NULL DEFAULT TRUE;

