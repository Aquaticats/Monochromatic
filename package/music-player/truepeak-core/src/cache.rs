//! The persistent decision cache,
//! backed by SQLite through `rusqlite` (behind the `service` feature).
//!
//! One row per decision,
//! keyed by the source fingerprint and the full cache identity tuple
//! (policy,
//! meter,
//! decoder stack,
//! and schema version),
//! so a row is reused only when its whole production environment matches.
//! Writes upsert,
//! but an exact decision is never overwritten by a probe estimate for the same key,
//! because the exact decision is strictly better evidence.
//! The whole module compiles only with the `service` feature,
//! so the meter-only build never pulls SQLite.

/// What:
///      `use crate::decision::{Decision, DecisionKind};`.
///  The value stored and its tag.
/// Why:
///       Rows are read into and written from `Decision`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decision, DecisionKind } from "./decision";
/// ```
use crate::decision::{
    Decision,
    DecisionKind,
};

/// What:
///      `use crate::policy::{CacheIdentity, SCHEMA_VERSION};`.
///  The four-part identity a row must match,
///  and the current row-and-key version.
/// Why:
///       The identity supplies the non-fingerprint half of the primary key;
///  the version drives the stale-row cleanup on open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheIdentity, SCHEMA_VERSION } from "./policy";
/// ```
use crate::policy::{
    CacheIdentity,
    SCHEMA_VERSION,
};

/// What:
///      `use rusqlite::{Connection, OptionalExtension, params};`.
///  `rusqlite` is the standard synchronous Rust binding for SQLite.
///  `Connection` opens a database file and runs SQL statements;
///  `OptionalExtension` adds `.optional()` so a missing row becomes `Ok(None)` instead of an error;
///  `params!` packs values of mixed types (integers and floats) into statement parameters.
/// Why:
///       This file stores and reads decision rows synchronously on one owning thread against bundled SQLite 3,
///      with no async runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from "better-sqlite3";
/// ```
use rusqlite::{
    Connection,
    OptionalExtension,
    params,
};

/// What:
///      `use std::collections::HashSet;`.
///  A set of owned `u64` fingerprints.
/// Why:
///       `exact_fingerprints` returns every fingerprint whose decision is exact,
///  for a warming sweep's bulk skip-check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HashSet = Set<bigint>;
/// ```
use std::collections::HashSet;

/// What:
///      `use std::fmt;`.
///  The formatting module,
///  for the error `Display`.
/// Why:
///       `CacheError` renders a human message for logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no import; TS interpolates strings directly
/// ```
use std::fmt;

/// What:
///      `const CREATE_TABLE: &str = "...";`.
///  The decisions table:
///  the fingerprint and the four identity columns form the primary key.
///  `&str` (sibling `String`) is a baked-in literal.
/// Why:
///       A row is reusable only when all five key columns match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREATE_TABLE = "CREATE TABLE IF NOT EXISTS decisions (...)";
/// ```
const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS decisions (\
    fingerprint INTEGER NOT NULL, policy_id INTEGER NOT NULL, meter_id INTEGER NOT NULL, \
    decoder_stack_id INTEGER NOT NULL, schema_version INTEGER NOT NULL, kind INTEGER NOT NULL, \
    gain REAL NOT NULL, measured_peak REAL NOT NULL, duration_secs REAL NOT NULL, \
    PRIMARY KEY (fingerprint, policy_id, meter_id, decoder_stack_id, schema_version))";

/// What:
///      `const SELECT_DECISION: &str = "...";`.
///  Read the four decision columns for one exact key.
///  `&str` literal.
/// Why:
///       A cache hit returns the stored gain and its evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SELECT_DECISION = "SELECT kind, gain, ... WHERE fingerprint = ?1 AND ...";
/// ```
const SELECT_DECISION: &str = "SELECT kind, gain, measured_peak, duration_secs FROM decisions \
    WHERE fingerprint = ?1 AND policy_id = ?2 AND meter_id = ?3 AND decoder_stack_id = ?4 \
    AND schema_version = ?5";

