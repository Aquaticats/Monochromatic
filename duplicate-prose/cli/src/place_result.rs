//! What:
//!     Reads the stored scores of one pair of places and answers its rule result,
//!     or that a required score is missing,
//!     together with the people-facing score and each place's highest-scoring statement.
//! Why:
//!     Steps 5 and 6 of "The method for places" meet in one place,
//!     and report and check will ask the same question of stored scores without repeating the rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placeResult.ts
//! // evaluatePlacePair(firstText, secondText, lookup): PlacePairAnswer
//! ```

/// Import the text hash helper that keys statement scores.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of one UTF-8 text;
///     its sibling is the same digest used for place texts.
/// Why:
///     A statement score is stored under the statement's text hash and the other place's text hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
/// Import the rule input,
/// result and people-score conversion.
/// What:
///     `PlaceRuleInput` carries the raw scores and texts the rule weighs,
///     `place_rule_result` computes the result,
///     and `people_score_from_result` maps it into the score people read;
///     their sibling `place_rule_signals` exposes the individual signals.
/// Why:
///     The pair evaluator feeds stored scores into the one fitted rule and returns its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placeRuleResult, peopleScoreFromResult, type PlaceRuleInput } from './placeRule.ts';
/// ```
use crate::place_rule::{
    PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
    PLACE_RULE_SECOND_PASS_AT_LEAST,
    PlaceRuleInput,
    people_score_from_result,
    place_rule_result,
};
/// Import the reranker model names and both instructions.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the two models,
///     `RERANK_INSTRUCTION_ONCE` is the instruction of steps 3 and 4,
///     and `RERANK_INSTRUCTION_SAYS` is the instruction of step 5;
///     their siblings are the request limits.
/// Why:
///     Every stored score is looked up under the exact model and instruction that stored it.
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
/// Import the prepared directional score lookup.
/// What:
///     `ScoreLookup::score` answers one stored directional score or `None`;
///     its sibling `VectorStore` owns the connection the lookup borrows.
/// Why:
///     Every required score is read through the same prepared query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoreLookup } from './rerankStore.ts';
/// ```
use crate::rerank_store::ScoreLookup;
/// Import the equal-text people score.
/// What:
///     `IDENTICAL_TEXT_SCORE` is exactly 1;
///     its sibling is the logistic score of a non-equal result.
/// Why:
///     Two places with equal text count as equal and show score exactly 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE } from './scoringSettings.ts';
/// ```
use crate::scoring_settings::IDENTICAL_TEXT_SCORE;
/// Import the statement cut and record.
/// What:
///     `statements_of_place` cuts a place text into statements with word counts,
///     and `Statement` carries one statement;
///     its sibling `StatementIndex` shares equal statements in the score command.
/// Why:
///     Step 5 scores each statement against the other place,
///     so the evaluator cuts both places the same way the score command asked them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementsOfPlace } from './statements.ts';
/// ```
use crate::statements::{
    Statement,
    statements_of_place,
};
/// Import the SQLite store for opening one database file read-only.
/// What:
///     `VectorStore::open_existing_read_only` opens an existing database without changing it;
///     its sibling `prepare_score_lookup` compiles the score query.
/// Why:
///     The public pair evaluator opens its caller's database path through this store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the borrowed path type.
/// What:
///     `Path` borrows a file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The public pair evaluator accepts the database file path without owning it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// What:
///     One statement of a place with the score it got against the other place.
/// Why:
///     Report and check show the statement of each place that the other repeats most clearly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StatementHit = { text: string; wordCount: number; paragraphIndex: number; score: number };
/// ```
#[derive(Clone, Debug)]
pub struct StatementHit {
    /// The statement's trimmed text.
    pub text: String,
    /// Number of non-whitespace words in `text`.
    pub word_count: usize,
    /// Zero-based paragraph index of the place text that holds this statement,
    /// so a caller can print the line of the paragraph it stands in.
    pub paragraph_index: usize,
    /// The statement's rerank-3-lite score with the `says` instruction.
    pub score: f64,
}

/// What:
///     A pair of places whose stored scores produced a rule result.
/// Why:
///     The result is what the cut-off compares,
///     the people score is what a reader sees,
///     and the two hits name each place's clearest repeated statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacePairEvaluation = { result: number; score: number; firstStatement: StatementHit | undefined; secondStatement: StatementHit | undefined };
/// ```
#[derive(Clone, Debug)]
pub struct PlacePairEvaluation {
    /// The fitted rule's result for the pair.
    pub result: f64,
    /// The number between 0 and 1 that people see for this result.
    pub score: f64,
    /// The highest-scoring statement of the first place against the second place.
    pub first_statement: Option<StatementHit>,
    /// The highest-scoring statement of the second place against the first place.
    pub second_statement: Option<StatementHit>,
}

