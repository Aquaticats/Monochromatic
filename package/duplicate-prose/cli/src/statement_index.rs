//! What:
//!     Holds every statement of every listed place once,
//!     keyed by the hash of its text,
//!     with its word count and Voyage token estimate.
//! Why:
//!     Step 5 of "The method for places" asks each statement against the places it is compared with,
//!     and keeping one owned copy per distinct statement means a pair never copies a statement's text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statementIndex.ts
//! // const index = buildStatementIndex(placeIndex);
//! ```

/// Import the hash helper that keys each statement by its text.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of one UTF-8 text;
///     its sibling in the crate is the same hash used for place texts.
/// Why:
///     A statement score is stored under the hash of the statement's text and the hash of the place,
///     so the index needs the same digest the score store uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
/// Import the place index whose texts are cut into statements.
/// What:
///     `PlaceIndex` holds every listed place position and its text;
///     its sibling `PlacePosition` holds one place's facts.
/// Why:
///     The statement index is built in the same place order as the place index so indexes line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex } from './scoringIndex.ts';
/// ```
use crate::scoring_index::PlaceIndex;
/// Import the statement cut and record.
/// What:
///     `statements_of_place` cuts one place's text into sentences with short sentences glued to a neighbour,
///     and `Statement` carries the statement's text and word count;
///     its sibling `StatementIndex` is this file's lookup table.
/// Why:
///     Step 5 sends the exact statements that `statements.rs` defines and weighs them by those word counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementsOfPlace, type Statement } from './statements.ts';
/// ```
use crate::statements::{
    Statement,
    statements_of_place,
};
/// Import the text token estimator.
/// What:
///     `estimated_tokens_for_text` estimates Voyage tokens from the Unicode character count;
///     its sibling is the stored real token count of an answer.
/// Why:
///     Statement requests are split under Voyage's token limits from this estimate,
///     and the estimate is computed once when the statement enters the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { estimatedTokensForText } from './voyageApi.ts';
/// ```
use crate::voyage_api::estimated_tokens_for_text;
/// Import the map that finds an existing statement by its text hash.
/// What:
///     `HashMap` finds a value by key in constant time and keeps no order;
///     its sibling `BTreeMap` keeps sorted order.
/// Why:
///     Two places or two paragraphs can hold the same statement text,
///     and the map shares one indexed statement and one owned text between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, number>().
/// ```
use std::collections::HashMap;

/// What:
///     One distinct statement text with everything a request and a score lookup need.
/// Why:
///     The statement's text is owned once by the index,
///     and its hash,
///     word count and token estimate are computed once however many pairs use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexedStatement = { text: string; textSha256: Uint8Array; estimatedTokens: number };
/// ```
pub(crate) struct IndexedStatement {
    /// The statement's trimmed text,
    /// owned once by the index.
    pub text: String,
    /// The 32-byte SHA-256 of `text`,
    /// which is the query hash every statement score is stored under.
    pub text_sha256: [u8; 32],
    /// The estimate of the statement's Voyage tokens used to size statement requests.
    pub estimated_tokens: usize,
}

/// What:
///     Every listed place's statement ids and word count,
///     with one shared entry for each distinct statement text.
/// Why:
///     Planning and scoring step 5 need each place's statements,
///     the shorter place by word count,
///     and one owned text per distinct statement instead of one per pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StatementIndex = { statements: IndexedStatement[]; byPlace: number[][]; placeWordCounts: number[] };
/// ```
pub(crate) struct StatementIndex {
    /// One entry per distinct statement text,
    /// in first-seen order.
    pub statements: Vec<IndexedStatement>,
    /// The statement ids of each place,
    /// indexed like the place index positions.
    pub by_place: Vec<Vec<usize>>,
    /// The whitespace-separated word count of each place text,
    /// indexed like the place index positions.
    pub place_word_counts: Vec<usize>,
}

/// What:
///     Cuts every listed place into statements and shares equal statement texts.
/// Why:
///     Step 5 asks a statement against every place it is compared with,
///     so a text that stands in several places or statements is stored and token-estimated once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildStatementIndex(index: PlaceIndex): StatementIndex {
///   const statements = [];
///   const byHash = new Map();
///   const byPlace = [];
///   const placeWordCounts = [];
///   for (const position of index.positions) {
///     const ids = [];
///     for (const statement of statementsOfPlace(position.text)) {
///       const hash = hashOfText(statement.text);
///       let id = byHash.get(hash);
///       if (id === undefined) {
///         id = statements.length;
///         statements.push({ text: statement.text, wordCount: statement.wordCount, textSha256: hash, estimatedTokens: estimatedTokensForText(statement.text) });
///         byHash.set(hash, id);
///       }
///       ids.push(id);
///     }
///     byPlace.push(ids);
///     placeWordCounts.push(position.text.split(/\s+/).filter(Boolean).length);
///   }
///   return { statements, byPlace, placeWordCounts };
/// }
/// ```
pub(crate) fn build_statement_index(index: &PlaceIndex) -> StatementIndex {
    // `Vec::new()` collects one entry per distinct statement text.
    let mut statements: Vec<IndexedStatement> = Vec::new();
    // `HashMap::new()` maps a statement text hash to its entry index.
    let mut by_hash: HashMap<[u8; 32], usize> = HashMap::new();
    // `Vec::with_capacity` reserves one statement id list per listed place.
    let mut by_place: Vec<Vec<usize>> = Vec::with_capacity(index.positions.len());
    // `Vec::with_capacity` reserves one word count per listed place.
    let mut place_word_counts: Vec<usize> = Vec::with_capacity(index.positions.len());
    for position in index.positions.iter() {
        let cut: Vec<Statement> = statements_of_place(position.text.as_str());
        // `Vec::with_capacity` reserves one statement id per statement of this place.
        let mut ids: Vec<usize> = Vec::with_capacity(cut.len());
        for statement in cut {
            let hash: [u8; 32] = hash_of_text(statement.text.as_str());
            let existing: Option<&usize> = by_hash.get(&hash);
            if let Some(id) = existing {
                // `*id` copies the entry index out of the shared map for this place's list.
                ids.push(*id);
                continue;
            }
            let id: usize = statements.len();
            let estimated: usize = estimated_tokens_for_text(statement.text.as_str());
            statements.push(IndexedStatement {
                text: statement.text,
                text_sha256: hash,
                estimated_tokens: estimated,
            });
            by_hash.insert(hash, id);
            ids.push(id);
        }
        by_place.push(ids);
        let words: usize = position.text.split_whitespace().count();
        place_word_counts.push(words);
    }
    return StatementIndex {
        statements,
        by_place,
        place_word_counts,
    };
}

/// What:
///     The unit controls of cutting every place into a shared statement index.
/// Why:
///     They check equal statement texts share one owned entry,
///     each place keeps its own id list,
///     and the word count used for the shorter place is the place text's count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // statement-index.test.ts
/// ```
#[cfg(test)]
#[path = "statement_index_tests.rs"]
mod tests;
