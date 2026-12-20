-- 0106_social_signin (down).
DROP TABLE IF EXISTS oauth_handoffs;
DROP TABLE IF EXISTS oauth_signin_states;
ALTER TABLE accounts DROP CONSTRAINT IF EXISTS accounts_has_credential;
ALTER TABLE accounts DROP COLUMN IF EXISTS google_sub;
ALTER TABLE accounts DROP COLUMN IF EXISTS discord_signin;
ALTER TABLE accounts ADD CONSTRAINT accounts_has_credential
    CHECK (password_hash IS NOT NULL OR github_user_id IS NOT NULL);
