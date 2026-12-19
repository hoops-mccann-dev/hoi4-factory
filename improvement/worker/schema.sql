-- D1 schema of the improvement loop ingest Worker. No address and no time of day is stored.
CREATE TABLE IF NOT EXISTS records (
  seq INTEGER PRIMARY KEY AUTOINCREMENT,
  record_id TEXT NOT NULL UNIQUE,
  install_id TEXT NOT NULL,
  received_day TEXT NOT NULL,
  body TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS records_install_id ON records (install_id);
CREATE INDEX IF NOT EXISTS records_received_day ON records (received_day);
