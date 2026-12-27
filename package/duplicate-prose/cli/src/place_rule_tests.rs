//! What:
//!     Unit controls for the place rule's signals and weighted result.
//! Why:
//!     Every signal and the result are checked against all worked examples,
//!     beside the single-statement,
//!     equal-score,
//!     empty-score-list and multi-byte cases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placeRule.test.ts
//! ```

/// Import the rule code and its named constants from the parent module.
/// What:
///     `super::*` brings `PlaceRuleInput`,
/// `PlaceRuleSignals`,
/// `place_rule_signals`,
///     `place_rule_result` and the private helpers into the test module.
/// Why:
///     These tests call the same signal and result code the report will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as placeRule from './placeRule.ts';
/// ```
use super::*;
/// Import the JSON deserializer derive for the worked-example fixture.
/// What:
///     `Deserialize` builds the test records from the fixture's JSON fields;
///     its sibling `Serialize` writes JSON the other way.
/// Why:
///     The copied fixture holds all 40 pairs and their expected signals and results as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text) as WorkedExample[].
/// ```
use serde::Deserialize;

/// What:
///     The error allowed between a computed signal or result and its worked example.
/// Why:
///     The fixture stores decimal numbers and arithmetic order can differ in the last bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOLERANCE = 0.000001;
/// ```
const TOLERANCE: f64 = 0.000001;

/// What:
///     The expected signals of one worked example.
/// Why:
///     The JSON object keys include the dot and dash of `rerank-2.5 once`,
///     and each field mirrors one signal name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkedSignals = { liteOnce: number; 'rerank-2.5 once': number; liteHalf: number; liteBackHalf: number; ratio: number; size: number; sharedWords: number };
/// ```
#[derive(Deserialize)]
struct WorkedSignals {
    /// The expected average of the two directional `liteOnce` scores.
    #[serde(rename = "lite once")]
    lite_once: f64,
    /// The expected average of the two directional `secondOnce` scores.
    #[serde(rename = "rerank-2.5 once")]
    second_once: f64,
    /// The expected word-weighted best-half score of the shorter place.
    #[serde(rename = "lite half")]
    lite_half: f64,
    /// The expected word-weighted best-share score of the longer place.
    #[serde(rename = "lite back half")]
    lite_back_half: f64,
    /// The expected shorter-word-count divided by longer-word-count ratio.
    ratio: f64,
    /// The expected natural logarithm of the shorter word count.
    size: f64,
    /// The expected share of shared-word entries.
    #[serde(rename = "sharedWords")]
    shared_words: f64,
}

/// What:
///     One worked example of the rule from the fixture file.
/// Why:
///     It carries the two texts,
///     every raw score list and word count,
///     and the expected signals and result for one pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkedExample = { id: string; a: string; b: string; liteOnce: number[]; secondOnce: number[]; statementScores: number[]; statementWords: number[]; backScores: number[]; backWords: number[]; signals: WorkedSignals; result: number };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkedExample {
    /// The fixture's short identifier for this pair,
    /// used in failure messages.
    id: String,
    /// The first text of the pair.
    a: String,
    /// The second text of the pair.
    b: String,
    /// The two directional `rerank-3-lite` `once` scores.
    lite_once: Vec<f64>,
    /// The two directional `rerank-2.5` `once` scores.
    second_once: Vec<f64>,
    /// One `rerank-3-lite` score for each statement of the shorter place.
    statement_scores: Vec<f64>,
    /// The word count of each statement of the shorter place.
    statement_words: Vec<usize>,
    /// One `rerank-3-lite` score for each statement of the longer place.
    back_scores: Vec<f64>,
    /// The word count of each statement of the longer place.
    back_words: Vec<usize>,
    /// Every expected signal of this pair.
    signals: WorkedSignals,
    /// The expected weighted result of this pair.
    result: f64,
}

/// What:
///     Reads every worked example from the JSON fixture copied into this crate.
/// Why:
///     Keeping the fixture as data lets the test cover all 40 pairs without restating their numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workedExamples(): WorkedExample[] {
///   return JSON.parse(readFileSync('../fixtures/rule-for-places-worked-examples.json', 'utf8'));
/// }
/// ```
fn worked_examples() -> Vec<WorkedExample> {
    let source: &str = include_str!("../fixtures/rule-for-places-worked-examples.json");
    let examples: Vec<WorkedExample> = serde_json::from_str(source)
        .expect("the worked-example fixture is a JSON array of example records");
    return examples;
}

/// What:
///     Borrows one worked example's raw scores and texts as the rule input record.
/// Why:
///     The fixture fields and `PlaceRuleInput` have the same values,
///     and borrowing avoids copying either text or any score list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputOf(example: WorkedExample): PlaceRuleInput {
///   return { liteOnce: example.liteOnce, secondOnce: example.secondOnce, ... };
/// }
/// ```
fn input_of<'example>(example: &'example WorkedExample) -> PlaceRuleInput<'example> {
    return PlaceRuleInput {
        lite_once: example.lite_once.as_slice(),
        second_once: example.second_once.as_slice(),
        statement_scores: example.statement_scores.as_slice(),
        statement_words: example.statement_words.as_slice(),
        back_scores: example.back_scores.as_slice(),
        back_words: example.back_words.as_slice(),
        first_text: example.a.as_str(),
        second_text: example.b.as_str(),
    };
}

