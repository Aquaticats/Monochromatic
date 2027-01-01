//! What:
//!     Plans and groups the step 5 statement questions:
//!     which statements of a pair's shorter and longer place still lack a stored `says` score,
//!     and how one statement's documents fit into Voyage rerank requests.
//! Why:
//!     Step 5 asks each statement against every place it is compared with,
//!     one request per statement where the limits allow,
//!     and a statement's text is held once in the statement index rather than once per pair.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statementPlan.ts
//! // planStatementDirections(index, statements, pairs, lookup, includeUnknown): StatementPlan
//! // buildStatementTasks(index, statements, directions, model, instruction): RerankTask[]
//! ```

/// Import the map and set used to group and deduplicate statement directions.
/// What:
///     `HashMap` groups document places under each statement,
///     and `HashSet` keeps each statement-and-place question once;
///     their siblings are `BTreeMap` and `BTreeSet`,
///     which keep sorted order.
/// Why:
///     One request lists every place a statement must still be compared with,
///     and a statement asked against a place already stored is never asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<number, number[]>() and new Set<string>().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// Import what answers stored scores.
/// What:
///     `ScoreSource` is anything that answers a stored directional score or `None`,
///     the database file or a table read into memory.
/// Why:
///     The plan asks which scores are missing and does not care where they are read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoreSource } from './placeResult.ts';
/// ```
use crate::place_result::ScoreSource;
/// Import the rule cut-offs that decide which pairs reach step 5.
/// What:
///     `PLACE_RULE_FIRST_PASS_LITE_AT_LEAST` is 0.62 and `PLACE_RULE_SECOND_PASS_AT_LEAST` is 0.54.
/// Why:
///     Step 5 runs only on pairs whose higher step 3 and step 4 scores reach both cut-offs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PLACE_RULE_FIRST_PASS_LITE_AT_LEAST, PLACE_RULE_SECOND_PASS_AT_LEAST } from './placeRule.ts';
/// ```
use crate::place_rule::{
    PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
    PLACE_RULE_SECOND_PASS_AT_LEAST,
};
/// Import the choice of how stored scores are read.
/// What:
///     `score_source_for` answers from memory for many pairs and from the file for a few.
/// Why:
///     A plan over the whole repository asks for hundreds of thousands of scores,
///     and one for a small change asks for a handful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scoreSourceFor } from './placeScores.ts';
/// ```
use crate::place_scores::score_source_for;
/// Import the rerank contract constants used by statement questions.
/// What:
///     `MAX_RERANK_QUERY_TOKENS` marks a too-long query,
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the models,
///     and both instructions name the stored score keys;
///     their siblings are the request document and token limits.
/// Why:
///     The planner reads the same keys the score command stores and sizes the same requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_RERANK_QUERY_TOKENS, RERANK_INSTRUCTION_ONCE, RERANK_INSTRUCTION_SAYS, RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL } from './rerankApi.ts';
/// ```
use crate::rerank_api::{
    MAX_RERANK_QUERY_TOKENS,
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
};
/// Import the place and candidate pair records.
/// What:
///     `PlaceIndex` holds each place text and hash,
///     and `CandidatePair` names the two place indexes of a pair;
///     their sibling `PlacePosition` holds one place's facts.
/// Why:
///     The planner finds each place's hash,
///     token estimate and text for a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PlaceIndex } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PlaceIndex,
};
/// Import the rerank task record and request range splitter.
/// What:
///     `RerankTask` holds one request's model,
///     instruction,
///     query and documents,
///     `RerankQuery` names a place or statement query,
///     and `split_document_ranges` keeps a request under Voyage's limits;
///     their siblings are the token sum helpers.
/// Why:
///     Statement tasks go through the same worker loop and splitting as place tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { splitDocumentRanges, type RerankQuery, type RerankTask } from './scoringRequests.ts';
/// ```
use crate::scoring_requests::{
    RerankQuery,
    RerankTask,
    split_document_ranges,
};
/// Import the statement index type.
/// What:
///     `StatementIndex` shares each distinct statement text once and keeps each place's statement ids;
///     its sibling `IndexedStatement` holds one statement's text and hash.
/// Why:
///     Statement tasks name statement ids so no pair copies or owns the statement text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::StatementIndex;
/// Import the store opener for a fresh read-only connection.
/// What:
///     `VectorStore::open_existing_read_only` opens the database without changing it;
///     its sibling `open_for_writing` writes answers.
/// Why:
///     Planning reads committed scores from a fresh connection after each phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the shared Voyage text token estimator.
/// What:
///     `estimated_tokens_for_text` estimates Voyage tokens from Unicode characters;
///     its sibling is the real returned token count.
/// Why:
///     An instructed statement query adds the instruction's estimated tokens to the statement estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { estimatedTokensForText } from './voyageApi.ts';
/// ```
use crate::voyage_api::estimated_tokens_for_text;
/// Import the borrowed path type.
/// What:
///     `Path` borrows a file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The planner reads the database file path the caller already resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// What:
///     The result of checking which step 5 statement directions are missing.
/// Why:
///     The real run asks only these directions,
///     while the estimate prints how many pairs and tokens they make and whether the count is an upper limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StatementPlan = { directions: [number, number][]; pairsMissingStatement: number; upperLimit: boolean };
/// ```
pub(crate) struct StatementPlan {
    /// Missing directions as statement id and document place index.
    pub directions: Vec<(usize, usize)>,
    /// How many qualifying pairs lack at least one stored statement score.
    pub pairs_missing_statement: usize,
    /// Whether missing earlier scores made this plan an upper limit of what may be asked.
    pub upper_limit: bool,
}

