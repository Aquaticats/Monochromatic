//! What:
//!     Unit controls for reading one pair's stored scores into its result and statement hits.
//! Why:
//!     They check the equal-text answer,
//!     the missing-score answer,
//!     the logistic score and both highest statements without a server.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // place-result.test.ts
//! ```

/// Import everything the parent module defines.
/// What:
///     `super::*` brings `evaluate_place_pair`,
///     the answer types and the score key imports into this test module.
/// Why:
///     The tests call the same evaluator report and check will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as placeResult from './placeResult.ts';
/// ```
use super::*;
/// Import the rule result for an independent expectation.
/// What:
///     `PlaceRuleInput` and `place_rule_result` compute the expected result from the same scores;
///     their sibling `people_score_from_result` maps it into the people score.
/// Why:
///     The test checks that the evaluator feeds the rule the exact raw scores and word counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placeRuleResult, type PlaceRuleInput } from './placeRule.ts';
/// ```
use crate::place_rule::{
    PlaceRuleInput,
    place_rule_result,
};
/// Import the stored score row and SQLite store types.
/// What:
///     `StoredScore` is one directional row,
///     and `VectorStore` opens the score table and its lookup;
///     their sibling `ScoreLookup` reads one row.
/// Why:
///     The fixture plants the exact score keys the evaluator reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// import type { StoredScore } from './rerankStore.ts';
/// ```
use crate::rerank_store::StoredScore;
/// Import the open SQLite store.
/// What:
///     `VectorStore::open_for_writing` creates the version 3 tables;
///     its sibling `open_existing_read_only` opens the lookup.
/// Why:
///     The fixture writes its rows before the evaluator reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the file-system helper for the fixture folder.
/// What:
///     `std::fs::create_dir_all` makes Cargo's build folder when it is absent;
///     its sibling `std::fs::write` writes one file.
/// Why:
///     Each test needs a disposable SQLite file inside Cargo's build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the path type for the fixture database file.
/// What:
///     `PathBuf` owns a file-system path;
///     its sibling `&Path` borrows one.
/// Why:
///     The fixture database path is built once and borrowed by the store calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::PathBuf;
/// Import the disposable folder builder.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` makes a folder under Cargo's build folder;
///     `TempDir` deletes it when dropped.
/// Why:
///     A test must not leave a fixture database behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync, rmSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Makes one fixture SQLite file inside Cargo's build folder.
/// Why:
///     The score lookup needs a real connection and table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureStore(): [TempDir, VectorStore]
/// ```
fn fixture_store() -> (TempDir, PathBuf, VectorStore) {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-place-result-")
        .tempdir_in(&build_folder)
        .expect("make the result fixture folder");
    let database_path: PathBuf = folder.path().join("scores.sqlite");
    let store: VectorStore = VectorStore::open_for_writing(database_path.as_path(), "score")
        .expect("open the fixture score database");
    return (folder, database_path, store);
}

/// What:
///     Builds one directional stored score row.
/// Why:
///     Tests list the exact keys and scores the evaluator must read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function row(model, instruction, queryHash, documentHash, score): StoredScore
/// ```
fn row(
    model: &'static str,
    instruction: &'static str,
    query_sha256: [u8; 32],
    document_sha256: [u8; 32],
    score: f64,
) -> StoredScore {
    return StoredScore {
        model,
        instruction,
        query_sha256,
        document_sha256,
        score,
    };
}

/// What:
///     Checks that equal texts answer equal with score exactly 1 and no lookup.
/// Why:
///     Places with equal text are asked nothing and count as equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('equal text answers equal with score 1', () => { ... });
/// ```
#[test]
fn equal_text_answers_equal_with_score_one() {
    let answer: PlacePairAnswer =
        evaluate_place_pair("the same words here", "the same words here", None)
            .expect("equal text needs no stored score");
    assert!(matches!(answer, PlacePairAnswer::EqualText));
    assert_eq!(answer.people_score(), Some(IDENTICAL_TEXT_SCORE));
    assert_eq!(answer.people_score(), Some(1.0));
}