/// What:
///     The answer about one pair of places from its stored scores.
/// Why:
///     Callers must tell a pair whose scores are not all stored apart from a pair that is ruled out,
///     from equal texts and from scored pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacePairAnswer = { kind: 'missing' } | { kind: 'ruledOut' } | { kind: 'equal' } | { kind: 'scored'; evaluation: PlacePairEvaluation };
/// ```
#[derive(Clone, Debug)]
pub enum PlacePairAnswer {
    /// At least one required stored score is absent.
    Missing,
    /// Both directions of a model stand under its cut-off,
    /// so the pair is no repeat and nothing more is asked about it.
    RuledOut,
    /// Both places have the same text and count as equal.
    EqualText,
    /// Every required score is stored and the rule produced this evaluation.
    Scored(
        /// The computed evaluation of the scored pair.
        PlacePairEvaluation,
    ),
}

/// What:
///     Returns the people-facing score of an answer,
///     exactly 1 for equal text and the logistic score of a computed result.
/// Why:
///     Callers that only show or compare scores should not repeat the equal-text rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peopleScore(answer: PlacePairAnswer): number | undefined {
///   if (answer.kind === 'missing' || answer.kind === 'ruledOut') return undefined;
///   if (answer.kind === 'equal') return 1;
///   return answer.evaluation.score;
/// }
/// ```
impl PlacePairAnswer {
    /// What:
    ///     Returns the number between 0 and 1 people see,
    ///     or `None` when a score is missing or the pair is ruled out.
    /// Why:
    ///     A caller can display or compare a score without matching the answer variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peopleScore(): number | undefined
    /// ```
    pub fn people_score(&self) -> Option<f64> {
        match self {
            PlacePairAnswer::Missing => {
                // `None` says no score exists yet for this pair.
                return None;
            }
            PlacePairAnswer::RuledOut => {
                // The rule was never fitted on pairs under a cut-off,
                // so such a pair has no score.
                return None;
            }
            PlacePairAnswer::EqualText => {
                // Equal text counts as the exact equal-text score.
                return Some(IDENTICAL_TEXT_SCORE);
            }
            PlacePairAnswer::Scored(evaluation) => {
                return Some(evaluation.score);
            }
        }
    }
}

/// What:
///     Answers one stored directional score from any in-memory or SQLite source,
///     so the same pair rule can read a single pair or a whole report pass.
/// Why:
///     Report loads the whole score table in one pass,
///     and the evaluator must read that table through the same lookup shape as a single SQLite query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ScoreSource {
///   storedScore(model: string, instruction: string, querySha256: Uint8Array, documentSha256: Uint8Array): number | undefined;
/// }
/// ```
pub(crate) trait ScoreSource {
    /// What:
    ///     Returns one stored directional score or `None` when the key is absent.
    /// Why:
    ///     The pair evaluator must tell a missing score apart from a low score.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedScore(model: string, instruction: string, querySha256: Uint8Array, documentSha256: Uint8Array): number | undefined;
    /// ```
    fn stored_score(
        &mut self,
        model: &str,
        instruction: &str,
        query_sha256: &[u8; 32],
        document_sha256: &[u8; 32],
    ) -> Result<Option<f64>, String>;
}

/// What:
///     Adapts the SQLite prepared lookup to the score source the pair evaluator takes.
/// Why:
///     Single-pair callers still read one row at a time without changing their public entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SqliteScoreSource implements ScoreSource { ... }
/// ```
impl ScoreSource for ScoreLookup<'_> {
    /// What:
    ///     Runs the prepared score query through the shared score source method.
    /// Why:
    ///     The evaluator takes one trait object whether scores came from SQLite or from memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedScore(model, instruction, querySha256, documentSha256) { return this.score(...); }
    /// ```
    fn stored_score(
        &mut self,
        model: &str,
        instruction: &str,
        query_sha256: &[u8; 32],
        document_sha256: &[u8; 32],
    ) -> Result<Option<f64>, String> {
        // The inherent score method runs the prepared SQLite query.
        return ScoreLookup::score(self, model, instruction, query_sha256, document_sha256);
    }
}

