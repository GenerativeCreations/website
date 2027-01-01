-- Follow-along email list. Plain SQL so it ports to Postgres (and into upfund v2) unchanged.
CREATE TABLE IF NOT EXISTS subscribers (
  email      TEXT PRIMARY KEY,         -- trimmed + lowercased by the worker
  source     TEXT NOT NULL,            -- which surface captured it: 'bar' | 'popup'
  created_at TEXT NOT NULL             -- ISO-8601 UTC
);
