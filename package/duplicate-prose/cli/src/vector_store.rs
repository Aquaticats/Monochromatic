//! What:
//!     The versioned SQLite file that keeps each passage's vector,
//!     each reranker score and every request's cost,
//!     and opens,
//!     upgrades or refuses the file.
//! Why:
//!     One file survives a cut-off run,
//!     holds every answer already paid for,
//!     and lets a later run ask Voyage only for texts or pairs that have no stored answer yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // vector_store.ts
//! // const databasePath = path.join(repositoryRoot(), '.duplicate-prose.local.dir', 'index.sqlite');
//! ```

/// Import the SQLite connection and its parameter macro.
/// What:
///     `rusqlite` wraps the SQLite C library;
///     `Connection` is one open database handle,
///     `OpenFlags` chooses read-only or read-write and whether to create,
///     and `params!` binds query values in order.
///     Its sibling `Transaction` is an open transaction on a connection.
/// Why:
///     The version check must open a newer database read-only and leave it alone,
///     each answer's vectors and cost row must commit in one transaction,
///     and the version 1 to 2 upgrade must move rows atomically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::{
    Connection,
    OpenFlags,
};
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a file-system path and `PathBuf` owns one;
///     their siblings are `&str` and `String`,
/// which are text and not OS paths.
/// Why:
///     The store keeps the database path to name it in errors and accepts a borrowed path from callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the span type for how long SQLite may wait on a busy database.
/// What:
///     `std::time::Duration` is a length of time;
///     its sibling `Instant` is a point on the monotonic clock.
/// Why:
///     The busy wait is one named span passed to SQLite's busy handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     How long one connection waits when another process holds the database busy.
/// Why:
///     Several worktrees share the main checkout's database and two runs can meet;
///     the brief says a busy database waits and goes on.
///     The one-second score commit batch (`SCORE_COMMIT_BATCH_WAIT`) is the work another run
///     usually holds the lock for,
///     and sixty seconds bounds a stuck holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUSY_WAIT_TIMEOUT_MS = 60_000;
/// ```
pub(crate) const BUSY_WAIT_TIMEOUT: Duration = Duration::from_secs(60);

/// What:
///     The folder under the repository root that holds local duplicate-prose state.
/// Why:
///     It is one hidden local folder,
///     ignored by Git through the `.gitignore` pattern `*.local.*`,
///     and the database file lives inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATABASE_DIRECTORY = '.duplicate-prose.local.dir';
/// ```
pub const DATABASE_DIRECTORY: &str = ".duplicate-prose.local.dir";

/// What:
///     The SQLite file's name inside `DATABASE_DIRECTORY`.
/// Why:
///     The brief names the one file `.duplicate-prose.local.dir/index.sqlite`,
///     so later neighbour search and reranking open the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATABASE_FILE_NAME = 'index.sqlite';
/// ```
pub const DATABASE_FILE_NAME: &str = "index.sqlite";

/// What:
///     The schema version this build reads and writes,
///     stored in SQLite's `user_version`.
/// Why:
///     A database made by a newer build has a higher number and is refused before any write;
///     version 2 uses an ordinary rowid table for vectors so a vector keeps its bytes compact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCHEMA_VERSION = 2;
/// ```
pub const SCHEMA_VERSION: i64 = 2;

/// What:
///     The SQL that creates every table of schema version 2.
/// Why:
///     A new database and an upgraded version 1 database must agree on every table,
///     and the ordinary rowid tables keep each vector and score out of overflow pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCHEMA_SQL = `CREATE TABLE ...;`;
/// ```
const SCHEMA_SQL: &str = "CREATE TABLE IF NOT EXISTS vectors (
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
CREATE TABLE IF NOT EXISTS rerank_scores (
    id INTEGER PRIMARY KEY,
    model TEXT NOT NULL,
    instruction TEXT NOT NULL,
    query_sha256 BLOB NOT NULL,
    document_sha256 BLOB NOT NULL,
    score REAL NOT NULL,
    UNIQUE (model, instruction, query_sha256, document_sha256)
);";

