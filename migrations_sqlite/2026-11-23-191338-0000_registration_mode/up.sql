ALTER TABLE local_instance
    ADD COLUMN registration_mode text NOT NULL DEFAULT 'closed' CHECK (registration_mode IN ('closed', 'open'));

