-- Set to false to disable password sign-in. Only takes effect while OIDC is configured.
ALTER TABLE local_instance
    ADD COLUMN allow_password_login boolean NOT NULL DEFAULT TRUE;

