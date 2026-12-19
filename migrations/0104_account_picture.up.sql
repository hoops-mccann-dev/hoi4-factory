-- 0104_account_picture (up): a small profile picture per account (D-403).
--
-- The client crops and scales the picture. The server accepts only a still PNG, JPEG or WebP
-- of at most 64 KiB and 1024 x 1024 pixels, checked by reading the file itself. The bytes are
-- tenant data: row-level security is enabled and forced and keys on app.account_id like
-- account_preferences (0102). accounts.picture_version says whether a picture exists and
-- changes with every upload, so clients can cache the picture by version.
CREATE TABLE account_pictures (
    account_id   uuid PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    content_type text NOT NULL CHECK (content_type IN ('image/png', 'image/jpeg', 'image/webp')),
    bytes        bytea NOT NULL CHECK (octet_length(bytes) BETWEEN 1 AND 65536),
    version      bigint NOT NULL CHECK (version >= 1),
    updated_at   timestamptz NOT NULL
);

ALTER TABLE account_pictures ENABLE ROW LEVEL SECURITY;
ALTER TABLE account_pictures FORCE ROW LEVEL SECURITY;
CREATE POLICY account_pictures_owner ON account_pictures FOR ALL
    USING (account_id = app_current_account())
    WITH CHECK (account_id = app_current_account());
GRANT SELECT, INSERT, UPDATE, DELETE ON account_pictures TO factory_app;

ALTER TABLE accounts ADD COLUMN picture_version bigint CHECK (picture_version IS NULL OR picture_version >= 1);
