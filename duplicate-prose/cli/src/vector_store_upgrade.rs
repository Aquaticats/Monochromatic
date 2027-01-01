//! What:
//!     The SQL strings and the error text that create schema version 3 and move an older file onto it.
//! Why:
//!     They live in their own file so `vector_store.rs`,
//!     which opens and migrates the file,
//!     stays under the repository code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // vector_store_upgrade.ts
//! export const SCHEMA_SQL = `CREATE TABLE ...;`;
//! export const DROP_OLD_SCORES_SQL = 'DROP TABLE IF EXISTS rerank_scores;';
//! export const UPGRADE_VECTORS_SQL = `...`;
//! export function upgradeFailure(error: Error, path: string, command: string, what: string): string { ... }
//! ```

/// What:
///     The SQL that creates every table of schema version 3.
/// Why:
///     A new database and any upgraded older database must agree on every table,
///     the ordinary rowid tables keep each vector out of overflow pages,
///     and the WITHOUT ROWID score table holds each key once with no second index to repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCHEMA_SQL = `CREATE TABLE ...;`;
/// ```
pub(super) const SCHEMA_SQL: &str = "CREATE TABLE IF NOT EXISTS vectors (
    id INTEGER PRIMARY KEY,
    model TEXT NOT NULL,
    text_sha256 BLOB NOT NULL,
    vector BLOB NOT NULL,
    UNIQUE (model, text_sha256)
);
CREATE TABLE IF NOT EXISTS requests (
    id INTEGER PRIMARY KEY,
    requested_at TEXT NOT NULL,
    model TEXT NOT NULL,
    text_count INTEGER NOT NULL,
    tokens INTEGER NOT NULL,
    us_dollars REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS rerank_score_keys (
    id INTEGER PRIMARY KEY,
    model TEXT NOT NULL,
    instruction TEXT NOT NULL,
    UNIQUE (model, instruction)
);
CREATE TABLE IF NOT EXISTS rerank_scores (
    score_key_id INTEGER NOT NULL,
    query_sha256 BLOB NOT NULL,
    document_sha256 BLOB NOT NULL,
    score REAL NOT NULL,
    PRIMARY KEY (score_key_id, query_sha256, document_sha256)
) WITHOUT ROWID;";

/// What:
///     The SQL that removes a version 2 score table before schema version 3 is created.
/// Why:
///     Old scores belong to paragraphs and to instructions this version stops asking,
///     and nothing reads them again,
///     so the upgrade leaves them out and creates the compact score tables empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DROP_OLD_SCORES_SQL = 'DROP TABLE IF EXISTS rerank_scores;';
/// ```
pub(super) const DROP_OLD_SCORES_SQL: &str = "DROP TABLE IF EXISTS rerank_scores;";

/// What:
///     The SQL that moves the version 1 vector rows into the ordinary rowid table.
/// Why:
///     Version 1 stored vectors in a WITHOUT ROWID table whose rows overflowed into large pages;
///     the upgrade copies every vector and then drops the old table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UPGRADE_VECTORS_SQL = `CREATE TABLE vectors_v2 ...; INSERT INTO vectors_v2 ...; DROP TABLE vectors; ALTER TABLE vectors_v2 RENAME TO vectors;`;
/// ```
pub(super) const UPGRADE_VECTORS_SQL: &str = "CREATE TABLE vectors_v2 (
    id INTEGER PRIMARY KEY,
    model TEXT NOT NULL,
    text_sha256 BLOB NOT NULL,
    vector BLOB NOT NULL,
    UNIQUE (model, text_sha256)
);
INSERT INTO vectors_v2 (model, text_sha256, vector)
    SELECT model, text_sha256, vector FROM vectors;
DROP TABLE vectors;
ALTER TABLE vectors_v2 RENAME TO vectors;";

/// What:
///     Formats one failed step of an older database's upgrade into schema version 3.
/// Why:
///     Every step names the same database file and next command,
///     so one helper keeps that advice in one place while each caller says which step failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function upgradeFailure(error: Error, path: string, command: string, what: string): string {
///   return `${path}: ${what}: ${error}; check that the file is intact, writable and not locked, then run duplicate-prose ${command} again`;
/// }
/// ```
pub(super) fn upgrade_failure(
    error: rusqlite::Error,
    path: &std::path::Path,
    command: &'static str,
    what: &str,
) -> String {
    return format!(
        "{}: {what}: {error}; check that the file is intact, writable and not locked, then run duplicate-prose {command} again",
        path.display()
    );
}
