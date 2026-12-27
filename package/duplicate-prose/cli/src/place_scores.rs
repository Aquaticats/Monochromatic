//! What:
//!     Loads the stored directional scores of the three scoring steps into memory in one pass
//!     and answers the pair evaluator's lookups from those maps.
//! Why:
//!     The report reads about 700,000 statement scores at once,
//!     so one query per statement would be far slower than one pass over the score table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placeScores.ts
//! // const scores = loadStoredPlaceScores(store);
//! // scores.storedScore(model, instruction, querySha256, documentSha256): number | undefined
//! ```

/// Import the map that finds one directional score by its two text hashes.
/// What:
///     `HashMap` finds a value by its key with no order;
///     its sibling `BTreeMap` keeps sorted order.
/// Why:
///     The evaluator asks for each statement score by the query and document hashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, number>().
/// ```
use std::collections::HashMap;

/// Import the pair evaluator's score source trait.
/// What:
///     `ScoreSource` is the lookup shape `evaluate_place_pair` calls;
///     its siblings are one SQLite lookup and this in-memory map.
/// Why:
///     Report evaluates thousands of pairs from the same loaded score maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoreSource } from './placeResult.ts';
/// ```
use crate::place_result::ScoreSource;
/// Import the reranker model names and both instructions.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name steps 3 to 5,
///     `RERANK_INSTRUCTION_ONCE` names steps 3 and 4,
///     and `RERANK_INSTRUCTION_SAYS` names step 5;
///     their siblings are the request limits.
/// Why:
///     Each loaded map holds the scores stored under one exact model and instruction key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION_ONCE, RERANK_INSTRUCTION_SAYS, RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL } from './rerankApi.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
};
/// Import the SQLite store that holds the score rows.
/// What:
///     `VectorStore` owns the read-only connection the one-pass reader visits;
///     its sibling `ScoreLookup` reads one directional row at a time.
/// Why:
///     The report opens the store once and loads every score map from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;

/// What:
///     The three score-step tables in memory,
///     each keyed by the query text hash and document text hash of one stored direction.
/// Why:
///     The pair evaluator reads all three steps from these maps without a SQLite query per statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredPlaceScores = {
///   liteOnce: Map<[Uint8Array, Uint8Array], number>;
///   instructedOnce: Map<[Uint8Array, Uint8Array], number>;
///   says: Map<[Uint8Array, Uint8Array], number>;
/// };
/// ```
pub(crate) struct StoredPlaceScores {
    /// The step 3 `rerank-3-lite` `once` scores stored in both directions.
    pub(crate) lite_once: HashMap<([u8; 32], [u8; 32]), f64>,
    /// The step 4 `rerank-2.5` `once` scores stored in both directions.
    pub(crate) instructed_once: HashMap<([u8; 32], [u8; 32]), f64>,
    /// The `rerank-3-lite` `says` statement scores of step 5.
    pub(crate) says: HashMap<([u8; 32], [u8; 32]), f64>,
}

/// What:
///     Loads all stored directions of the three score steps in one pass each.
/// Why:
///     The report needs every score of the three steps at once,
///     and one pass per model and instruction avoids one query per statement.
///
/// # Errors
///
/// Returns a message naming the database when a score row cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadStoredPlaceScores(store: VectorStore | undefined): StoredPlaceScores
/// ```
pub(crate) fn load_stored_place_scores(
    store: Option<&VectorStore>
) -> Result<StoredPlaceScores, String> {
    // `HashMap::new()` starts the empty lite once score map.
    let mut lite_once: HashMap<([u8; 32], [u8; 32]), f64> = HashMap::new();
    // `HashMap::new()` starts the empty instructed once score map.
    let mut instructed_once: HashMap<([u8; 32], [u8; 32]), f64> = HashMap::new();
    // `HashMap::new()` starts the empty says statement score map.
    let mut says: HashMap<([u8; 32], [u8; 32]), f64> = HashMap::new();
    let Some(open) = store else {
        // Without a database file every score map stays empty, which means every pair is missing.
        return Ok(StoredPlaceScores {
            lite_once,
            instructed_once,
            says,
        });
    };
    lite_once = open.load_scores(RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE)?;
    instructed_once = open.load_scores(RERANK_INSTRUCTED_MODEL, RERANK_INSTRUCTION_ONCE)?;
    says = open.load_scores(RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS)?;
    // `Ok` wraps the three loaded tables as the success result.
    return Ok(StoredPlaceScores {
        lite_once,
        instructed_once,
        says,
    });
}

/// What:
///     Answers the pair evaluator's directional lookups from the loaded score maps.
/// Why:
///     One trait object lets the evaluator read the bulk report table and the single-pair SQLite lookup alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StoredPlaceScores implements ScoreSource { ... }
/// ```
impl ScoreSource for StoredPlaceScores {
    /// What:
    ///     Looks up one stored directional score under the asked model and instruction.
    /// Why:
    ///     The evaluator asks exactly for the three scoring steps and treats a missing map entry as missing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedScore(model, instruction, querySha256, documentSha256) {
    ///   const table = selectTable(model, instruction);
    ///   return table?.get(pairKey(querySha256, documentSha256));
    /// }
    /// ```
    fn stored_score(
        &mut self,
        model: &str,
        instruction: &str,
        query_sha256: &[u8; 32],
        document_sha256: &[u8; 32],
    ) -> Result<Option<f64>, String> {
        let key: ([u8; 32], [u8; 32]) = (*query_sha256, *document_sha256);
        let table: &HashMap<([u8; 32], [u8; 32]), f64> =
            if model == RERANK_LITE_MODEL && instruction == RERANK_INSTRUCTION_ONCE {
                &self.lite_once
            } else if model == RERANK_INSTRUCTED_MODEL && instruction == RERANK_INSTRUCTION_ONCE {
                &self.instructed_once
            } else if model == RERANK_LITE_MODEL && instruction == RERANK_INSTRUCTION_SAYS {
                &self.says
            } else {
                // An unknown key has no stored score in these three tables.
                return Ok(None);
            };
        // `get` returns the stored score or `None` when this direction was not stored.
        return Ok(table.get(&key).copied());
    }
}
