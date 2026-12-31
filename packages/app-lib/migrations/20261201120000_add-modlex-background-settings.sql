ALTER TABLE settings ADD COLUMN modlex_background_enabled BOOLEAN NOT NULL DEFAULT TRUE;
ALTER TABLE settings ADD COLUMN modlex_autostart_enabled BOOLEAN NOT NULL DEFAULT TRUE;
ALTER TABLE settings ADD COLUMN modlex_background_auto_update BOOLEAN NOT NULL DEFAULT FALSE;
