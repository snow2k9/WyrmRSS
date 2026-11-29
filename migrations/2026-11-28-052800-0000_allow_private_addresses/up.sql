-- Lets feeds, icons and webhooks reach loopback and private networks.
ALTER TABLE local_instance ADD COLUMN allow_private_addresses BOOLEAN NOT NULL DEFAULT false;