/// What:
///      `const UPSERT_DECISION: &str = "...";`.
///  Insert or update,
///  but the `WHERE` on the update clause skips overwriting an exact row (kind 0 or 2) with a probe (kind 1).
///  `&str` literal.
/// Why:
///       An exact decision must never be downgraded to a probe estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UPSERT_DECISION = "INSERT ... ON CONFLICT(...) DO UPDATE SET ... WHERE ...";
/// ```
const UPSERT_DECISION: &str = "INSERT INTO decisions (fingerprint, policy_id, meter_id, \
    decoder_stack_id, schema_version, kind, gain, measured_peak, duration_secs) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
    ON CONFLICT (fingerprint, policy_id, meter_id, decoder_stack_id, schema_version) \
    DO UPDATE SET kind = excluded.kind, gain = excluded.gain, \
    measured_peak = excluded.measured_peak, duration_secs = excluded.duration_secs \
    WHERE NOT (decisions.kind IN (0, 2) AND excluded.kind = 1)";

/// What:
///      `const DELETE_DECISION: &str = "...";`.
///  Remove the row for one exact key,
///  across all five key columns.
///  `&str` literal.
/// Why:
///       A re-analysis drops one track's decision so the next resolve measures it again,
///  without touching any other track or identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DELETE_DECISION = "DELETE FROM decisions WHERE fingerprint = ?1 AND ...";
/// ```
const DELETE_DECISION: &str = "DELETE FROM decisions WHERE fingerprint = ?1 AND policy_id = ?2 \
    AND meter_id = ?3 AND decoder_stack_id = ?4 AND schema_version = ?5";

/// What:
///      `const SELECT_EXACT: &str = "...";`.
///  Read every fingerprint whose stored decision is exact (kind 0 short or 2 full),
///  for the identity tuple.
///  `&str` literal.
/// Why:
///       A warming sweep skips tracks that already carry an exact gain,
///  and re-scans only those with no row or a mere probe estimate (kind 1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SELECT_EXACT = "SELECT fingerprint FROM decisions WHERE ... AND kind IN (0, 2)";
/// ```
const SELECT_EXACT: &str = "SELECT fingerprint FROM decisions \
    WHERE policy_id = ?1 AND meter_id = ?2 AND decoder_stack_id = ?3 AND schema_version = ?4 \
    AND kind IN (0, 2)";

/// What:
///      `const DELETE_STALE: &str = "...";`.
///  Remove every row written under an older schema version.
///  `&str` literal.
/// Why:
///       A version bump (a new row layout,
///  or a new fingerprint hash that fills the same column) makes older rows unreachable,
///  because every read and write keys on the current version.
///  Deleting them on open stops a retired hash's rows from accumulating forever in the user's database.
///  The comparison is `<` so a newer app's rows survive a downgrade
///  and are simply never matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DELETE_STALE = "DELETE FROM decisions WHERE schema_version < ?1";
/// ```
const DELETE_STALE: &str = "DELETE FROM decisions WHERE schema_version < ?1";

/// What:
///      `pub const WRITE_BATCH_LIMIT: usize = 256;`.
///  The most rows a caller should hand to one `put_batch`.
///  `usize` is the platform's index-sized integer.
/// Why:
///       Bounds how long one commit holds the single connection,
///  so a read queued behind a write waits for at most this many upserts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WRITE_BATCH_LIMIT = 256;
/// ```
pub const WRITE_BATCH_LIMIT: usize = 256;

/// What:
///      `pub struct CacheError { pub message: String }`.
///  A `rusqlite`-free error wrapping a message.
///  `String` (sibling `&str`) owns the text past the SQLite error's life.
/// Why:
///       The public cache API does not name a `rusqlite` type,
///  so callers stay decoupled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CacheError extends Error {}
/// ```
#[derive(Debug)]
pub struct CacheError {
    /// What:
    ///      `pub message: String`.
    ///  The human-readable cause.
    /// Why:
    ///       Logged and shown;
    ///  owns its text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    pub message: String,
}