/// What:
///     Checks that a computed number lies within the allowed tolerance of its expected value.
/// Why:
///     A failed worked-example check needs to name the pair and signal and show both numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertClose(actual: number, expected: number, id: string, signal: string): void {
///   const difference = Math.abs(actual - expected);
///   if (difference > TOLERANCE) throw new Error(`${id} ${signal}: got ${actual}, expected ${expected}`);
/// }
/// ```
fn assert_close(
    actual: f64,
    expected: f64,
    example_id: &str,
    signal: &str,
) {
    let difference: f64 = (actual - expected).abs();
    assert!(
        difference <= TOLERANCE,
        "{example_id} {signal}: got {actual}, expected {expected}, difference {difference}"
    );
}

/// What:
///     Checks every signal and the weighted result of every worked example.
/// Why:
///     This is the proof that the formulas and the fitted constants match the recorded rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every worked example matches its signals and result', () => { ... });
/// ```
#[test]
fn every_worked_example_matches_its_signals_and_result() {
    let examples: Vec<WorkedExample> = worked_examples();
    assert!(!examples.is_empty());
    for example in examples.iter() {
        let input: PlaceRuleInput<'_> = input_of(example);
        // `match` extracts the successful signals or stops the test with the pair's identifier.
        let signals: PlaceRuleSignals = match place_rule_signals(&input) {
            Ok(signals) => signals,
            Err(error) => panic!("{}: signals failed: {error}", example.id),
        };
        assert_close(
            signals.lite_once,
            example.signals.lite_once,
            example.id.as_str(),
            "lite once",
        );
        assert_close(
            signals.second_once,
            example.signals.second_once,
            example.id.as_str(),
            "rerank-2.5 once",
        );
        assert_close(
            signals.lite_half,
            example.signals.lite_half,
            example.id.as_str(),
            "lite half",
        );
        assert_close(
            signals.lite_back_half,
            example.signals.lite_back_half,
            example.id.as_str(),
            "lite back half",
        );
        assert_close(
            signals.ratio,
            example.signals.ratio,
            example.id.as_str(),
            "ratio",
        );
        assert_close(
            signals.size,
            example.signals.size,
            example.id.as_str(),
            "size",
        );
        assert_close(
            signals.shared_words,
            example.signals.shared_words,
            example.id.as_str(),
            "sharedWords",
        );
        // `match` extracts the successful result or stops the test with the pair's identifier.
        let result: f64 = match place_rule_result(&input) {
            Ok(result) => result,
            Err(error) => panic!("{}: result failed: {error}", example.id),
        };
        assert_close(result, example.result, example.id.as_str(), "result");
    }
}

/// What:
///     Checks that a place with one statement gives that statement's score as its half signal.
/// Why:
///     The whole target half comes from the only statement,
///     even when that statement is longer than the share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one statement gives its score as the half signal', () => { ... });
/// ```
#[test]
fn one_statement_gives_its_score_as_the_half_signal() {
    let input: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[0.5, 0.7],
        statement_scores: &[0.9],
        statement_words: &[10],
        back_scores: &[0.4],
        back_words: &[10],
        first_text: "one two three",
        second_text: "one two three",
    };
    // `match` extracts the successful signals or states that this valid input must compute.
    let signals: PlaceRuleSignals = match place_rule_signals(&input) {
        Ok(signals) => signals,
        Err(error) => panic!("one-statement input failed: {error}"),
    };
    assert_close(signals.lite_half, 0.9, "one statement", "lite half");
    assert_close(
        signals.lite_back_half,
        0.4,
        "one statement",
        "lite back half",
    );
}

/// What:
///     Checks that equal statement scores give the same half signal whatever their word counts are.
/// Why:
///     Ties in the score sort may fall either way,
///     and every tied statement carries the same score,
///     so the weighted signal cannot change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('equal scores give the same half signal', () => { ... });
/// ```
#[test]
fn equal_statement_scores_give_the_same_half_signal() {
    let first_input: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[0.5, 0.7],
        statement_scores: &[0.7, 0.7, 0.7],
        statement_words: &[10, 20, 30],
        back_scores: &[0.3, 0.3],
        back_words: &[5, 35],
        first_text: "one two three",
        second_text: "one two three",
    };
    let second_input: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[0.5, 0.7],
        statement_scores: &[0.7, 0.7, 0.7],
        statement_words: &[30, 5, 25],
        back_scores: &[0.3, 0.3],
        back_words: &[35, 5],
        first_text: "one two three",
        second_text: "one two three",
    };
    // `match` extracts the successful signals or states that this valid input must compute.
    let first_signals: PlaceRuleSignals = match place_rule_signals(&first_input) {
        Ok(signals) => signals,
        Err(error) => panic!("equal-score first input failed: {error}"),
    };
    // `match` extracts the successful signals or states that this valid input must compute.
    let second_signals: PlaceRuleSignals = match place_rule_signals(&second_input) {
        Ok(signals) => signals,
        Err(error) => panic!("equal-score second input failed: {error}"),
    };
    assert_close(first_signals.lite_half, 0.7, "equal scores", "lite half");
    assert_close(
        first_signals.lite_back_half,
        0.3,
        "equal scores",
        "lite back half",
    );
    assert_close(
        first_signals.lite_half,
        second_signals.lite_half,
        "equal scores",
        "lite half order",
    );
    assert_close(
        first_signals.lite_back_half,
        second_signals.lite_back_half,
        "equal scores",
        "lite back half order",
    );
}