/// What:
///     The SQL that moves the version 1 vector rows into the version 2 ordinary table.
/// Why:
///     Version 1 stored vectors in a WITHOUT ROWID table whose rows overflowed into large pages;
///     the upgrade copies every vector and then drops the old table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UPGRADE_VECTORS_SQL = `CREATE TABLE vectors_v2 ...; INSERT INTO vectors_v2 ...; DROP TABLE vectors; ALTER TABLE vectors_v2 RENAME TO vectors;`;
/// ```
const UPGRADE_VECTORS_SQL: &str = "CREATE TABLE vectors_v2 (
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
///     The instruction beside the journal and synchronous pragmas.
/// Why:
///     The disks here are often busy and each commit of SQLite waits for the disk;
///     write-ahead logging with `synchronous=NORMAL` lets one writer commit answers of several
///     requests at once without paying a full disk wait each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JOURNAL_PRAGMAS = ['PRAGMA journal_mode = WAL', 'PRAGMA synchronous = NORMAL'];
/// ```
const JOURNAL_PRAGMAS: &str = "PRAGMA synchronous = NORMAL";

/// What:
///     Builds the absolute database path in the main checkout.
/// Why:
///     Every command that reads or writes vectors must find the same `.duplicate-prose.local.dir/index.sqlite`,
///     from every worktree of the repository,
///     so that nothing is paid for twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function databasePath(): string {
///   return path.join(mainCheckoutOf(repositoryRoot()), DATABASE_DIRECTORY, DATABASE_FILE_NAME);
/// }
/// ```
pub(crate) fn database_path() -> Result<PathBuf, String> {
    let checkout: PathBuf = crate::tracked_files::repository_root()?;
    // `.as_path()` lends the path, because the lookup only reads it.
    let main: PathBuf = crate::tracked_files::main_checkout_of(checkout.as_path())?;
    // `main.join(...)` appends the folder and file names with the platform separator.
    return Ok(main.join(DATABASE_DIRECTORY).join(DATABASE_FILE_NAME));
}

/// What:
///     Checks a database's schema version against this build before any write.
/// Why:
///     A file made by a newer build must be refused and left exactly as it was,
///     so the check runs first and never changes the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureSupportedVersion(path: string, version: number, command: string): void {
///   if (version > SCHEMA_VERSION) throw new Error(`${path}: database schema version ${version} is newer than ${SCHEMA_VERSION}`);
/// }
/// ```
fn ensure_supported_version(
    path: &Path,
    version: i64,
    command: &'static str,
) -> Result<(), String> {
    if version > SCHEMA_VERSION {
        return Err(format!(
            "{}: database schema version {version} is newer than this duplicate-prose supports ({SCHEMA_VERSION}); update duplicate-prose or move this database aside, then run duplicate-prose {command} again",
            path.display()
        ));
    }
    if version < 0 {
        return Err(format!(
            "{}: database schema version {version} is invalid; move this database aside and run duplicate-prose {command} again",
            path.display()
        ));
    }
    return Ok(());
}

/// What:
///     Sets SQLite's busy timeout on one open connection.
/// Why:
///     A second run can find another run's transaction in progress;
///     SQLite then retries instead of failing at once with a busy error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setBusyTimeout(connection: Connection): void { connection.busyTimeout(60_000); }
/// ```
fn set_busy_timeout(
    connection: &Connection,
    path: &Path,
    command: &'static str,
) -> Result<(), String> {
    // `busy_timeout` installs SQLite's own retry handler for the named span.
    return connection.busy_timeout(BUSY_WAIT_TIMEOUT).map_err(|error| {
        return format!(
            "{}: cannot set the database busy wait: {error}; check that the file is a usable SQLite database or move it aside, then run duplicate-prose {command} again",
            path.display()
        );
    });
}