/// What:
///     Reads one pair's stored scores from one database file and answers its result or that a score is missing.
/// Why:
///     Integration tests and later report and check code can evaluate a pair by path without preparing a lookup themselves.
///
/// # Errors
///
/// Returns the database message when the file cannot be opened or read or the rule rejects an input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evaluateStoredPlacePair(databaseFile: string, firstText: string, secondText: string, command: string): PlacePairAnswer
/// ```
pub fn evaluate_stored_place_pair(
    database_file: &Path,
    first_text: &str,
    second_text: &str,
    command: &'static str,
) -> Result<PlacePairAnswer, String> {
    // `open_existing_read_only` opens the score table without writing the file.
    let store: Option<VectorStore> = VectorStore::open_existing_read_only(database_file, command)?;
    match store.as_ref() {
        Some(open) => {
            let mut lookup = open.prepare_score_lookup()?;
            let source: Option<&mut dyn ScoreSource> = match lookup.as_mut() {
                Some(active) => Some(active),
                None => None,
            };
            return evaluate_place_pair(first_text, second_text, source);
        }
        None => {
            return evaluate_place_pair(first_text, second_text, None);
        }
    }
}

/// What:
///     Turns one place's best statement index into its owned hit record.
/// Why:
///     Both places report their highest-scoring statement without repeating the copy in two branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bestStatementHit(best: number | undefined, statements: Statement[], scores: number[]): StatementHit | undefined {
///   if (best === undefined) return undefined;
///   return { text: statements[best].text, wordCount: statements[best].wordCount, score: scores[best] };
/// }
/// ```
fn best_statement_hit(
    best: Option<usize>,
    statements: &[Statement],
    scores: &[f64],
) -> Option<StatementHit> {
    // `?` returns `None` early when no statement exists for this place.
    let best_index: usize = best?;
    // `Some` wraps the owned hit record as the present option.
    return Some(StatementHit {
        // `.clone()` copies the chosen statement's text into the answer.
        text: statements[best_index].text.clone(),
        word_count: statements[best_index].word_count,
        paragraph_index: statements[best_index].paragraph_index,
        score: scores[best_index],
    });
}

