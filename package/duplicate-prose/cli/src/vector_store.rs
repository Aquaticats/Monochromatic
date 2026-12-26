//! What:
//!     The versioned SQLite file that keeps each passage's vector and every embedding request's cost.
//! Why:
//!     One file survives a cut-off run,
//!     holds every answer already paid for,
//!     and lets a later run ask Voyage only for texts that have no vector yet.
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
///     and each answer's vectors and cost row must commit in one transaction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::{
    Connection,
    OpenFlags,
    params,
};
/// Import the set that holds the stored text hashes of one model.
/// What:
///     `HashSet` keeps unique values with no order;
///     its siblings `BTreeSet` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     The embedding scan asks whether a passage's hash already has a stored vector and needs no order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;
/// Import the file-system calls that create the database folder and check whether the file exists.
/// What:
///     `std::fs` is the standard library file-system module,
///     `create_dir_all` makes every missing parent folder and `exists` tests one path.
/// Why:
///     The database folder lives under the repository root and may not exist on the first run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync } from 'node:fs';
/// ```
use std::fs;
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
///     bumping this number is how a later schema extension tells older builds to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCHEMA_VERSION = 1;
/// ```
pub const SCHEMA_VERSION: i64 = 1;

/// What:
///     Finds the root folder of the Git checkout the command runs in.
/// Why:
///     The database belongs at the repository root even when the command is started from a subfolder,
///     and this repository's Git wrapper refuses a Git question asked below the root
///     (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`);
///     walking up to the nearest folder holding `.git` finds the root without that closed loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryRoot(): string {
///   let current = process.cwd();
///   while (true) {
///     if (existsSync(path.join(current, '.git'))) return current;
///     const parent = path.dirname(current);
///     if (parent === current) throw new Error('not inside a Git checkout');
///     current = parent;
///   }
/// }
/// ```
pub(crate) fn repository_root() -> Result<PathBuf, String> {
    // `current_dir` starts the walk at the folder the command was started in.
    let start: PathBuf = std::env::current_dir().map_err(|error| {
        return format!(
            "cannot read the current folder: {error}; run duplicate-prose inside the repository's Git checkout, then run it again"
        );
    })?;
    return find_repository_root_from(start.as_path());
}

/// What:
///     Walks up from one folder to the nearest folder holding a `.git` directory or file.
/// Why:
///     Stopping at the nearest `.git` handles both a main checkout (folder) and a linked worktree (file),
///     and lets a unit test check the walk from a made-up folder without changing the process folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findRepositoryRootFrom(start: string): string {
///   let candidate = start;
///   while (true) {
///     if (existsSync(path.join(candidate, '.git'))) return candidate;
///     const parent = path.dirname(candidate);
///     if (parent === candidate) throw new Error('not inside a Git checkout');
///     candidate = parent;
///   }
/// }
/// ```
pub(crate) fn find_repository_root_from(start: &Path) -> Result<PathBuf, String> {
    // `to_path_buf` owns the starting folder for the walk below.
    let mut candidate: PathBuf = start.to_path_buf();
    loop {
        if candidate.join(".git").exists() {
            return Ok(candidate);
        }
        if !candidate.pop() {
            return Err(format!(
                "{}: no folder above holds a .git entry, so this is not inside a Git checkout; run duplicate-prose inside the repository's Git checkout, then run it again",
                start.display()
            ));
        }
    }
}

/// What:
///     Builds the absolute database path at the repository root.
/// Why:
///     Every command that reads or writes vectors must find the same `.duplicate-prose.local.dir/index.sqlite`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function databasePath(): string {
///   return path.join(repositoryRoot(), DATABASE_DIRECTORY, DATABASE_FILE_NAME);
/// }
/// ```
pub(crate) fn database_path() -> Result<PathBuf, String> {
    // `root.join(...)` appends the folder and file names with the platform separator.
    let root: PathBuf = repository_root()?;
    return Ok(root.join(DATABASE_DIRECTORY).join(DATABASE_FILE_NAME));
}

