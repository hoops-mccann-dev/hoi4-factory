-- 0103_account_profile (up): an avatar colour for the account profile (D-403).
--
-- The colour is one name from a fixed palette, so no picture is ever stored. NULL means the
-- person has not chosen one, and each client then derives a colour from the account id.
-- The display name already exists (0100) and becomes editable through PATCH /account/profile.
ALTER TABLE accounts ADD COLUMN avatar_color text
    CHECK (avatar_color IS NULL OR avatar_color IN
        ('red', 'orange', 'amber', 'green', 'teal', 'blue', 'indigo', 'purple', 'pink', 'slate'));