/// What:
///     Reads one pair's stored scores through an already prepared lookup and answers its result or that a score is missing.
/// Why:
///     Steps 3 to 6 of "The method for places" all read from the same score table,
///     and this is their one reader for a pair;
///     equal texts count as equal without any stored score,
///     and the first text is the listing-earlier place used when both word counts are equal.
///
/// # Errors
///
/// Returns the database message when a stored score cannot be read or the rule rejects an input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evaluatePlacePair(firstText: string, secondText: string, lookup?: ScoreLookup): PlacePairAnswer {
///   if (firstText === secondText) return { kind: 'equal' };
///   // read lite once both directions, second once both directions,
///   // then each statement of the shorter place against the longer one and vice versa
///   // missing score -> { kind: 'missing' }
///   // otherwise placeRuleResult / logistic score and best statement of each place
/// }
/// ```
pub(crate) fn evaluate_place_pair(
    first_text: &str,
    second_text: &str,
    mut lookup: Option<&mut dyn ScoreSource>,
) -> Result<PlacePairAnswer, String> {
    if first_text == second_text {
        // Equal texts count as equal without reading any stored score.
        return Ok(PlacePairAnswer::EqualText);
    }
    let Some(active) = lookup.as_deref_mut() else {
        // Without a store no non-equal score can exist yet.
        return Ok(PlacePairAnswer::Missing);
    };
    let first_hash: [u8; 32] = hash_of_text(first_text);
    let second_hash: [u8; 32] = hash_of_text(second_text);
    let lite_forward: Option<f64> = active.stored_score(
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_ONCE,
        &first_hash,
        &second_hash,
    )?;
    let lite_backward: Option<f64> = active.stored_score(
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_ONCE,
        &second_hash,
        &first_hash,
    )?;
    let second_forward: Option<f64> = active.stored_score(
        RERANK_INSTRUCTED_MODEL,
        RERANK_INSTRUCTION_ONCE,
        &first_hash,
        &second_hash,
    )?;
    let second_backward: Option<f64> = active.stored_score(
        RERANK_INSTRUCTED_MODEL,
        RERANK_INSTRUCTION_ONCE,
        &second_hash,
        &first_hash,
    )?;
    let (Some(lite_a), Some(lite_b)) = (lite_forward, lite_backward) else {
        // A missing `once` direction means the pair has not passed step 3 yet.
        return Ok(PlacePairAnswer::Missing);
    };
    // Another pair with the same text can have stored the later scores of this one,
    // so the cut-offs are checked here too.
    if lite_a.max(lite_b) < PLACE_RULE_FIRST_PASS_LITE_AT_LEAST {
        return Ok(PlacePairAnswer::RuledOut);
    }
    let (Some(second_a), Some(second_b)) = (second_forward, second_backward) else {
        // A missing second-model direction means the pair has not passed step 4 yet.
        return Ok(PlacePairAnswer::Missing);
    };
    if second_a.max(second_b) < PLACE_RULE_SECOND_PASS_AT_LEAST {
        return Ok(PlacePairAnswer::RuledOut);
    }
    let first_statements: Vec<Statement> = statements_of_place(first_text);
    let second_statements: Vec<Statement> = statements_of_place(second_text);
    let first_words: usize = first_text.split_whitespace().count();
    let second_words: usize = second_text.split_whitespace().count();
    // On equal word counts the listing-earlier first place is the shorter one.
    let first_is_shorter: bool = first_words <= second_words;
    // `Vec::with_capacity` reserves one score per statement of each place.
    let mut first_scores: Vec<f64> = Vec::with_capacity(first_statements.len());
    let mut second_scores: Vec<f64> = Vec::with_capacity(second_statements.len());
    // `Vec::with_capacity` reserves one word count per statement of each place.
    let mut first_words_list: Vec<usize> = Vec::with_capacity(first_statements.len());
    let mut second_words_list: Vec<usize> = Vec::with_capacity(second_statements.len());
    // `usize` tracks the best-scoring statement index of each place.
    let mut first_best: Option<usize> = None;
    let mut second_best: Option<usize> = None;
    for (index, statement) in first_statements.iter().enumerate() {
        let statement_hash: [u8; 32] = hash_of_text(statement.text.as_str());
        let score: Option<f64> = active.stored_score(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            &statement_hash,
            &second_hash,
        )?;
        let Some(value) = score else {
            // One missing statement score means step 5 has not finished for this pair.
            return Ok(PlacePairAnswer::Missing);
        };
        first_scores.push(value);
        first_words_list.push(statement.word_count);
        let better: bool = match first_best {
            Some(best) => value > first_scores[best],
            None => true,
        };
        if better {
            first_best = Some(index);
        }
    }
    for (index, statement) in second_statements.iter().enumerate() {
        let statement_hash: [u8; 32] = hash_of_text(statement.text.as_str());
        let score: Option<f64> = active.stored_score(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            &statement_hash,
            &first_hash,
        )?;
        let Some(value) = score else {
            // One missing statement score means step 5 has not finished for this pair.
            return Ok(PlacePairAnswer::Missing);
        };
        second_scores.push(value);
        second_words_list.push(statement.word_count);
        let better: bool = match second_best {
            Some(best) => value > second_scores[best],
            None => true,
        };
        if better {
            second_best = Some(index);
        }
    }
    let (statement_scores, statement_words, back_scores, back_words): (
        &[f64],
        &[usize],
        &[f64],
        &[usize],
    ) = if first_is_shorter {
        (
            first_scores.as_slice(),
            first_words_list.as_slice(),
            second_scores.as_slice(),
            second_words_list.as_slice(),
        )
    } else {
        (
            second_scores.as_slice(),
            second_words_list.as_slice(),
            first_scores.as_slice(),
            first_words_list.as_slice(),
        )
    };
    let input: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[lite_a, lite_b],
        second_once: &[second_a, second_b],
        statement_scores,
        statement_words,
        back_scores,
        back_words,
        first_text,
        second_text,
    };
    let result: f64 = place_rule_result(&input)?;
    let score: f64 = people_score_from_result(result);
    let first_statement: Option<StatementHit> = best_statement_hit(
        first_best,
        first_statements.as_slice(),
        first_scores.as_slice(),
    );
    let second_statement: Option<StatementHit> = best_statement_hit(
        second_best,
        second_statements.as_slice(),
        second_scores.as_slice(),
    );
    // `Ok` wraps the computed evaluation as the scored answer.
    return Ok(PlacePairAnswer::Scored(PlacePairEvaluation {
        result,
        score,
        first_statement,
        second_statement,
    }));
}

/// What:
///     Unit controls of reading a pair's stored scores into a result.
/// Why:
///     They check the equal-text answer,
///     the missing-score answer and the highest-statement choice without a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // place-result.test.ts
/// ```
#[cfg(test)]
#[path = "place_result_tests.rs"]
mod tests;
