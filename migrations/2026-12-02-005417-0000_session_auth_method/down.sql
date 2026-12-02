ALTER TABLE sessions
    DROP COLUMN auth_method,
    DROP COLUMN created_at;

DROP TYPE auth_method;