/// What:
///     Checks a non-equal pair without a store or with a missing score answers missing.
/// Why:
///     Callers must not treat an incomplete pair as scored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing score answers missing', () => { ... });
/// ```
#[test]
fn a_missing_score_answers_missing() {
    let first: &str = "First place has a sentence with enough words.";
    let second: &str = "Second place has another sentence with enough words.";
    let without_store: PlacePairAnswer =
        evaluate_place_pair(first, second, None).expect("no store is not an error");
    assert!(matches!(without_store, PlacePairAnswer::Missing));
    assert_eq!(without_store.people_score(), None);
    let (_folder, database_path, mut store) = fixture_store();
    let pair_key: [u8; 32] = hash_of_text(first);
    let other_key: [u8; 32] = hash_of_text(second);
    store
        .record_rerank_batch(
            &[],
            &[row(
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_ONCE,
                pair_key,
                other_key,
                0.8,
            )],
        )
        .expect("store one direction");
    let read_only: VectorStore =
        VectorStore::open_existing_read_only(database_path.as_path(), "score")
            .expect("open the fixture read-only")
            .expect("the fixture database exists");
    let mut lookup: ScoreLookup<'_> = read_only
        .prepare_score_lookup()
        .expect("prepare the fixture lookup")
        .expect("the version 3 lookup exists");
    let partial: PlacePairAnswer =
        evaluate_place_pair(first, second, Some(&mut lookup as &mut dyn ScoreSource))
            .expect("reading the partial pair works");
    assert!(matches!(partial, PlacePairAnswer::Missing));
}

/// What:
///     Checks a pair under either cut-off is ruled out,
///     also when every later score is stored.
/// Why:
///     Scores are stored by text,
///     so another pair can have stored them,
///     and a ruled out pair must neither be shown nor count as not compared yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pair under a cut-off is ruled out even with every score stored', () => { ... });
/// ```
#[test]
fn a_pair_under_a_cut_off_is_ruled_out_even_with_every_score_stored() {
    let first: &str = "First place has a sentence with enough words.";
    let second: &str = "Second place has another sentence with enough words.";
    let first_hash: [u8; 32] = hash_of_text(first);
    let second_hash: [u8; 32] = hash_of_text(second);
    let under: f64 = 0.001;
    // Each case names the higher score of the two models and whether the pair is ruled out.
    let cases: [(f64, f64, bool); 3] = [
        (
            PLACE_RULE_FIRST_PASS_LITE_AT_LEAST - under,
            PLACE_RULE_SECOND_PASS_AT_LEAST,
            true,
        ),
        (
            PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
            PLACE_RULE_SECOND_PASS_AT_LEAST - under,
            true,
        ),
        (
            PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
            PLACE_RULE_SECOND_PASS_AT_LEAST,
            false,
        ),
    ];
    for (lite, instructed, ruled_out) in cases {
        let (_folder, database_path, mut store) = fixture_store();
        let mut scores: Vec<StoredScore> = Vec::new();
        for (query, document, lower) in [
            (first_hash, second_hash, 0.0),
            (second_hash, first_hash, 0.1),
        ] {
            scores.push(row(
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_ONCE,
                query,
                document,
                lite - lower,
            ));
            scores.push(row(
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION_ONCE,
                query,
                document,
                instructed - lower,
            ));
        }
        for (text, other) in [(first, second_hash), (second, first_hash)] {
            for statement in statements_of_place(text) {
                scores.push(row(
                    RERANK_LITE_MODEL,
                    RERANK_INSTRUCTION_SAYS,
                    hash_of_text(statement.text.as_str()),
                    other,
                    1.0,
                ));
            }
        }
        store
            .record_rerank_batch(&[], scores.as_slice())
            .expect("store every score");
        let answer: PlacePairAnswer =
            evaluate_stored_place_pair(database_path.as_path(), first, second, "score")
                .expect("read the stored pair");
        assert_eq!(
            matches!(answer, PlacePairAnswer::RuledOut),
            ruled_out,
            "rerank-3-lite {lite}, rerank-2.5 {instructed}: {answer:?}"
        );
        assert_eq!(answer.people_score().is_none(), ruled_out);
    }
}

