-- 0108_sync_client_ids (up): a synced project may carry the id its client gave it.
--
-- HOI4 Agentic Setup names a project by its mod id, such as `new_mod`, not by a UUID. The key
-- (account_id, id) stays a UUID: for a named project it is derived from the name, so a name is
-- unique per account and two accounts may both use it. `client_id` keeps the name for the
-- answers. Rows written before this migration have none and are answered with their UUID.
-- The column is nullable and unused by older binaries, so an older binary runs on this schema.

ALTER TABLE sync_projects
    ADD COLUMN client_id text CHECK (client_id IS NULL OR client_id ~ '^[A-Za-z0-9_][A-Za-z0-9_.-]{0,99}$');
