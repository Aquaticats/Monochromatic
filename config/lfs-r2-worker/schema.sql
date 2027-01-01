-- Tables of the monochromatic-lfs-index D1 database. Both statements are idempotent, so
-- one `wrangler d1 execute --file schema.sql` creates whichever table a deploy is missing.

-- Presence index: one row per oid stored in the R2 bucket.
-- A row means the object exists; a missing row proves nothing, so the Worker confirms
-- misses against R2.
CREATE TABLE IF NOT EXISTS present (oid TEXT PRIMARY KEY) WITHOUT ROWID;

-- Per-machine write credentials: one row per client allowed to upload
-- (doc/troubleshooting/lfs-credential-in-url.md, option B).
-- The Basic user name is `id` and the Basic password is the token; only the SHA-256 hex
-- of the token is stored, so this table and any backup of it hold nothing usable.
-- `scope` is `write` today, because reads stay anonymous. `expires` and `revoked` are
-- NULL while a row stands; the Worker refuses a row that is past `expires` or that
-- carries any text in `revoked`.
-- Rows are written by `wrangler d1 execute` from the package's `client:add` and
-- `client:revoke` tasks; there is no endpoint that writes them.
CREATE TABLE IF NOT EXISTS clients (
  id TEXT PRIMARY KEY,
  label TEXT NOT NULL,
  scope TEXT NOT NULL,
  hash TEXT NOT NULL,
  created TEXT NOT NULL,
  expires TEXT,
  revoked TEXT
) WITHOUT ROWID;