/// What:
///     Checks a fully scored pair returns the rule result,
///     its logistic score and both best statements.
/// Why:
///     This is the one pair evaluator report and check will use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a scored pair answers its result and best statements', () => { ... });
/// ```
#[test]
fn a_scored_pair_answers_its_result_and_best_statements() {
    let first: &str = "Alpha beta gamma delta epsilon zeta. Eta theta iota kappa lambda mu.";
    let second: &str = "One two three four five six seven. Eight nine ten eleven twelve thirteen. Fourteen fifteen sixteen seventeen eighteen nineteen twenty.";
    let first_statements = statements_of_place(first);
    let second_statements = statements_of_place(second);
    let first_hash: [u8; 32] = hash_of_text(first);
    let second_hash: [u8; 32] = hash_of_text(second);
    let lite_forward: f64 = 0.8;
    let lite_backward: f64 = 0.6;
    let second_forward: f64 = 0.7;
    let second_backward: f64 = 0.5;
    let (_folder, database_path, mut store) = fixture_store();
    let mut scores: Vec<StoredScore> = vec![
        row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            first_hash,
            second_hash,
            lite_forward,
        ),
        row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            second_hash,
            first_hash,
            lite_backward,
        ),
        row(
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            first_hash,
            second_hash,
            second_forward,
        ),
        row(
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            second_hash,
            first_hash,
            second_backward,
        ),
    ];
    let first_scores: Vec<f64> = vec![0.2, 0.9];
    let second_scores: Vec<f64> = vec![0.4, 0.7, 0.1];
    assert_eq!(first_statements.len(), first_scores.len());
    assert_eq!(second_statements.len(), second_scores.len());
    for (statement, score) in first_statements.iter().zip(first_scores.iter()) {
        scores.push(row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            hash_of_text(statement.text.as_str()),
            second_hash,
            *score,
        ));
    }
    for (statement, score) in second_statements.iter().zip(second_scores.iter()) {
        scores.push(row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            hash_of_text(statement.text.as_str()),
            first_hash,
            *score,
        ));
    }
    store
        .record_rerank_batch(&[], scores.as_slice())
        .expect("store every required score");
    let read_only: VectorStore =
        VectorStore::open_existing_read_only(database_path.as_path(), "score")
            .expect("open the fixture read-only")
            .expect("the fixture database exists");
    let mut lookup: ScoreLookup<'_> = read_only
        .prepare_score_lookup()
        .expect("prepare the fixture lookup")
        .expect("the version 3 lookup exists");
    let answer: PlacePairAnswer =
        evaluate_place_pair(first, second, Some(&mut lookup as &mut dyn ScoreSource))
            .expect("every score is present");
    let PlacePairAnswer::Scored(evaluation) = answer else {
        panic!("a complete pair must be scored");
    };
    let first_words: Vec<usize> = first_statements
        .iter()
        .map(|statement| return statement.word_count)
        .collect();
    let second_words: Vec<usize> = second_statements
        .iter()
        .map(|statement| return statement.word_count)
        .collect();
    let first_count: usize = first.split_whitespace().count();
    let second_count: usize = second.split_whitespace().count();
    let input: PlaceRuleInput<'_> = if first_count <= second_count {
        PlaceRuleInput {
            lite_once: &[lite_forward, lite_backward],
            second_once: &[second_forward, second_backward],
            statement_scores: first_scores.as_slice(),
            statement_words: first_words.as_slice(),
            back_scores: second_scores.as_slice(),
            back_words: second_words.as_slice(),
            first_text: first,
            second_text: second,
        }
    } else {
        PlaceRuleInput {
            lite_once: &[lite_forward, lite_backward],
            second_once: &[second_forward, second_backward],
            statement_scores: second_scores.as_slice(),
            statement_words: second_words.as_slice(),
            back_scores: first_scores.as_slice(),
            back_words: first_words.as_slice(),
            first_text: first,
            second_text: second,
        }
    };
    let expected: f64 = place_rule_result(&input).expect("the rule computes");
    assert!((evaluation.result - expected).abs() < 1e-12);
    assert!((evaluation.score - people_score_from_result(expected)).abs() < 1e-12);
    assert_eq!(
        evaluation.score,
        answer_score(&PlacePairAnswer::Scored(evaluation.clone()))
    );
    let first_hit: StatementHit = evaluation
        .first_statement
        .expect("first place has a best statement");
    let second_hit: StatementHit = evaluation
        .second_statement
        .expect("second place has a best statement");
    assert_eq!(first_hit.text, first_statements[1].text);
    assert_eq!(first_hit.score, 0.9);
    assert_eq!(second_hit.text, second_statements[1].text);
    assert_eq!(second_hit.score, 0.7);
}

