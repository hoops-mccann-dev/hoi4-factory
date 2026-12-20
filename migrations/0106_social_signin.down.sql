-- 0106_social_signin (down).
DROP TABLE IF EXISTS oauth_handoffs;
DROP TABLE IF EXISTS oauth_signin_states;
ALTER TABLE accounts DROP COLUMN IF EXISTS google_sub;
