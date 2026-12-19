-- 0102_setup_sync (down).
DROP POLICY IF EXISTS project_members_erase ON project_members;
DROP POLICY IF EXISTS projects_erase ON projects;
REVOKE DELETE ON projects FROM factory_app;
REVOKE DELETE ON accounts FROM factory_app;
DROP FUNCTION IF EXISTS app_erasing_account();
DROP TABLE IF EXISTS account_preferences;
DROP TABLE IF EXISTS sync_projects;