/// What:
///     Plans the missing step 5 statement directions for every pair that passed steps 3 and 4.
/// Why:
///     Each statement of the shorter place is compared with the whole longer place and vice versa,
///     with equal word counts listing the first place as shorter,
///     and a stored statement score is never asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planStatementDirections(index, statements, pairs, lookup, includeUnknown): StatementPlan
/// ```
pub(crate) fn plan_statement_directions(
    index: &PlaceIndex,
    statements: &StatementIndex,
    pairs: &[CandidatePair],
    mut lookup: Option<&mut dyn ScoreSource>,
    include_unknown: bool,
) -> Result<StatementPlan, String> {
    // `Vec::new()` collects each missing (statement id, document place index) direction.
    let mut directions: Vec<(usize, usize)> = Vec::new();
    // `HashSet` keeps each statement-and-place question once.
    let mut planned: HashSet<(usize, [u8; 32])> = HashSet::new();
    // `usize` counts pairs that lack at least one statement score.
    let mut pairs_missing_statement: usize = 0;
    // `bool` records whether a missing earlier score made any qualifying pair unknown.
    let mut upper_limit: bool = false;
    for pair in pairs {
        let first_hash: [u8; 32] = index.positions[pair.first].text_sha256;
        let second_hash: [u8; 32] = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            // Equal texts count as equal and need no statement score.
            continue;
        }
        let lite_forward: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => active.stored_score(
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_ONCE,
                &first_hash,
                &second_hash,
            )?,
            None => None,
        };
        let lite_backward: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => active.stored_score(
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_ONCE,
                &second_hash,
                &first_hash,
            )?,
            None => None,
        };
        let lite_pass: Option<bool> = match (lite_forward, lite_backward) {
            (Some(forward), Some(backward)) => {
                Some(forward.max(backward) >= PLACE_RULE_FIRST_PASS_LITE_AT_LEAST)
            }
            _ => None,
        };
        if lite_pass == Some(false) {
            continue;
        }
        let second_forward: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => active.stored_score(
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION_ONCE,
                &first_hash,
                &second_hash,
            )?,
            None => None,
        };
        let second_backward: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => active.stored_score(
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION_ONCE,
                &second_hash,
                &first_hash,
            )?,
            None => None,
        };
        let second_pass: Option<bool> = match (second_forward, second_backward) {
            (Some(forward), Some(backward)) => {
                Some(forward.max(backward) >= PLACE_RULE_SECOND_PASS_AT_LEAST)
            }
            _ => None,
        };
        if second_pass == Some(false) {
            continue;
        }
        let unknown_gate: bool = lite_pass.is_none() || second_pass.is_none();
        if unknown_gate {
            upper_limit = true;
            if !include_unknown {
                continue;
            }
        }
        let first_words: usize = statements.place_word_counts[pair.first];
        let second_words: usize = statements.place_word_counts[pair.second];
        // On equal word counts the listing-earlier first place is the shorter one.
        let (shorter, longer): (usize, usize) = if first_words <= second_words {
            (pair.first, pair.second)
        } else {
            (pair.second, pair.first)
        };
        let shorter_hash: [u8; 32] = index.positions[shorter].text_sha256;
        let longer_hash: [u8; 32] = index.positions[longer].text_sha256;
        let mut pair_missing: bool = false;
        for statement_id in statements.by_place[shorter].iter() {
            let statement_hash: [u8; 32] = statements.statements[*statement_id].text_sha256;
            let stored: Option<f64> = match lookup.as_deref_mut() {
                Some(active) => active.stored_score(
                    RERANK_LITE_MODEL,
                    RERANK_INSTRUCTION_SAYS,
                    &statement_hash,
                    &longer_hash,
                )?,
                None => None,
            };
            if stored.is_none() {
                pair_missing = true;
                if planned.insert((*statement_id, longer_hash)) {
                    directions.push((*statement_id, longer));
                }
            }
        }
        for statement_id in statements.by_place[longer].iter() {
            let statement_hash: [u8; 32] = statements.statements[*statement_id].text_sha256;
            let stored: Option<f64> = match lookup.as_deref_mut() {
                Some(active) => active.stored_score(
                    RERANK_LITE_MODEL,
                    RERANK_INSTRUCTION_SAYS,
                    &statement_hash,
                    &shorter_hash,
                )?,
                None => None,
            };
            if stored.is_none() {
                pair_missing = true;
                if planned.insert((*statement_id, shorter_hash)) {
                    directions.push((*statement_id, shorter));
                }
            }
        }
        if pair_missing {
            pairs_missing_statement += 1;
        }
    }
    return Ok(StatementPlan {
        directions,
        pairs_missing_statement,
        upper_limit,
    });
}