/// What:
///      `impl fmt::Display for CacheError`.
///  Render the message.
/// Why:
///       Logs and the `Error` impl below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return `true-peak cache: ${this.message}`; }
/// ```
impl fmt::Display for CacheError {
    /// Write the cache error message on one line.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "true-peak cache: {}", self.message);
    }
}

/// What:
///      `impl std::error::Error for CacheError {}`.
///  Opt into the std error trait.
/// Why:
///       Participate in `?` propagation and generic std error reporting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // CacheError extends Error
/// ```
impl std::error::Error for CacheError {}

/// What:
///      `impl From<rusqlite::Error> for CacheError`.
///  Convert a `rusqlite` error into ours.
/// Why:
///       Lets `?` on SQLite calls produce a `CacheError` without leaking the `rusqlite` type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // catch (e) { throw new CacheError(String(e)); }
/// ```
impl From<rusqlite::Error> for CacheError {
    /// Wrap a SQLite error's text.
    fn from(error: rusqlite::Error) -> CacheError {
        return CacheError {
            message: error.to_string(),
        };
    }
}

/// What:
///      `fn kind_to_int(kind: DecisionKind) -> i64`.
///  Encode the tag as a small integer.
/// Why:
///       The precedence `WHERE` compares kinds as integers (0 and 2 exact,
///  1 probe).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindToInt(kind) { return { shortFullScan: 0, probeEstimate: 1, fullScanExact: 2 }[kind]; }
/// ```
fn kind_to_int(kind: DecisionKind) -> i64 {
    // What:     `match kind { ... }`. One arm per variant; no arm discarded.
    // Why:      Fix the integer encoding the SQL precedence relies on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { case "shortFullScan": return 0; ... }
    // ```
    match kind {
        DecisionKind::ShortFullScan => return 0,
        DecisionKind::ProbeEstimate => return 1,
        DecisionKind::FullScanExact => return 2,
    }
}

/// What:
///      `fn kind_from_int(value: i64) -> Result<DecisionKind, CacheError>`.
///  Decode a stored integer back to a tag,
///  rejecting anything unexpected.
/// Why:
///       A corrupt or future row must not silently become the wrong kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindFromInt(value) { ... }
/// ```
fn kind_from_int(value: i64) -> Result<DecisionKind, CacheError> {
    // What:     `match value { 0 => Ok(...), ..., other => Err(...) }`. Map the known
    //           encodings and reject the rest.
    // Why:      Fail loudly on an unknown kind rather than guess.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (value) { case 0: return "shortFullScan"; ... default: throw new CacheError(...); }
    // ```
    match value {
        0 => return Ok(DecisionKind::ShortFullScan),
        1 => return Ok(DecisionKind::ProbeEstimate),
        2 => return Ok(DecisionKind::FullScanExact),
        other => {
            // An unknown kind is row corruption or a future schema; fail loudly.
            tracing::error!(value = other, "unknown decision kind in cache row");
            return Err(CacheError {
                message: format!("unknown decision kind {other}"),
            });
        }
    }
}

/// What:
///      `pub struct DecisionCache { conn: Connection }`.
///  An open SQLite connection to the decision database.
///  `Connection` is `Send` (safe to move to an actor thread) and not `Sync`
///  (owned and used by one thread at a time).
/// Why:
///       All reads and writes go through one connection the platform owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DecisionCache { private conn: Connection; }
/// ```
pub struct DecisionCache {
    /// What:
    ///      `conn: Connection`.
    ///  The open `rusqlite` connection.
    /// Why:
    ///       Runs the select,
    ///      upsert,
    ///      and delete statements.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// conn: Connection;
    /// ```
    conn: Connection,
}