/// What:
///     Checks equal word counts treat the listing-earlier first place as the shorter one.
/// Why:
///     Step 5 of "The method for places" names the earlier place shorter when both word counts are equal,
///     so its statements feed the shorter-place half signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('equal word counts take the listing-earlier place as shorter', () => { ... });
/// ```
#[test]
fn equal_word_counts_take_the_listing_earlier_place_as_shorter() {
    let first: &str = "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen. Nineteen twenty twentyone twentytwo twentythree twentyfour twentyfive twentysix twentyseven twentyeight twentynine thirty thirtyone thirtytwo thirtythree thirtyfour thirtyfive thirtysix.";
    let second: &str = "Alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu. Nu xi omicron pi rho sigma tau upsilon phi chi psi omega. One one two two three three four four five five six six.";
    assert_eq!(
        first.split_whitespace().count(),
        second.split_whitespace().count()
    );
    let first_statements = statements_of_place(first);
    let second_statements = statements_of_place(second);
    assert_eq!(first_statements.len(), 2);
    assert_eq!(second_statements.len(), 3);
    let first_hash: [u8; 32] = hash_of_text(first);
    let second_hash: [u8; 32] = hash_of_text(second);
    let first_scores: Vec<f64> = vec![0.9, 0.1];
    let second_scores: Vec<f64> = vec![0.5, 0.4, 0.3];
    let (_folder, database_path, mut store) = fixture_store();
    let mut scores: Vec<StoredScore> = vec![
        row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            first_hash,
            second_hash,
            0.8,
        ),
        row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            second_hash,
            first_hash,
            0.7,
        ),
        row(
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            first_hash,
            second_hash,
            0.6,
        ),
        row(
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            second_hash,
            first_hash,
            0.5,
        ),
    ];
    for (statement, score) in first_statements.iter().zip(first_scores.iter()) {
        scores.push(row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            hash_of_text(statement.text.as_str()),
            second_hash,
            *score,
        ));
    }
    for (statement, score) in second_statements.iter().zip(second_scores.iter()) {
        scores.push(row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            hash_of_text(statement.text.as_str()),
            first_hash,
            *score,
        ));
    }
    store
        .record_rerank_batch(&[], scores.as_slice())
        .expect("store every required score");
    let read_only: VectorStore =
        VectorStore::open_existing_read_only(database_path.as_path(), "score")
            .expect("open the fixture read-only")
            .expect("the fixture database exists");
    let mut lookup: ScoreLookup<'_> = read_only
        .prepare_score_lookup()
        .expect("prepare the fixture lookup")
        .expect("the version 3 lookup exists");
    let answer: PlacePairAnswer =
        evaluate_place_pair(first, second, Some(&mut lookup as &mut dyn ScoreSource))
            .expect("every score is present");
    let PlacePairAnswer::Scored(evaluation) = answer else {
        panic!("a complete pair must be scored");
    };
    let first_words: Vec<usize> = first_statements
        .iter()
        .map(|statement| return statement.word_count)
        .collect();
    let second_words: Vec<usize> = second_statements
        .iter()
        .map(|statement| return statement.word_count)
        .collect();
    let earlier_input: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.8, 0.7],
        second_once: &[0.6, 0.5],
        statement_scores: first_scores.as_slice(),
        statement_words: first_words.as_slice(),
        back_scores: second_scores.as_slice(),
        back_words: second_words.as_slice(),
        first_text: first,
        second_text: second,
    };
    let later_input: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.8, 0.7],
        second_once: &[0.6, 0.5],
        statement_scores: second_scores.as_slice(),
        statement_words: second_words.as_slice(),
        back_scores: first_scores.as_slice(),
        back_words: first_words.as_slice(),
        first_text: first,
        second_text: second,
    };
    let expected_earlier: f64 = place_rule_result(&earlier_input).expect("the rule computes");
    let expected_later: f64 = place_rule_result(&later_input).expect("the rule computes");
    assert!((evaluation.result - expected_earlier).abs() < 1e-12);
    assert!((evaluation.result - expected_later).abs() > 1e-6);
}

/// What:
///     Reads the people score through the answer method for the equality assertion above.
/// Why:
///     The test compares the field and the method to make both agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerScore(answer: PlacePairAnswer): number { return answer.peopleScore() ?? NaN; }
/// ```
fn answer_score(answer: &PlacePairAnswer) -> f64 {
    return answer.people_score().expect("a scored answer has a score");
}
