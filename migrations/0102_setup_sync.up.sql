-- 0102_setup_sync (up): the HOI4 Agentic Setup account system (D-403).
--
-- sync_projects holds one row per Setup project of an account (its name, mod folder, Git remote,
-- configuration and preferences). account_preferences holds the account-wide Setup preferences.
-- Both are tenant tables: row-level security is enabled AND forced and keys on
-- app.account_id exactly like projects (0100), so a query without the setting sees nothing.
-- `version` is the optimistic-concurrency counter: a write names the version it read and fails
-- with a conflict when the stored version moved on.
--
-- This migration also lets an account erase itself. The application role gets DELETE on
-- accounts, and narrow DELETE policies that apply only while a transaction declares
-- app.erasing_account = the signed-in account: the owner's projects (the other tables join to
-- projects with ON DELETE CASCADE) and the account's own project_members rows, including its
-- membership of other people's projects.

CREATE TABLE sync_projects (
    account_id  uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    id          uuid NOT NULL,
    name        text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
    mod_folder  text NOT NULL CHECK (char_length(mod_folder) <= 200),
    git_remote  text CHECK (char_length(git_remote) <= 500),
    config      jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(config) = 'object' AND octet_length(config::text) <= 65536),
    preferences jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(preferences) = 'object' AND octet_length(preferences::text) <= 65536),
    version     integer NOT NULL CHECK (version >= 1),
    created_at  timestamptz NOT NULL,
    updated_at  timestamptz NOT NULL,
    PRIMARY KEY (account_id, id)
);

CREATE TABLE account_preferences (
    account_id  uuid PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    preferences jsonb NOT NULL CHECK (jsonb_typeof(preferences) = 'object' AND octet_length(preferences::text) <= 65536),
    version     integer NOT NULL CHECK (version >= 1),
    updated_at  timestamptz NOT NULL
);

ALTER TABLE sync_projects ENABLE ROW LEVEL SECURITY;
ALTER TABLE sync_projects FORCE ROW LEVEL SECURITY;
ALTER TABLE account_preferences ENABLE ROW LEVEL SECURITY;
ALTER TABLE account_preferences FORCE ROW LEVEL SECURITY;

CREATE POLICY sync_projects_owner ON sync_projects FOR ALL
    USING (account_id = app_current_account())
    WITH CHECK (account_id = app_current_account());
CREATE POLICY account_preferences_owner ON account_preferences FOR ALL
    USING (account_id = app_current_account())
    WITH CHECK (account_id = app_current_account());

GRANT SELECT, INSERT, UPDATE, DELETE ON sync_projects TO factory_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON account_preferences TO factory_app;

-- Account erasure. Reads app.erasing_account, which the erasure transaction sets for the
-- signed-in account only.
CREATE FUNCTION app_erasing_account() RETURNS uuid
    LANGUAGE sql STABLE PARALLEL SAFE
    AS $$ SELECT NULLIF(current_setting('app.erasing_account', true), '')::uuid $$;

GRANT DELETE ON accounts TO factory_app;
GRANT DELETE ON projects TO factory_app;

CREATE POLICY projects_erase ON projects FOR DELETE USING (
    owner_account_id = app_current_account() AND owner_account_id = app_erasing_account()
);
CREATE POLICY project_members_erase ON project_members FOR DELETE USING (
    account_id = app_current_account() AND account_id = app_erasing_account()
);