/// What:
///     Answers whether SQLite refused because another connection holds a lock.
/// Why:
///     Only locked and busy refusals are retried;
///     every other error stops at once with its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDatabaseBusy(error: Error): boolean { return error.code === SQLITE_BUSY || error.code === SQLITE_LOCKED; }
/// ```
fn is_database_busy(error: &rusqlite::Error) -> bool {
    // `matches!` checks the error variant without opening a match expression.
    return matches!(
        error,
        rusqlite::Error::SqliteFailure(failure, _message)
            if failure.code == rusqlite::ErrorCode::DatabaseBusy
                || failure.code == rusqlite::ErrorCode::DatabaseLocked
    );
}

/// What:
///     Reads SQLite's `user_version` from one open connection.
/// Why:
///     Both the read-only version check and the write connection need the same query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function schemaVersion(connection: Connection): number {
///   return connection.prepare('PRAGMA user_version').get().user_version;
/// }
/// ```
fn schema_version(
    connection: &Connection,
    path: &Path,
    command: &'static str,
) -> Result<i64, String> {
    // `query_row` runs the pragma and reads its one integer column.
    return connection
        .query_row("PRAGMA user_version", [], |row| return row.get::<_, i64>(0))
        .map_err(|error| {
            return format!(
                "{}: cannot read the database schema version: {error}; check that the file is a readable SQLite database or move it aside, then run duplicate-prose {command} again",
                path.display()
            );
        });
}

/// What:
///     One vector ready to store with the hash of its passage text.
/// Why:
///     The request transaction pairs each validated vector with the hash of the text it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredVector = { textSha256: Uint8Array; vectorBytes: Uint8Array };
/// ```
pub(crate) struct StoredVector {
    /// The 32-byte SHA-256 of the passage text this vector belongs to.
    pub text_sha256: [u8; 32],
    /// The 1024 signed bytes from `Vectors::bytes_of`,
    /// kept as unsigned bytes for SQLite's blob type.
    pub vector_bytes: Vec<u8>,
}

/// What:
///     One open SQLite database with its path for error messages.
/// Why:
///     Lookups read stored hashes and scores before any request,
///     and one write transaction per answer keeps vectors and cost together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VectorStore {
///   connection: Connection;
///   path: string;
///   command: string;
/// }
/// ```
pub(crate) struct VectorStore {
    /// The open SQLite connection,
    /// lent to the store extension modules beside this file.
    pub(crate) connection: Connection,
    /// The file path,
    /// named in errors so the reader knows which database to inspect.
    pub(crate) path: PathBuf,
    /// The schema version read when this connection opened;
    /// zero means the file has no tables yet.
    pub(crate) schema_version_value: i64,
    /// The command name printed in diagnostics,
    /// `embed` or `score`.
    pub(crate) command: &'static str,
}