/// What:
///     Plans missing step 5 directions on a fresh read-only connection.
/// Why:
///     The estimate reads stored answers without writing,
///     and a version 1 or 2 file has no stored statement score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planStatementReading(databaseFile, index, statements, pairs, command, includeUnknown): StatementPlan
/// ```
pub(crate) fn plan_statement_reading(
    database_file: &Path,
    index: &PlaceIndex,
    statements: &StatementIndex,
    pairs: &[CandidatePair],
    command: &'static str,
    include_unknown: bool,
) -> Result<StatementPlan, String> {
    // `open_existing_read_only` reads committed scores without changing the file.
    let store: Option<VectorStore> = VectorStore::open_existing_read_only(database_file, command)?;
    match store.as_ref() {
        Some(open) => {
            // `Box` owns the chosen source and `as_mut` lends it to the plan.
            let mut source: Option<Box<dyn ScoreSource + '_>> =
                score_source_for(open, pairs.len())?;
            let lookup: Option<&mut dyn ScoreSource> = match source.as_mut() {
                Some(active) => Some(active.as_mut()),
                None => None,
            };
            return plan_statement_directions(index, statements, pairs, lookup, include_unknown);
        }
        None => {
            return plan_statement_directions(index, statements, pairs, None, include_unknown);
        }
    }
}

/// What:
///     Estimates one statement query's tokens including the instruction prefix.
/// Why:
///     Request splitting and the step 5 estimate count a statement query the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statementQueryTokens(statements, statementId, instruction): number
/// ```
fn statement_query_tokens(
    statements: &StatementIndex,
    statement_id: usize,
    instruction: &str,
) -> usize {
    let base: usize = statements.statements[statement_id].estimated_tokens;
    if instruction.is_empty() {
        return base;
    }
    return base.saturating_add(estimated_tokens_for_text(instruction));
}

/// What:
///     Groups missing statement directions by statement and splits each into request tasks.
/// Why:
///     One statement asks all places it must be compared with in one request where the limits allow,
///     and each task names the shared statement id instead of copying its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildStatementTasks(index, statements, directions, model, instruction): RerankTask[]
/// ```
pub(crate) fn build_statement_tasks(
    index: &PlaceIndex,
    statements: &StatementIndex,
    directions: &[(usize, usize)],
    model: &'static str,
    instruction: &'static str,
) -> Vec<RerankTask> {
    // `HashMap::new()` groups document place indexes under each statement id.
    let mut by_statement: HashMap<usize, Vec<usize>> = HashMap::new();
    // `Vec::new()` keeps the order statements first appear so task order is deterministic.
    let mut statement_order: Vec<usize> = Vec::new();
    for (statement_id, document) in directions {
        if !by_statement.contains_key(statement_id) {
            statement_order.push(*statement_id);
        }
        by_statement
            .entry(*statement_id)
            .or_default()
            .push(*document);
    }
    // `Vec::new()` holds one task per document range of each statement.
    let mut tasks: Vec<RerankTask> = Vec::new();
    for statement_id in statement_order {
        let Some(documents) = by_statement.get(&statement_id) else {
            continue;
        };
        let query_tokens: usize = statement_query_tokens(statements, statement_id, instruction);
        // `Vec::with_capacity` reserves one document token estimate per document.
        let mut document_tokens: Vec<usize> = Vec::with_capacity(documents.len());
        for place in documents.iter() {
            document_tokens.push(index.positions[*place].estimated_tokens);
        }
        for (start, end) in split_document_ranges(query_tokens, document_tokens.as_slice()) {
            tasks.push(RerankTask {
                model,
                instruction,
                query: RerankQuery::Statement(statement_id),
                query_tokens,
                document_places: documents[start..end].to_vec(),
                shorten: query_tokens > MAX_RERANK_QUERY_TOKENS,
            });
        }
    }
    return tasks;
}

/// What:
///     The unit controls of step 5 statement planning and request grouping.
/// Why:
///     They check stored scores,
///     upper-limit flags and grouped documents without a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // statement-plan.test.ts
/// ```
#[cfg(test)]
#[path = "statement_plan_tests.rs"]
mod tests;
