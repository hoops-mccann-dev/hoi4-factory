-- 0108_sync_client_ids (down): the projects stay, a named one is then listed under its UUID.
ALTER TABLE sync_projects DROP COLUMN IF EXISTS client_id;
