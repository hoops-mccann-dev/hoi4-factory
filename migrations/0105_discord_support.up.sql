-- 0105_discord_support (up): the Discord link, consent to support sharing, the per-project
-- support state and the log of the support bot's reads.
--
-- The Discord link sits on the account row (account-level, outside row-level security, like
-- github_user_id). One Discord user belongs to at most one account. support_sharing is the one
-- consent switch and can only be on while a Discord user is linked.
-- discord_link_states holds the hash of each single-use OAuth state, bound to the account and
-- session that started the link. support_state is written by Setup per synced project and does
-- not change the project's version. support_reads is tenant data under forced row-level
-- security. The avatar colour choice is dropped (issue 24): the clients show the picture only.
ALTER TABLE accounts
    ADD COLUMN discord_user_id   text UNIQUE CHECK (discord_user_id ~ '^[0-9]{1,32}$'),
    ADD COLUMN discord_username  text CHECK (char_length(discord_username) <= 64),
    ADD COLUMN discord_linked_at timestamptz,
    ADD COLUMN support_sharing   boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT accounts_sharing_needs_discord CHECK (NOT support_sharing OR discord_user_id IS NOT NULL);
ALTER TABLE accounts DROP COLUMN avatar_color;

CREATE TABLE discord_link_states (
    state_hash bytea PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    session_id uuid NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    expires_at timestamptz NOT NULL
);
CREATE INDEX discord_link_states_expires_idx ON discord_link_states (expires_at);
CREATE INDEX discord_link_states_account_idx ON discord_link_states (account_id);
CREATE INDEX discord_link_states_session_idx ON discord_link_states (session_id);
GRANT SELECT, INSERT, UPDATE, DELETE ON discord_link_states TO factory_app;

ALTER TABLE sync_projects
    ADD COLUMN support_state jsonb CHECK (support_state IS NULL OR jsonb_typeof(support_state) = 'object'),
    ADD COLUMN support_state_updated_at timestamptz;

CREATE TABLE support_reads (
    id         bigserial PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    read_at    timestamptz NOT NULL,
    context    text CHECK (char_length(context) <= 200),
    projects   integer NOT NULL
);
CREATE INDEX support_reads_account_idx ON support_reads (account_id, id DESC);
ALTER TABLE support_reads ENABLE ROW LEVEL SECURITY;
ALTER TABLE support_reads FORCE ROW LEVEL SECURITY;
CREATE POLICY support_reads_owner ON support_reads FOR ALL
    USING (account_id = app_current_account())
    WITH CHECK (account_id = app_current_account());
GRANT SELECT, INSERT, UPDATE, DELETE ON support_reads TO factory_app;
GRANT USAGE ON SEQUENCE support_reads_id_seq TO factory_app;
