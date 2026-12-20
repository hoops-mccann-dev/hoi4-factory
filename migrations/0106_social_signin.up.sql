-- 0106_social_signin (up): sign-in and sign-up through Discord, Google and GitHub.
--
-- google_sub is Google's stable user id, on the account row like github_user_id and
-- discord_user_id. One Google user belongs to at most one account.
-- oauth_signin_states holds the hash of each single-use OAuth state for ten minutes, with the
-- PKCE verifier the token exchange needs. A website flow is bound to the browser that started
-- it (browser_hash, the hash of a cookie nonce). An app flow names the loopback or allowed
-- redirect that receives the hand-over code and the app's own S256 challenge. A link flow names
-- the signed-in account and session that started it.
-- oauth_handoffs holds the hash of each single-use hand-over code for five minutes. Redeeming it
-- with the app's verifier issues the session, so no session token is ever stored here.
-- An account needs a way to sign in: a password or any provider identity.
ALTER TABLE accounts
    ADD COLUMN google_sub text UNIQUE CHECK (char_length(google_sub) BETWEEN 1 AND 255),
    -- Whether the linked Discord user may sign in: true only when it was attached through a
    -- browser-bound flow. Links made by the older /account/discord route stay link-only.
    ADD COLUMN discord_signin boolean NOT NULL DEFAULT false,
    DROP CONSTRAINT accounts_has_credential,
    ADD CONSTRAINT accounts_has_credential CHECK (password_hash IS NOT NULL
        OR github_user_id IS NOT NULL OR google_sub IS NOT NULL OR discord_user_id IS NOT NULL);

CREATE TABLE oauth_signin_states (
    state_hash      bytea PRIMARY KEY,
    provider        text NOT NULL CHECK (provider IN ('discord', 'google', 'github')),
    pkce_verifier   text NOT NULL CHECK (char_length(pkce_verifier) BETWEEN 43 AND 128),
    browser_hash    bytea,
    app_redirect    text CHECK (char_length(app_redirect) <= 512),
    app_challenge   text CHECK (char_length(app_challenge) = 43),
    return_to       text CHECK (char_length(return_to) <= 512),
    link_account_id uuid REFERENCES accounts (id) ON DELETE CASCADE,
    link_session_id uuid REFERENCES sessions (id) ON DELETE CASCADE,
    expires_at      timestamptz NOT NULL,
    CONSTRAINT oauth_signin_states_one_mode CHECK (
        (browser_hash IS NOT NULL AND app_redirect IS NULL AND app_challenge IS NULL)
        OR (browser_hash IS NULL AND app_redirect IS NOT NULL AND app_challenge IS NOT NULL
            AND link_account_id IS NULL)),
    CONSTRAINT oauth_signin_states_link_pair CHECK ((link_account_id IS NULL) = (link_session_id IS NULL))
);
CREATE INDEX oauth_signin_states_expires_idx ON oauth_signin_states (expires_at);
CREATE INDEX oauth_signin_states_account_idx ON oauth_signin_states (link_account_id);
CREATE INDEX oauth_signin_states_session_idx ON oauth_signin_states (link_session_id);
GRANT SELECT, INSERT, UPDATE, DELETE ON oauth_signin_states TO factory_app;

CREATE TABLE oauth_handoffs (
    code_hash     bytea PRIMARY KEY,
    account_id    uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    app_challenge text NOT NULL CHECK (char_length(app_challenge) = 43),
    expires_at    timestamptz NOT NULL
);
CREATE INDEX oauth_handoffs_expires_idx ON oauth_handoffs (expires_at);
CREATE INDEX oauth_handoffs_account_idx ON oauth_handoffs (account_id);
GRANT SELECT, INSERT, UPDATE, DELETE ON oauth_handoffs TO factory_app;
