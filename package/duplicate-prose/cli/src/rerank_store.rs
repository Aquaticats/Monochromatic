//! What:
//!     Reads stored reranker scores by model,
//!     instruction and both text hashes through the small key table that stores each model
//!     and instruction once,
//!     and writes several rerank answers and their cost rows in one transaction.
//! Why:
//!     A score stays when files move and is asked again only when a text changes,
//!     and one writer thread commits several requests at once so a power loss costs at most a second.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rerank_store.ts
//! class ScoreLookup { score(model, instruction, querySha256, documentSha256): number | undefined }
//! VectorStore.prototype.recordRerankBatch = function (answers, freeScores) { ... };
//! ```

/// Import the borrow type of the prepared statement.
/// What:
///     `Statement<'connection>` borrows the connection while the lookup statement lives;
///     its sibling `Connection` owns the database handle.
/// Why:
///     Preparing the score lookup once avoids compiling the same SQL for every candidate pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a cached prepared statement.
/// ```
use rusqlite::Statement;
/// Import the SQLite parameter macro and optional-row extension.
/// What:
///     `params!` binds query values in order;
///     `OptionalExtension::optional` turns the no-row error into `None`.
/// Why:
///     A missing stored score is a normal answer,
/// not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: statement.get(...) returns undefined when no row matches.
/// ```
use rusqlite::{
    OptionalExtension,
    params,
};

/// Import the open store from the parent module.
/// What:
///     `VectorStore` owns the connection and path these methods extend.
/// Why:
///     The lookup and batch write live beside the schema that creates `rerank_scores`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VectorStore } from './vector_store.ts';
/// ```
use super::VectorStore;
/// Import the set that answers whether a text was compared.
/// What:
///     `HashSet` keeps each value once with no order;
///     its sibling `BTreeSet` keeps sorted order.
/// Why:
///     The report asks for every current passage whether its text is in the set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;

/// What:
///     One directional reranker score ready to store.
/// Why:
///     A score is keyed by the key row holding the model and instruction and by the SHA-256 of the query text and document text in the direction asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredScore = { model: string; instruction: string; querySha256: Uint8Array; documentSha256: Uint8Array; score: number };
/// ```
pub(crate) struct StoredScore {
    /// The reranker model name that produced the score.
    pub model: &'static str,
    /// The instruction prepended to the query,
    /// empty for the first model.
    pub instruction: &'static str,
    /// The SHA-256 of the query passage text.
    pub query_sha256: [u8; 32],
    /// The SHA-256 of the document passage text.
    pub document_sha256: [u8; 32],
    /// The relevance score Voyage returned.
    pub score: f64,
}

/// What:
///     One paid rerank request's scores and its cost row.
/// Why:
///     The writer thread receives several of these and commits their scores and cost rows together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankAnswerRecord = { model: string; instruction: string; requestedAt: string; querySha256: Uint8Array; documentScores: [Uint8Array, number][]; tokens: number; usDollars: number };
/// ```
pub(crate) struct RerankAnswerRecord {
    /// The reranker model name of this request.
    pub model: &'static str,
    /// The instruction prepended to the query,
    /// empty for the first model.
    pub instruction: &'static str,
    /// The ISO 8601 time the request was sent.
    pub requested_at: String,
    /// The SHA-256 of the query passage text.
    pub query_sha256: [u8; 32],
    /// Each document hash with its returned score in request document order.
    pub document_scores: Vec<([u8; 32], f64)>,
    /// The real token count Voyage reported.
    pub tokens: u64,
    /// The US dollars this request cost from the model's price row.
    pub us_dollars: f64,
}

/// What:
///     One prepared lookup of stored directional rerank scores.
/// Why:
///     Candidate pair checks ask for up to four stored scores per pair,
///     so preparing the query once keeps the whole pass fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScoreLookup { score(model, instruction, querySha256, documentSha256): number | undefined }
/// ```
pub(crate) struct ScoreLookup<'connection> {
    /// The prepared `SELECT score FROM rerank_scores ...` statement.
    statement: Statement<'connection>,
    /// The path named in error messages.
    path: std::path::PathBuf,
    /// The command name printed in error messages.
    command: &'static str,
}

