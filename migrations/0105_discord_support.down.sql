-- 0105_discord_support (down).
DROP TABLE IF EXISTS support_reads;
ALTER TABLE sync_projects DROP COLUMN IF EXISTS support_state_updated_at, DROP COLUMN IF EXISTS support_state;
DROP TABLE IF EXISTS discord_link_states;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS avatar_color text CHECK (avatar_color IN
    ('red', 'orange', 'amber', 'green', 'teal', 'blue', 'indigo', 'purple', 'pink', 'slate'));
ALTER TABLE accounts DROP CONSTRAINT IF EXISTS accounts_sharing_needs_discord,
    DROP COLUMN IF EXISTS support_sharing, DROP COLUMN IF EXISTS discord_linked_at,
    DROP COLUMN IF EXISTS discord_username, DROP COLUMN IF EXISTS discord_user_id;