/// What:
///     Opens and queries the versioned vector database.
/// Why:
///     The estimate reads only and creates nothing,
///     while a paid run opens the same file for writing,
///     upgrades version 1 and initializes the first schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VectorStore { /* methods below */ }
/// ```
impl VectorStore {
    /// What:
    ///     Opens an existing database read-only and refuses one newer than this build.
    /// Why:
    ///     `--estimate` needs stored hashes without creating or changing any file,
    ///     and even a missing file must be a valid empty store.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static openExistingReadOnly(path: string, command: string): VectorStore | undefined
    /// ```
    pub(crate) fn open_existing_read_only(
        path: &Path,
        command: &'static str,
    ) -> Result<Option<VectorStore>, String> {
        if !path.exists() {
            // `None` says no database file exists yet, so every text lacks a vector.
            return Ok(None);
        }
        // `SQLITE_OPEN_READ_ONLY` guarantees this connection cannot change the file.
        let connection: Connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|error| {
            return format!(
                "{}: cannot open the database read-only: {error}; check that the file is a readable SQLite database or move it aside, then run duplicate-prose {command} again",
                path.display()
            );
        })?;
        // `set_busy_timeout` makes this read-only connection wait for another run's transaction.
        set_busy_timeout(&connection, path, command)?;
        let version: i64 = schema_version(&connection, path, command)?;
        ensure_supported_version(path, version, command)?;
        return Ok(Some(VectorStore {
            connection,
            path: path.to_path_buf(),
            schema_version_value: version,
            command,
        }));
    }

    /// What:
    ///     Retries one database open or setup call while SQLite reports that another process holds it busy.
    /// Why:
    ///     The busy timeout covers table statements but not `PRAGMA journal_mode = WAL`,
    ///     which SQLite refuses at once with `database is locked` while another connection writes.
    ///     Several worktrees share one database,
    ///     so a run that meets another waits and goes on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function retryWhileBusy<T>(attempt: () => T, path: string, command: string): T {
    ///   const deadline = Date.now() + BUSY_WAIT_TIMEOUT_MS;
    ///   for (;;) { try { return attempt(); } catch (error) { if (!isBusy(error) || Date.now() >= deadline) throw error; sleep(100); } }
    /// }
    /// ```
    fn retry_while_busy<Attempt, Value>(
        mut attempt: Attempt,
        path: &Path,
        command: &'static str,
        what: &str,
    ) -> Result<Value, String>
    where
        // `FnMut` lets the caller's closure build a fresh connection or statement on every try.
        Attempt: FnMut() -> Result<Value, rusqlite::Error>,
    {
        // `Instant::now()` starts the retry deadline.
        let deadline = std::time::Instant::now() + BUSY_WAIT_TIMEOUT;
        loop {
            match attempt() {
                Ok(value) => return Ok(value),
                Err(error) => {
                    // `is_database_busy` recognizes SQLite's locked and busy codes.
                    let busy: bool = is_database_busy(&error);
                    if !busy || std::time::Instant::now() >= deadline {
                        return Err(format!(
                            "{}: {what}: {error}; check that the file is writable and not locked by a stuck process, then run duplicate-prose {command} again",
                            path.display()
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }

    /// What:
    ///     Opens the database for writing,
    ///     applying write-ahead logging,
    ///     creating schema version 2 when the file is new and upgrading version 1 in place.
    /// Why:
    ///     The embedding and score commands commit answers only after the version check has passed,
    ///     while a version 1 file keeps every vector and cost row and gets compact vectors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static openForWriting(path: string, command: string): VectorStore
    /// ```
    pub(crate) fn open_for_writing(
        path: &Path,
        command: &'static str,
    ) -> Result<VectorStore, String> {
        if let Some(parent) = path.parent() {
            // `create_dir_all` makes the hidden state folder on the first run and does nothing when it exists.
            std::fs::create_dir_all(parent).map_err(|error| {
                return format!(
                    "{}: cannot create the database folder: {error}; check that the repository root is writable, then run duplicate-prose {command} again",
                    parent.display()
                );
            })?;
        }
        if path.exists() {
            // Check the existing version read-only before opening a connection that could write.
            let read_only: Connection = Connection::open_with_flags(
                path,
                OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )
            .map_err(|error| {
                return format!(
                    "{}: cannot open the database read-only for its version check: {error}; check that the file is a readable SQLite database or move it aside, then run duplicate-prose {command} again",
                    path.display()
                );
            })?;
            // `set_busy_timeout` makes the read-only version check wait for another run's transaction.
            set_busy_timeout(&read_only, path, command)?;
            let existing_version: i64 = schema_version(&read_only, path, command)?;
            ensure_supported_version(path, existing_version, command)?;
        }
        // `SQLITE_OPEN_CREATE` makes the file when it does not exist yet.
        let mut connection: Connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|error| {
            return format!(
                "{}: cannot open the database for writing: {error}; check that the file is writable or move it aside, then run duplicate-prose {command} again",
                path.display()
            );
        })?;
        // `set_busy_timeout` lets this writer wait when another process holds the database busy.
        set_busy_timeout(&connection, path, command)?;
        // `retry_while_busy` retries the journal setup because the pragma returns at once while another connection writes.
        Self::retry_while_busy(
            || {
                // `PRAGMA journal_mode = WAL` needs the write lock, so it waits for the other process here.
                let _mode: String =
                    connection.query_row("PRAGMA journal_mode = WAL", [], |row| {
                        return row.get::<_, String>(0);
                    })?;
                return Ok(());
            },
            path,
            command,
            "cannot set write-ahead logging",
        )?;
        let version: i64 = schema_version(&connection, path, command)?;
        ensure_supported_version(path, version, command)?;
        Self::retry_while_busy(
            || return connection.execute_batch(JOURNAL_PRAGMAS),
            path,
            command,
            "cannot set synchronous=NORMAL",
        )?;
        if version == 0 {
            // `CREATE TABLE IF NOT EXISTS` creates the three version 2 tables on the first run.
            Self::retry_while_busy(
                || {
                    connection.execute_batch(SCHEMA_SQL)?;
                    return connection.pragma_update(None, "user_version", SCHEMA_VERSION);
                },
                path,
                command,
                "cannot create the database schema",
            )?;
        } else if version == 1 {
            // The migration and the new score table commit together, so a stop at any moment leaves version 1 whole.
            let transaction = connection.transaction().map_err(|error| {
                return format!(
                    "{}: cannot start the schema version 2 upgrade: {error}; check that the file is writable and not locked, then run duplicate-prose {command} again",
                    path.display()
                );
            })?;
            transaction.execute_batch(UPGRADE_VECTORS_SQL).map_err(|error| {
                return format!(
                    "{}: cannot move the version 1 vectors into the version 2 table: {error}; check that the file is intact or move it aside, then run duplicate-prose {command} again",
                    path.display()
                );
            })?;
            transaction.execute_batch(SCHEMA_SQL).map_err(|error| {
                return format!(
                    "{}: cannot create the version 2 score table: {error}; check that the file is intact or move it aside, then run duplicate-prose {command} again",
                    path.display()
                );
            })?;
            transaction
                .pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(|error| {
                    return format!(
                        "{}: cannot record the schema version 2 upgrade: {error}; check that the file is intact or move it aside, then run duplicate-prose {command} again",
                        path.display()
                    );
                })?;
            transaction.commit().map_err(|error| {
                return format!(
                    "{}: cannot commit the schema version 2 upgrade: {error}; check that the file is writable and not locked, then run duplicate-prose {command} again",
                    path.display()
                );
            })?;
            // `VACUUM` gives the freed pages of the old table back; it is crash-safe and runs after the commit.
            connection.execute_batch("VACUUM").map_err(|error| {
                return format!(
                    "{}: cannot compact the database after the version 2 upgrade: {error}; check that the disk has free space and the file is not locked, then run duplicate-prose {command} again",
                    path.display()
                );
            })?;
        }
        return Ok(VectorStore {
            connection,
            path: path.to_path_buf(),
            schema_version_value: SCHEMA_VERSION,
            command,
        });
    }
}

/// What:
///     The embedding-table access methods that live beside the open logic.
/// Why:
///     One file owns row writes for one table family so no source file grows past the repository line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // embedding_store.ts declares methods on VectorStore.
/// ```
#[path = "embedding_store.rs"]
pub(crate) mod embedding_store;
/// What:
///     The rerank-score table access methods that live beside the open logic.
/// Why:
///     Score lookups and batch writes need a prepared statement and one transaction for several answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rerank_store.ts declares methods on VectorStore.
/// ```
#[path = "rerank_store.rs"]
pub(crate) mod rerank_store;
/// What:
///     The unit controls of schema version handling and database paths.
/// Why:
///     They check the refusal rule and the compact vector rows without a real newer database file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // vector_store.test.ts
/// ```
#[cfg(test)]
#[path = "vector_store_tests.rs"]
mod tests;