/// What:
///      `impl DecisionCache { ... }`.
///  Open,
///  read,
///  and write behavior.
/// Why:
///       The synchronous operations the service needs from persistence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DecisionCache { open() {} get() {} put() {} putBatch() {} remove() {} exactFingerprints() {} }
/// ```
impl DecisionCache {
    /// What:
    ///      `pub fn open(path: &str) -> Result<DecisionCache, CacheError>`.
    ///  Open (or create) the database file at `path`,
    ///  enable WAL journal mode,
    ///  ensure the table exists,
    ///  and delete stale schema rows.
    /// Why:
    ///       A ready cache the service can query synchronously.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(path: string): DecisionCache { ... }
    /// ```
    pub fn open(path: &str) -> Result<DecisionCache, CacheError> {
        // What:     `let conn = Connection::open(path)?;`. Open or create the SQLite file;
        //           `?` converts a `rusqlite::Error` into `CacheError`.
        // Why:      Statements run on this single connection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const conn = new Database(path);
        // ```
        let conn = Connection::open(path)?;
        // What:     Enable write-ahead logging (matches existing `.db-wal` / `.db-shm` sidecars
        //           and keeps readers out of writers' way). In-memory databases stay in `memory`
        //           mode without error.
        // Why:      Same journal mode and crash-recovery contract as before the migration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // conn.pragma("journal_mode = WAL");
        // ```
        let journal_mode: String =
            conn.query_row("PRAGMA journal_mode = WAL", [], |row| return row.get(0))?;
        // What:     `conn.execute_batch(CREATE_TABLE)?;`. Create the table if absent.
        // Why:      Idempotent schema setup on open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // conn.exec(CREATE_TABLE);
        // ```
        conn.execute_batch(CREATE_TABLE)?;
        // What:     `let removed = conn.execute(DELETE_STALE, params![i64::from(SCHEMA_VERSION)])?;`.
        //           Delete every row written under an older schema version; `removed` is the count.
        // Why:      Rows from a retired fingerprint hash or row layout can never match again,
        //           so they are removed instead of accumulating.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removed = conn.prepare(DELETE_STALE).run(SCHEMA_VERSION).changes;
        // ```
        let removed = conn.execute(DELETE_STALE, params![i64::from(SCHEMA_VERSION)])?;
        if removed > 0 {
            tracing::info!(
                removed,
                schema_version = SCHEMA_VERSION,
                "stale decision rows removed on open"
            );
        } else {
            tracing::debug!(
                schema_version = SCHEMA_VERSION,
                "no stale decision rows on open"
            );
        }
        // The cache is open and the table ensured; record the file and active journal mode.
        tracing::debug!(path, journal_mode, "decision cache opened");
        // What:     `return Ok(DecisionCache { conn });`. Hand the ready cache back.
        // Why:      Caller owns the connection until dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DecisionCache(conn);
        // ```
        return Ok(DecisionCache {
            conn,
        });
    }

