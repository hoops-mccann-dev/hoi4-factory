-- 0107_assistant_context (up): the last place a signed-in person was in the web/app assistant,
-- kept per account so the support bot can pick up the same help in Discord without the person
-- repeating themselves.
--
-- Only written while support_sharing is on and a Discord user is linked (the same consent that
-- lets the bot read the setup state). It holds the six bounded context fields the assistant
-- already accepts (surface, page, step, project_id, app_version, os, last_error), at most 100
-- characters each, and when it was last seen. Cleared when sharing is turned off, when Discord
-- is unlinked or changed, when an unverified-email reset drops the link, and with the account
-- row on deletion. It sits on the account row (account-level, outside row-level security, like
-- the Discord link itself).
ALTER TABLE accounts
    ADD COLUMN assistant_context jsonb
        CONSTRAINT accounts_assistant_context_object
        CHECK (assistant_context IS NULL OR jsonb_typeof(assistant_context) = 'object'),
    ADD CONSTRAINT accounts_assistant_context_size
        CHECK (assistant_context IS NULL OR octet_length(assistant_context::text) <= 2048),
    ADD COLUMN assistant_context_at timestamptz;
