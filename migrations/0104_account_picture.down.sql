-- 0104_account_picture (down).
ALTER TABLE accounts DROP COLUMN IF EXISTS picture_version;
DROP TABLE IF EXISTS account_pictures;