/// What:
///     Checks that an empty score list makes the rule return an error rather than a result.
/// Why:
///     An empty list has no score to average or weigh,
///     and a made-up zero would silently change a pair's rank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('empty score lists are an error', () => { ... });
/// ```
#[test]
fn empty_score_lists_are_an_error() {
    let no_lite_once: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[],
        second_once: &[0.5, 0.7],
        statement_scores: &[0.8],
        statement_words: &[10],
        back_scores: &[0.4],
        back_words: &[10],
        first_text: "one two three",
        second_text: "one two three",
    };
    assert!(place_rule_result(&no_lite_once).is_err());
    let no_second_once: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[],
        statement_scores: &[0.8],
        statement_words: &[10],
        back_scores: &[0.4],
        back_words: &[10],
        first_text: "one two three",
        second_text: "one two three",
    };
    assert!(place_rule_result(&no_second_once).is_err());
    let no_statements: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[0.5, 0.7],
        statement_scores: &[],
        statement_words: &[],
        back_scores: &[0.4],
        back_words: &[10],
        first_text: "one two three",
        second_text: "one two three",
    };
    assert!(place_rule_result(&no_statements).is_err());
    let no_back: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[0.5, 0.7],
        statement_scores: &[0.8],
        statement_words: &[10],
        back_scores: &[],
        back_words: &[],
        first_text: "one two three",
        second_text: "one two three",
    };
    assert!(place_rule_result(&no_back).is_err());
}

/// What:
///     Checks that words with letters of more than one byte count and split without losing a character.
/// Why:
///     Splitting at whitespace and scanning lower-case characters must not slice inside a multi-byte letter,
///     and shared-word runs keep only ASCII letters and digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('texts with multi-byte letters work', () => { ... });
/// ```
#[test]
fn texts_with_multi_byte_letters_work() {
    let input: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[0.5, 0.7],
        statement_scores: &[0.8],
        statement_words: &[10],
        back_scores: &[0.4],
        back_words: &[10],
        first_text: "naïve café shared",
        second_text: "naive cafe shared",
    };
    // `match` extracts the successful signals or states that multi-byte text must compute.
    let signals: PlaceRuleSignals = match place_rule_signals(&input) {
        Ok(signals) => signals,
        Err(error) => panic!("multi-byte input failed: {error}"),
    };
    assert_close(signals.ratio, 1.0, "multi-byte", "ratio");
    assert_close(signals.size, 3.0_f64.ln(), "multi-byte", "size");
    assert_close(signals.shared_words, 0.25, "multi-byte", "sharedWords");
    let no_entries: PlaceRuleInput<'_> = PlaceRuleInput {
        lite_once: &[0.6, 0.8],
        second_once: &[0.5, 0.7],
        statement_scores: &[0.8],
        statement_words: &[10],
        back_scores: &[0.4],
        back_words: &[10],
        first_text: "éé é",
        second_text: "éé é",
    };
    // `match` extracts the successful signals or states that multi-byte text must compute.
    let empty_signals: PlaceRuleSignals = match place_rule_signals(&no_entries) {
        Ok(found) => found,
        Err(error) => panic!("multi-byte empty-entry input failed: {error}"),
    };
    assert_close(
        empty_signals.shared_words,
        0.0,
        "multi-byte empty entries",
        "sharedWords",
    );
}

/// What:
///     Checks the named cut-off setting holds both the rule cut-off and the people-facing score it stands for.
/// Why:
///     Report and check will read one setting instead of repeating -0.25 or the transformed score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the show cut-off holds result and people score', () => { ... });
/// ```
#[test]
fn the_show_cutoff_holds_the_result_and_the_people_score_it_stands_for() {
    assert_eq!(PLACE_RULE_SHOW_CUTOFF.result, -0.25);
    assert_close(
        PLACE_RULE_SHOW_CUTOFF.people_score,
        people_score_from_result(PLACE_RULE_SHOW_CUTOFF.result),
        "cut-off",
        "people score",
    );
    assert_close(people_score_from_result(0.0), 0.5, "zero", "people score");
}
