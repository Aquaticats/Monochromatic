//! What:
//!     Reads stored vector hashes,
//!     holds the vector row type,
//!     and writes one embedding answer's vectors and cost row.
//! Why:
//!     The embed command asks Voyage only for texts without a hash,
//!     and one transaction keeps every paid answer together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // embedding_store.ts
//! VectorStore.prototype.storedHashes = function (model) { ... };
//! VectorStore.prototype.recordEmbeddingAnswer = function (model, requestedAt, vectors, tokens, usDollars) { ... };
//! ```

/// Import the SQLite parameter macro.
/// What:
///     `params!` binds query values in order to the placeholders `?1`,
/// `?2` and so on.
/// Why:
///     The insert and cost-row statements bind hashes and numbers by position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: statement.run(value1, value2).
/// ```
use rusqlite::params;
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

/// Import the open store from the parent module.
/// What:
///     `VectorStore` owns the connection and path these methods extend.
/// Why:
///     The embedding methods live in this file and still belong to the store defined in `vector_store.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VectorStore } from './vector_store.ts';
/// ```
use super::VectorStore;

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
///     Storage operations for the embedding table and the row type they accept.
/// Why:
///     They live in their own file so the store's open and migration code stays under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VectorStore { /* methods added by this module */ }
/// ```
impl VectorStore {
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
                    "{}: cannot prepare the stored-vector lookup: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
        // `query` binds the model name and returns a cursor over its rows.
        let mut rows = statement.query(params![model]).map_err(|error| {
            return format!(
                "{}: cannot read stored vector hashes: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        })?;
        loop {
            // `next` advances to the next row or `None` at the end.
            let Some(row) = rows.next().map_err(|error| {
                return format!(
                    "{}: cannot read one stored vector hash: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?
            else {
                break;
            };
            let bytes: Vec<u8> = row.get(0).map_err(|error| {
                return format!(
                    "{}: cannot read a stored vector hash: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
            // `try_into` turns the blob into a fixed 32-byte SHA-256 array or gives the bytes back with the wrong length.
            let hash: [u8; 32] = bytes.try_into().map_err(|wrong_length_bytes: Vec<u8>| {
                return format!(
                    "{}: a stored vector hash is {} bytes where 32 are expected; move this database aside and run duplicate-prose {} again",
                    self.path.display(),
                    wrong_length_bytes.len(),
                    self.command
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
                "{}: cannot start the answer transaction: {error}; check that the file is writable and not locked, then run duplicate-prose {} again",
                self.path.display(),
                self.command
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
                        "{}: cannot prepare the vector insert: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                        self.path.display(),
                        self.command
                    );
                })?;
            for vector in vectors {
                // `execute` binds the model, the 32-byte hash and the 1024-byte vector blob.
                vector_insert
                    .execute(params![model, &vector.text_sha256, &vector.vector_bytes])
                    .map_err(|error| {
                        return format!(
                            "{}: cannot store one vector: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                            self.path.display(),
                            self.command
                        );
                    })?;
            }
        }
        // `text_count` is the number of texts this answer embedded.
        let text_count: i64 = i64::try_from(vectors.len()).map_err(|error| {
            return format!(
                "{}: cannot record the request's text count: {error}; report this defect and run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        })?;
        // `token_count` converts the unsigned token total to SQLite's signed integer type.
        let token_count: i64 = i64::try_from(tokens).map_err(|error| {
            return format!(
                "{}: cannot record the request's token count: {error}; report this defect and run duplicate-prose {} again",
                self.path.display(),
                self.command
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
                    "{}: cannot store the request cost row: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
        // `commit` makes the vectors and the cost row durable together.
        transaction.commit().map_err(|error| {
            return format!(
                "{}: cannot commit the answer transaction: {error}; check that the file is writable and not locked, then run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        })?;
        return Ok(());
    }

    /// What:
    ///     Streams every stored vector of one model to a visitor without holding the whole table in memory.
    /// Why:
    ///     The score command rebuilds its vector collection from these rows,
    ///     and one row's 1024 bytes are copied into the collection before the next row is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visitStoredVectors(model: string, visit: (hash: Uint8Array, bytes: Uint8Array) => void): void
    /// ```
    pub(crate) fn visit_stored_vectors<Visit>(
        &self,
        model: &str,
        mut visit: Visit,
    ) -> Result<(), String>
    where
        // What:     `Visit: FnMut([u8; 32], &[u8]) -> Result<(), String>` receives each row's hash and blob;
        //           `FnMut` lets the visitor fill its own collection as rows arrive.
        // Why:      The score command copies each row into its byte block without keeping a second copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // type Visit = (hash: Uint8Array, bytes: Uint8Array) => void;
        // ```
        Visit: FnMut([u8; 32], &[u8]) -> Result<(), String>,
    {
        if self.schema_version_value == 0 {
            return Ok(());
        }
        // `prepare` compiles the vector scan once.
        let mut statement = self
            .connection
            .prepare("SELECT text_sha256, vector FROM vectors WHERE model = ?1")
            .map_err(|error| {
                return format!(
                    "{}: cannot prepare the stored-vector scan: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
        // `query` binds the model name and returns a cursor over its rows.
        let mut rows = statement.query(params![model]).map_err(|error| {
            return format!(
                "{}: cannot read stored vectors: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        })?;
        loop {
            // `next` advances to the next row or `None` at the end.
            let Some(row) = rows.next().map_err(|error| {
                return format!(
                    "{}: cannot read one stored vector: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?
            else {
                break;
            };
            // `get` reads the 32-byte hash blob of this row.
            let hash_bytes: Vec<u8> = row.get(0).map_err(|error| {
                return format!(
                    "{}: cannot read a stored vector hash: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
            // `try_into` turns the blob into a fixed 32-byte array or reports the wrong length.
            let hash: [u8; 32] = hash_bytes.try_into().map_err(|wrong: Vec<u8>| {
                return format!(
                    "{}: a stored vector hash is {} bytes where 32 are expected; move this database aside and run duplicate-prose {} again",
                    self.path.display(),
                    wrong.len(),
                    self.command
                );
            })?;
            // `get` borrows the vector blob only for this loop iteration.
            let vector_bytes: &[u8] = row.get_ref(1).map_err(|error| {
                return format!(
                    "{}: cannot read a stored vector: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?.as_blob().map_err(|error| {
                return format!(
                    "{}: a stored vector is not a blob: {error}; move this database aside and run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
            visit(hash, vector_bytes)?;
        }
        return Ok(());
    }
}