    /// What:
    ///      `pub fn get(&self, fingerprint: u64, identity: CacheIdentity) -> Result<Option<Decision>, CacheError>`.
    ///  Look up the decision for one exact key.
    ///  `&self` borrows the cache read-only.
    /// Why:
    ///       A hit lets playback apply a cached gain immediately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get(fingerprint, identity): Decision | null { ... }
    /// ```
    pub fn get(
        &self,
        fingerprint: u64,
        identity: CacheIdentity,
    ) -> Result<Option<Decision>, CacheError> {
        // What:     Prepare (or reuse from SQLite's statement cache) the point-read query.
        // Why:      Avoids re-parsing the SQL string on every lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stmt = conn.prepare(SELECT_DECISION);
        // ```
        let mut statement = self.conn.prepare_cached(SELECT_DECISION)?;
        // What:     Run the query for the five key columns (`fingerprint as i64` is a bijective
        //           bit-cast); `.optional()` turns "no matching row" into `Ok(None)`.
        // Why:      Fetch at most one row and read all four typed columns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = stmt.get(fingerprint, policyId, meterId, decoderStackId, schemaVersion);
        // ```
        let found: Option<(i64, f64, f64, f64)> = statement
            .query_row(
                params![
                    fingerprint as i64,
                    identity.policy_id as i64,
                    identity.meter_id as i64,
                    identity.decoder_stack_id as i64,
                    i64::from(identity.schema_version),
                ],
                |row| {
                    return Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?));
                },
            )
            .optional()?;
        match found {
            Some((kind_value, gain, measured_peak, duration_secs)) => {
                // A stored row for this exact key: a cache hit.
                tracing::debug!(fingerprint, "cache get hit");
                return Ok(Some(Decision {
                    kind: kind_from_int(kind_value)?,
                    gain: gain as f32,
                    measured_peak: measured_peak as f32,
                    duration_secs,
                }));
            }
            None => {
                // No row for this key: a cache miss.
                tracing::debug!(fingerprint, "cache get miss");
                return Ok(None);
            }
        }
    }

    /// What:
    ///      `pub fn put(&self, fingerprint: u64, identity: CacheIdentity, decision: &Decision) -> Result<(), CacheError>`.
    ///  Store or upgrade a decision,
    ///  never downgrading an exact row to a probe.
    ///  `&Decision` borrows it read-only.
    /// Why:
    ///       Persist a resolved decision so later plays hit the cache.
    ///  Each call is its own transaction;
    ///  a caller storing many rows at once uses `put_batch`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// put(fingerprint, identity, decision): void { ... }
    /// ```
    pub fn put(
        &self,
        fingerprint: u64,
        identity: CacheIdentity,
        decision: &Decision,
    ) -> Result<(), CacheError> {
        self.upsert(fingerprint, identity, decision)?;
        return Ok(());
    }

    /// What:
    ///      `pub fn put_batch(&self, identity: CacheIdentity, entries: &[(u64, Decision)]) -> Result<(), CacheError>`.
    ///  Store or upgrade every `(fingerprint, decision)` pair in one transaction,
    ///  with the same never-downgrade rule as `put`.
    ///  When the transaction fails,
    ///  every row is retried on its own so one bad row cannot discard its neighbours.
    /// Why:
    ///       A commit is the expensive step (one disk flush under the default durability),
    ///  so a cold sweep that stores thousands of rows pays it once per batch instead of once per row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putBatch(identity, entries): void { ... }
    /// ```
    pub fn put_batch(
        &self,
        identity: CacheIdentity,
        entries: &[(u64, Decision)],
    ) -> Result<(), CacheError> {
        // An empty batch has nothing to store and must not open a transaction.
        if entries.is_empty() {
            return Ok(());
        }
        let Err(batch_error) = self.put_batch_in_transaction(identity, entries) else {
            tracing::debug!(rows = entries.len(), "cache put batch committed");
            return Ok(());
        };
        tracing::warn!(error = %batch_error, rows = entries.len(), "cache put batch failed; retrying row by row");
        let mut failed = 0_usize;
        for (fingerprint, decision) in entries {
            if let Err(error) = self.put(*fingerprint, identity, decision) {
                failed += 1;
                tracing::warn!(error = %error, fingerprint, "cache row failed after batch failure");
            }
        }
        if failed > 0 {
            return Err(CacheError {
                message: format!("{failed} of {} rows could not be stored", entries.len()),
            });
        }
        return Ok(());
    }

    /// What:
    ///      `fn put_batch_in_transaction(&self, identity: CacheIdentity, entries: &[(u64, Decision)]) -> Result<(), CacheError>`.
    ///  Begin a transaction,
    ///  upsert every pair,
    ///  commit;
    ///  roll back when any step fails.
    /// Why:
    ///       The all-or-nothing path `put_batch` tries first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putBatchInTransaction(identity, entries) { begin(); ...; commit(); }
    /// ```
    fn put_batch_in_transaction(
        &self,
        identity: CacheIdentity,
        entries: &[(u64, Decision)],
    ) -> Result<(), CacheError> {
        // What:     `unchecked_transaction` starts a transaction on `&self` (sound because
        //           `DecisionCache` is owned by one thread and not `Sync`).
        // Why:      `put_batch` keeps the `&self` signature callers already use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tx = conn.transaction();
        // ```
        let transaction = self.conn.unchecked_transaction()?;
        for (fingerprint, decision) in entries {
            if let Err(error) = self.upsert(*fingerprint, identity, decision) {
                // The statement error is the cause worth returning; a failed rollback is logged.
                if let Err(rollback_error) = transaction.rollback() {
                    tracing::warn!(error = %rollback_error, "cache batch rollback failed");
                }
                return Err(error);
            }
        }
        transaction.commit()?;
        return Ok(());
    }

    /// What:
    ///      `fn upsert(&self, fingerprint: u64, identity: CacheIdentity, decision: &Decision) -> Result<(), CacheError>`.
    ///  Run the cached upsert statement on the connection,
    ///  inside whatever transaction is open (autocommit when none is).
    /// Why:
    ///       `put` and `put_batch` share the compiled statement and its parameter binding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// upsert(fingerprint, identity, decision): void { ... }
    /// ```
    fn upsert(
        &self,
        fingerprint: u64,
        identity: CacheIdentity,
        decision: &Decision,
    ) -> Result<(), CacheError> {
        let mut statement = self.conn.prepare_cached(UPSERT_DECISION)?;
        let affected = statement.execute(params![
            fingerprint as i64,
            identity.policy_id as i64,
            identity.meter_id as i64,
            identity.decoder_stack_id as i64,
            i64::from(identity.schema_version),
            kind_to_int(decision.kind),
            f64::from(decision.gain),
            f64::from(decision.measured_peak),
            decision.duration_secs,
        ])?;
        // The upsert ran; `affected == 0` means the precedence WHERE refused a probe downgrade.
        tracing::debug!(fingerprint, affected, applied = affected > 0, "cache put");
        return Ok(());
    }

    /// What:
    ///      `pub fn remove(&self, fingerprint: u64, identity: CacheIdentity) -> Result<bool, CacheError>`.
    ///  Delete the stored decision for one exact key,
    ///  and report whether a row was there.
    /// Why:
    ///       A re-analysis clears one track so the next resolve measures it fresh,
    ///  while every other track keeps its decision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remove(fingerprint, identity): boolean { ... }
    /// ```
    pub fn remove(
        &self,
        fingerprint: u64,
        identity: CacheIdentity,
    ) -> Result<bool, CacheError> {
        let mut statement = self.conn.prepare_cached(DELETE_DECISION)?;
        let affected = statement.execute(params![
            fingerprint as i64,
            identity.policy_id as i64,
            identity.meter_id as i64,
            identity.decoder_stack_id as i64,
            i64::from(identity.schema_version),
        ])?;
        // A removed row is logged; a miss is normal (the track was never measured).
        tracing::debug!(fingerprint, affected, "cache remove");
        return Ok(affected > 0);
    }

    /// What:
    ///      `pub fn exact_fingerprints(&self, identity: CacheIdentity) -> Result<HashSet<u64>, CacheError>`.
    ///  Collect every fingerprint whose stored decision is exact (short or full scan) for this identity.
    /// Why:
    ///       A warming sweep seeds its skip-check from this set,
    ///  so it re-scans only tracks with no decision or a mere probe estimate,
    ///  upgrading them to exact over time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exactFingerprints(identity): Set<bigint> { ... }
    /// ```
    pub fn exact_fingerprints(
        &self,
        identity: CacheIdentity,
    ) -> Result<HashSet<u64>, CacheError> {
        let mut statement = self.conn.prepare_cached(SELECT_EXACT)?;
        let rows = statement.query_map(
            params![
                identity.policy_id as i64,
                identity.meter_id as i64,
                identity.decoder_stack_id as i64,
                i64::from(identity.schema_version),
            ],
            |row| return row.get::<_, i64>(0),
        )?;
        let mut set = HashSet::new();
        for item in rows {
            let stored = item?;
            // Reverse the write-side `u64 as i64` bit-cast; the round-trip is bijective.
            set.insert(stored as u64);
        }
        return Ok(set);
    }
}

/// What:
///      `#[cfg(test)] #[path = "cache_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds of the `service` feature.
/// Why:
///       Keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cache.integration.test.ts
/// ```
#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