/// What:
///     Prepares and runs the stored-score lookup.
/// Why:
///     The score command needs the same key rule in estimate and real runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScoreLookup { /* methods below */ }
/// ```
impl ScoreLookup<'_> {
    /// What:
    ///     Returns one stored directional score when the key matches.
    /// Why:
    ///     A missing row means Voyage must be asked for this direction,
    ///     while a present row means the answer is already paid for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// score(model: string, instruction: string, querySha256: Uint8Array, documentSha256: Uint8Array): number | undefined
    /// ```
    pub(crate) fn score(
        &mut self,
        model: &str,
        instruction: &str,
        query_sha256: &[u8; 32],
        document_sha256: &[u8; 32],
    ) -> Result<Option<f64>, String> {
        // `query_row(...).optional()` returns `Some(score)` or `None` when no row matches.
        return self
            .statement
            .query_row(
                params![model, instruction, query_sha256, document_sha256],
                |row| return row.get::<_, f64>(0),
            )
            .optional()
            .map_err(|error| {
                return format!(
                    "{}: cannot read a stored rerank score: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            });
    }
}

/// What:
///     Rerank-score storage operations on the open store.
/// Why:
///     They live in their own file so the store's open and migration code stays under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VectorStore { /* methods added by this module */ }
/// ```
impl VectorStore {
    /// What:
    ///     Prepares the stored-score lookup on this connection.
    /// Why:
    ///     A version 1 or 2 file predates the version 3 score tables,
    ///     so its lookup answers `None` for every key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepareScoreLookup(): ScoreLookup | undefined
    /// ```
    pub(crate) fn prepare_score_lookup(&self) -> Result<Option<ScoreLookup<'_>>, String> {
        if self.schema_version_value < 3 {
            // `None` says the database predates the version 3 score tables, so no score is stored yet.
            return Ok(None);
        }
        // `prepare` compiles the key lookup once for every candidate pair.
        let statement = self
            .connection
            .prepare(
                "SELECT score FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2) AND query_sha256 = ?3 AND document_sha256 = ?4",
            )
            .map_err(|error| {
                return format!(
                    "{}: cannot prepare the stored-score lookup: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
        return Ok(Some(ScoreLookup {
            statement,
            path: self.path.clone(),
            command: self.command,
        }));
    }

    /// What:
    ///     Hands over the averaged score of every two texts that a model scored in both directions.
    /// Why:
    ///     The report needs all of them once,
    ///     which one ordered pass over the table answers in seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visitAverageScores(model: string, instruction: string, visit: (first: Uint8Array, second: Uint8Array, average: number) => void): void
    /// ```
    pub(crate) fn visit_average_scores<Visit>(
        &self,
        model: &str,
        instruction: &str,
        mut visit: Visit,
    ) -> Result<(), String>
    where
        // `FnMut` is a function that may change what it captured, here the caller's lists.
        Visit: FnMut([u8; 32], [u8; 32], f64),
    {
        // Version 1 and 2 databases store no version 3 score rows, so there is nothing to visit.
        if self.schema_version_value < 3 {
            return Ok(());
        }
        // One closure builds the message for each of the failures of this query.
        let failed = |error: rusqlite::Error| -> String {
            return format!(
                "{}: cannot read the stored rerank scores: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        };
        let mut statement = self
            .connection
            .prepare(
                "SELECT forward.query_sha256, forward.document_sha256, (forward.score + backward.score) / 2
                 FROM rerank_scores AS forward
                 JOIN rerank_scores AS backward
                   ON backward.score_key_id = forward.score_key_id
                  AND backward.query_sha256 = forward.document_sha256
                  AND backward.document_sha256 = forward.query_sha256
                 WHERE forward.score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2)
                   AND forward.query_sha256 < forward.document_sha256",
            )
            .map_err(failed)?;
        let mut rows = statement
            .query(params![model, instruction])
            .map_err(failed)?;
        while let Some(row) = rows.next().map_err(failed)? {
            let first: [u8; 32] = row.get(0).map_err(failed)?;
            let second: [u8; 32] = row.get(1).map_err(failed)?;
            let average: f64 = row.get(2).map_err(failed)?;
            visit(first, second, average);
        }
        return Ok(());
    }

    /// What:
    ///     Answers which texts a model was asked about as the query.
    /// Why:
    ///     `score` asks about every passage it compares,
    ///     so a text that is not in this set was never compared.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queriesOf(model: string, instruction: string): Set<Uint8Array>
    /// ```
    pub(crate) fn queries_of(
        &self,
        model: &str,
        instruction: &str,
    ) -> Result<HashSet<[u8; 32]>, String> {
        let mut queries: HashSet<[u8; 32]> = HashSet::new();
        if self.schema_version_value < 3 {
            return Ok(queries);
        }
        let failed = |error: rusqlite::Error| -> String {
            return format!(
                "{}: cannot read which texts have rerank scores: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        };
        let mut statement = self
            .connection
            .prepare(
                "SELECT DISTINCT query_sha256 FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2)",
            )
            .map_err(failed)?;
        let mut rows = statement
            .query(params![model, instruction])
            .map_err(failed)?;
        while let Some(row) = rows.next().map_err(failed)? {
            queries.insert(row.get(0).map_err(failed)?);
        }
        return Ok(queries);
    }

    /// What:
    ///     Writes several rerank answers,
    ///     their cost rows and any free scores in one transaction.
    /// Why:
    ///     One writer thread gathers answers for at most a second and commits them together,
    ///     so a busy disk does not wait once per request and a power loss costs at most that second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordRerankBatch(answers: RerankAnswerRecord[], freeScores: StoredScore[]): void
    /// ```
    pub(crate) fn record_rerank_batch(
        &mut self,
        answers: &[RerankAnswerRecord],
        free_scores: &[StoredScore],
    ) -> Result<(), String> {
        if answers.is_empty() && free_scores.is_empty() {
            return Ok(());
        }
        // `transaction()` starts one SQLite transaction that commits or rolls back as a unit.
        let transaction = self.connection.transaction().map_err(|error| {
            return format!(
                "{}: cannot start the rerank answer transaction: {error}; check that the file is writable and not locked, then run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        })?;
        // The block drops the prepared statements before the transaction is committed.
        {
            // `prepare` compiles the key insert once for every model and instruction in the batch.
            let mut key_insert = transaction
                .prepare(
                    "INSERT OR IGNORE INTO rerank_score_keys (model, instruction) VALUES (?1, ?2)",
                )
                .map_err(|error| {
                    return format!(
                        "{}: cannot prepare the rerank score key insert: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                        self.path.display(),
                        self.command
                    );
                })?;
            // `prepare` compiles the score insert once for every score in the batch.
            let mut score_insert = transaction
                .prepare(
                    "INSERT OR REPLACE INTO rerank_scores (score_key_id, query_sha256, document_sha256, score) VALUES ((SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2), ?3, ?4, ?5)",
                )
                .map_err(|error| {
                    return format!(
                        "{}: cannot prepare the rerank score insert: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                        self.path.display(),
                        self.command
                    );
                })?;
            for free_score in free_scores {
                // `execute` stores the model and instruction key if the table does not hold it yet.
                key_insert
                    .execute(params![free_score.model, free_score.instruction])
                    .map_err(|error| {
                        return format!(
                            "{}: cannot store a free rerank score's key: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                            self.path.display(),
                            self.command
                        );
                    })?;
                // `execute` binds the key row and the score of one equal-text pair.
                score_insert
                    .execute(params![
                        free_score.model,
                        free_score.instruction,
                        &free_score.query_sha256,
                        &free_score.document_sha256,
                        free_score.score
                    ])
                    .map_err(|error| {
                        return format!(
                            "{}: cannot store one free rerank score: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                            self.path.display(),
                            self.command
                        );
                    })?;
            }
            for answer in answers {
                // `execute` stores this answer's model and instruction key if it is not in the table yet.
                key_insert
                    .execute(params![answer.model, answer.instruction])
                    .map_err(|error| {
                        return format!(
                            "{}: cannot store a rerank answer's key: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                            self.path.display(),
                            self.command
                        );
                    })?;
                for (document_sha256, score) in &answer.document_scores {
                    // `execute` binds one directional score of this answer and its key row.
                    score_insert
                        .execute(params![
                            answer.model,
                            answer.instruction,
                            &answer.query_sha256,
                            document_sha256,
                            score
                        ])
                        .map_err(|error| {
                            return format!(
                                "{}: cannot store one rerank score: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                                self.path.display(),
                                self.command
                            );
                        })?;
                }
            }
        }
        // `prepare` compiles the one request cost-row insert for the whole batch.
        let mut request_insert = transaction
            .prepare(
                "INSERT INTO requests (requested_at, model, text_count, tokens, us_dollars) VALUES (?1, ?2, ?3, ?4, ?5)",
            )
            .map_err(|error| {
                return format!(
                    "{}: cannot prepare the rerank request insert: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
        for answer in answers {
            // `text_count` is the number of documents this rerank request scored.
            let text_count: i64 = i64::try_from(answer.document_scores.len()).map_err(|error| {
                return format!(
                    "{}: cannot record the rerank request's document count: {error}; report this defect and run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
            // `token_count` converts the unsigned token total to SQLite's signed integer type.
            let token_count: i64 = i64::try_from(answer.tokens).map_err(|error| {
                return format!(
                    "{}: cannot record the rerank request's token count: {error}; report this defect and run duplicate-prose {} again",
                    self.path.display(),
                    self.command
                );
            })?;
            // `execute` writes one request row with its time, model, document count, tokens and dollars.
            request_insert
                .execute(params![
                    answer.requested_at,
                    answer.model,
                    text_count,
                    token_count,
                    answer.us_dollars
                ])
                .map_err(|error| {
                    return format!(
                        "{}: cannot store the rerank request cost row: {error}; check that the database is intact or move it aside, then run duplicate-prose {} again",
                        self.path.display(),
                        self.command
                    );
                })?;
        }
        // Drop the statement before commit so the transaction is not busy.
        drop(request_insert);
        // `commit` makes every score and cost row of this batch durable together.
        transaction.commit().map_err(|error| {
            return format!(
                "{}: cannot commit the rerank answer transaction: {error}; check that the file is writable and not locked, then run duplicate-prose {} again",
                self.path.display(),
                self.command
            );
        })?;
        return Ok(());
    }
}

/// What:
///     The unit controls of the version 3 rerank score writes and reads.
/// Why:
///     They check the compact key table and the lookups without a real Voyage request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rerank_store.test.ts
/// ```
#[cfg(test)]
#[path = "rerank_store_tests.rs"]
mod tests;