/// What:
///     Checks a database's schema version against this build before any write.
/// Why:
///     A file made by a newer build must be refused and left exactly as it was,
///     so the check runs first and never changes the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureSupportedVersion(path: string, version: number): void {
///   if (version > SCHEMA_VERSION) throw new Error(`${path}: database schema version ${version} is newer than ${SCHEMA_VERSION}`);
/// }
/// ```
fn ensure_supported_version(
    path: &Path,
    version: i64,
) -> Result<(), String> {
    if version > SCHEMA_VERSION {
        return Err(format!(
            "{}: database schema version {version} is newer than this duplicate-prose supports ({SCHEMA_VERSION}); update duplicate-prose or move this database aside, then run duplicate-prose embed again",
            path.display()
        ));
    }
    if version < 0 {
        return Err(format!(
            "{}: database schema version {version} is invalid; move this database aside and run duplicate-prose embed again",
            path.display()
        ));
    }
    return Ok(());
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
) -> Result<i64, String> {
    // `query_row` runs the pragma and reads its one integer column.
    return connection
        .query_row("PRAGMA user_version", [], |row| return row.get::<_, i64>(0))
        .map_err(|error| {
            return format!(
                "{}: cannot read the database schema version: {error}; check that the file is a readable SQLite database or move it aside, then run duplicate-prose embed again",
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
///     Lookups read stored hashes before any request,
///     and one write transaction per answer keeps vectors and cost together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VectorStore {
///   connection: Connection;
///   path: string;
/// }
/// ```
pub(crate) struct VectorStore {
    /// The open SQLite connection.
    connection: Connection,
    /// The file path,
    /// named in errors so the reader knows which database to inspect.
    path: PathBuf,
    /// The schema version read when this connection opened;
    /// zero means the file has no tables yet.
    schema_version_value: i64,
}

/// What:
///     Opens and queries the versioned vector database.
/// Why:
///     The estimate reads only and creates nothing,
///     while the embedding run opens the same file for writing and initializes the first schema.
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
    /// static openExistingReadOnly(path: string): VectorStore | undefined
    /// ```
    pub(crate) fn open_existing_read_only(path: &Path) -> Result<Option<VectorStore>, String> {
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
                "{}: cannot open the database read-only: {error}; check that the file is a readable SQLite database or move it aside, then run duplicate-prose embed again",
                path.display()
            );
        })?;
        let version: i64 = schema_version(&connection, path)?;
        ensure_supported_version(path, version)?;
        return Ok(Some(VectorStore {
            connection,
            path: path.to_path_buf(),
            schema_version_value: version,
        }));
    }

    /// What:
    ///     Opens the database for writing and creates the version 1 schema when the file is new.
    /// Why:
    ///     The embedding command commits each answer only after the version check has passed,
    ///     so a newer database stays untouched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static openForWriting(path: string): VectorStore
    /// ```
    pub(crate) fn open_for_writing(path: &Path) -> Result<VectorStore, String> {
        if let Some(parent) = path.parent() {
            // `create_dir_all` makes the hidden state folder on the first run and does nothing when it exists.
            fs::create_dir_all(parent).map_err(|error| {
                return format!(
                    "{}: cannot create the database folder: {error}; check that the repository root is writable, then run duplicate-prose embed again",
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
                    "{}: cannot open the database read-only for its version check: {error}; check that the file is a readable SQLite database or move it aside, then run duplicate-prose embed again",
                    path.display()
                );
            })?;
            let existing_version: i64 = schema_version(&read_only, path)?;
            ensure_supported_version(path, existing_version)?;
        }
        // `SQLITE_OPEN_CREATE` makes the file when it does not exist yet.
        let connection: Connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|error| {
            return format!(
                "{}: cannot open the database for writing: {error}; check that the file is writable or move it aside, then run duplicate-prose embed again",
                path.display()
            );
        })?;
        let version: i64 = schema_version(&connection, path)?;
        ensure_supported_version(path, version)?;
        if version == 0 {
            // `CREATE TABLE IF NOT EXISTS` creates the two version 1 tables on the first run.
            connection
                .execute_batch(
                    "CREATE TABLE IF NOT EXISTS vectors (
                        model TEXT NOT NULL,
                        text_sha256 BLOB NOT NULL,
                        vector BLOB NOT NULL,
                        PRIMARY KEY (model, text_sha256)
                    ) WITHOUT ROWID;
                    CREATE TABLE IF NOT EXISTS requests (
                        id INTEGER PRIMARY KEY,
                        requested_at TEXT NOT NULL,
                        model TEXT NOT NULL,
                        text_count INTEGER NOT NULL,
                        tokens INTEGER NOT NULL,
                        us_dollars REAL NOT NULL
                    );",
                )
                .map_err(|error| {
                    return format!(
                        "{}: cannot create the database schema: {error}; check that the file is writable or move it aside, then run duplicate-prose embed again",
                        path.display()
                    );
                })?;
            // `pragma_update` writes SQLite's `user_version` to the schema version this build owns.
            connection
                .pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(|error| {
                    return format!(
                        "{}: cannot record the database schema version: {error}; check that the file is writable or move it aside, then run duplicate-prose embed again",
                        path.display()
                    );
                })?;
        }
        return Ok(VectorStore {
            connection,
            path: path.to_path_buf(),
            schema_version_value: version.max(SCHEMA_VERSION),
        });
    }

    /// What:
    ///     Reads every text hash stored for one model.
    /// Why:
    ///     The scan checks each passage's hash against this set so a stored text is never sent again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedHashes(model: string): Set<Uint8Array>
    /// ```
    pub(crate) fn stored_hashes(
        &self,
        model: &str,
    ) -> Result<HashSet<[u8; 32]>, String> {
        // `HashSet::new()` makes the empty result set.
        let mut hashes: HashSet<[u8; 32]> = HashSet::new();
        if self.schema_version_value == 0 {
            return Ok(hashes);
        }
        // `prepare` compiles the one lookup query once.
        let mut statement = self
            .connection
            .prepare("SELECT text_sha256 FROM vectors WHERE model = ?1")
            .map_err(|error| {
                return format!(
                    "{}: cannot prepare the stored-vector lookup: {error}; check that the database is intact or move it aside, then run duplicate-prose embed again",
                    self.path.display()
                );
            })?;
        // `query` binds the model name and returns a cursor over its rows.
        let mut rows = statement.query(params![model]).map_err(|error| {
            return format!(
                "{}: cannot read stored vector hashes: {error}; check that the database is intact or move it aside, then run duplicate-prose embed again",
                self.path.display()
            );
        })?;
        loop {
            // `next` advances to the next row or `None` at the end.
            let Some(row) = rows.next().map_err(|error| {
                return format!(
                    "{}: cannot read one stored vector hash: {error}; check that the database is intact or move it aside, then run duplicate-prose embed again",
                    self.path.display()
                );
            })?
            else {
                break;
            };
            let bytes: Vec<u8> = row.get(0).map_err(|error| {
                return format!(
                    "{}: cannot read a stored vector hash: {error}; check that the database is intact or move it aside, then run duplicate-prose embed again",
                    self.path.display()
                );
            })?;
            // `try_into` turns the blob into a fixed 32-byte SHA-256 array or gives the bytes back with the wrong length.
            let hash: [u8; 32] = bytes.try_into().map_err(|wrong_length_bytes: Vec<u8>| {
                return format!(
                    "{}: a stored vector hash is {} bytes where 32 are expected; move this database aside and run duplicate-prose embed again",
                    self.path.display(),
                    wrong_length_bytes.len()
                );
            })?;
            hashes.insert(hash);
        }
        return Ok(hashes);
    }

    /// What:
    ///     Stores one answer's vectors and its cost row in one transaction.
    /// Why:
    ///     A run cut off at any moment keeps every answer it paid for,
    ///     and no later request is sent until this transaction has committed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordEmbeddingAnswer(model: string, requestedAt: string, vectors: StoredVector[], tokens: number, usDollars: number): void
    /// ```
    pub(crate) fn record_embedding_answer(
        &mut self,
        model: &str,
        requested_at: &str,
        vectors: &[StoredVector],
        tokens: u64,
        us_dollars: f64,
    ) -> Result<(), String> {
        // `transaction()` starts one SQLite transaction that commits or rolls back as a unit.
        let transaction = self.connection.transaction().map_err(|error| {
            return format!(
                "{}: cannot start the answer transaction: {error}; check that the file is writable and not locked, then run duplicate-prose embed again",
                self.path.display()
            );
        })?;
        // The block drops the prepared statement before the transaction is committed.
        {
            // `prepare` compiles the vector insert once for all entries of this answer.
            let mut vector_insert = transaction
                .prepare(
                    "INSERT OR REPLACE INTO vectors (model, text_sha256, vector) VALUES (?1, ?2, ?3)",
                )
                .map_err(|error| {
                    return format!(
                        "{}: cannot prepare the vector insert: {error}; check that the database is intact or move it aside, then run duplicate-prose embed again",
                        self.path.display()
                    );
                })?;
            for vector in vectors {
                // `execute` binds the model, the 32-byte hash and the 1024-byte vector blob.
                vector_insert
                    .execute(params![model, &vector.text_sha256, &vector.vector_bytes])
                    .map_err(|error| {
                        return format!(
                            "{}: cannot store one vector: {error}; check that the database is intact or move it aside, then run duplicate-prose embed again",
                            self.path.display()
                        );
                    })?;
            }
        }
        // `text_count` is the number of texts this answer embedded.
        let text_count: i64 = i64::try_from(vectors.len()).map_err(|error| {
            return format!(
                "{}: cannot record the request's text count: {error}; report this defect and run duplicate-prose embed again",
                self.path.display()
            );
        })?;
        // `token_count` converts the unsigned token total to SQLite's signed integer type.
        let token_count: i64 = i64::try_from(tokens).map_err(|error| {
            return format!(
                "{}: cannot record the request's token count: {error}; report this defect and run duplicate-prose embed again",
                self.path.display()
            );
        })?;
        // `execute` writes the request row with its time, model, text count, tokens and dollars.
        transaction
            .execute(
                "INSERT INTO requests (requested_at, model, text_count, tokens, us_dollars) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![requested_at, model, text_count, token_count, us_dollars],
            )
            .map_err(|error| {
                return format!(
                    "{}: cannot store the request cost row: {error}; check that the database is intact or move it aside, then run duplicate-prose embed again",
                    self.path.display()
                );
            })?;
        // `commit` makes the vectors and the cost row durable together.
        transaction.commit().map_err(|error| {
            return format!(
                "{}: cannot commit the answer transaction: {error}; check that the file is writable and not locked, then run duplicate-prose embed again",
                self.path.display()
            );
        })?;
        return Ok(());
    }
}

/// What:
///     The unit controls of schema version handling and database paths.
/// Why:
///     They check the refusal rule without a real newer database file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // vector_store.test.ts
/// ```
#[cfg(test)]
#[path = "vector_store_tests.rs"]
mod tests;
