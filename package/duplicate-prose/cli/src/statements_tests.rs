//! What:
//!     Unit controls for cutting a place's text into statements with word counts.
//! Why:
//!     The cut must match the worked examples that fixed "The method for places",
//!     and must keep abbreviations,
//!     file names and a line without a full stop whole.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statements.test.ts
//! ```

/// Import the statement cut and its record from the parent module.
/// What:
///     `super::*` brings `statements_of_place`,
///     `Statement` and the private word counter into the test module.
/// Why:
///     These tests call the same cut the later rerank step will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementsOfPlace, type Statement } from './statements.ts';
/// ```
use super::*;
/// Import the derive that reads fields from the worked examples JSON.
/// What:
///     `Deserialize` is the trait behind the derive that reads JSON object fields into a struct;
///     its sibling `Serialize` writes a struct as JSON.
/// Why:
///     The copied fixture is JSON and each example's fields must be read by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text) as WorkedExample[].
/// ```
use serde::Deserialize;

/// What:
///     One judged pair of places as the worked-examples fixture writes it.
/// Why:
///     Reading only the fields this test compares keeps the failure about word counts rather than unrelated scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkedExample = { id: string; a: string; b: string; statementWords: number[]; backWords: number[] };
/// ```
#[derive(Deserialize)]
struct WorkedExample {
    /// Identifier of the judged pair in the fixture.
    id: String,
    /// Text of the first place.
    a: String,
    /// Text of the second place.
    b: String,
    /// Word counts of the statements of the shorter place,
    /// or of `a` when both places have the same word count.
    #[serde(rename = "statementWords")]
    statement_words: Vec<usize>,
    /// Word counts of the statements of the longer place.
    #[serde(rename = "backWords")]
    back_words: Vec<usize>,
}

/// What:
///     The number of the 80 worked-example texts whose cut word counts match the recorded lists.
/// Why:
///     Pinning the measured number makes a later change to the cutter or its Unicode table show up as a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MATCHING_WORKED_TEXTS = 80;
/// ```
const MATCHING_WORKED_TEXTS: usize = 80;

/// What:
///     The words of one sentence built into the very long line test.
/// Why:
///     More than six words keeps every copied sentence a separate statement,
///     so the line produces the expected statement count rather than one joined statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_LINE_SENTENCE = 'This long line holds many separate statements of enough words.';
/// ```
const LONG_LINE_SENTENCE: &str = "This long line holds many separate statements of enough words.";

/// What:
///     How many sentences the very long line test repeats without a line break.
/// Why:
///     Enough to cross buffer growth and make a quadratic cut visible,
///     while keeping the test quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_LINE_SENTENCE_COUNT = 500;
/// ```
const LONG_LINE_SENTENCE_COUNT: usize = 500;

/// What:
///     Runs the statement cut and returns only the word counts in order.
/// Why:
///     The worked-examples fixture records word counts rather than statement texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordCountsOf(text: string): number[] {
///   return statementsOfPlace(text).map((statement) => statement.wordCount);
/// }
/// ```
fn word_counts_of(text: &str) -> Vec<usize> {
    let statements: Vec<Statement> = statements_of_place(text);
    return statements
        .iter()
        .map(|statement| return statement.word_count)
        .collect();
}

/// What:
///     Checks how many of the worked-example texts cut to the recorded statement word counts.
/// Why:
///     The fixture fixed the method of cutting statements for the judged pairs,
///     and every recorded list must stay what the cutter produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the worked examples cut to the recorded statement word counts', () => {
///   expect(matches).toBe(MATCHING_WORKED_TEXTS);
/// });
/// ```
#[test]
fn the_worked_examples_cut_to_the_recorded_statement_word_counts() {
    let examples: Vec<WorkedExample> = serde_json::from_str(include_str!(
        "../fixtures/rule-for-places-worked-examples.json"
    ))
    .expect("the worked-places fixture is JSON");
    let mut matching: usize = 0;
    let mut mismatches: Vec<String> = Vec::new();
    for example in examples.iter() {
        let a_words: usize = word_count(example.a.as_str());
        let b_words: usize = word_count(example.b.as_str());
        let a_is_shorter: bool = a_words <= b_words;
        let shorter_text: &str = if a_is_shorter {
            example.a.as_str()
        } else {
            example.b.as_str()
        };
        let longer_text: &str = if a_is_shorter {
            example.b.as_str()
        } else {
            example.a.as_str()
        };
        let shorter_got: Vec<usize> = word_counts_of(shorter_text);
        if shorter_got == example.statement_words {
            matching += 1;
        } else {
            mismatches.push(format!(
                "{} shorter: recorded {:?}, cut {:?}",
                example.id, example.statement_words, shorter_got
            ));
        }
        let longer_got: Vec<usize> = word_counts_of(longer_text);
        if longer_got == example.back_words {
            matching += 1;
        } else {
            mismatches.push(format!(
                "{} longer: recorded {:?}, cut {:?}",
                example.id, example.back_words, longer_got
            ));
        }
    }
    assert_eq!(
        matching, MATCHING_WORKED_TEXTS,
        "mismatches: {mismatches:?}"
    );
}

/// What:
///     Checks that a short sentence joins its neighbour,
///     that a short sentence joins a long one,
///     and that a whitespace-only line adds no statement.
/// Why:
///     Step 5 glues sentences under six words onto the one beside them,
///     and a blank line between paragraphs must not create an empty statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('short sentences join their neighbours and empty lines add nothing', () => { ... });
/// ```
#[test]
fn short_sentences_join_their_neighbours_and_empty_lines_add_nothing() {
    let first_line: &str = "Short one. This sentence carries seven words in it. Tiny end.";
    let second_line: &str = "This final sentence also carries seven words. No end here";
    let text: String = format!("{first_line}\n   \n{second_line}\n");
    let statements: Vec<Statement> = statements_of_place(text.as_str());
    let expected_first: &str = "Short one. This sentence carries seven words in it. Tiny end.";
    let expected_second: &str = "This final sentence also carries seven words. No end here";
    assert_eq!(statements.len(), 2);
    assert_eq!(statements[0].text, expected_first);
    assert_eq!(statements[0].word_count, word_count(expected_first));
    assert_eq!(statements[1].text, expected_second);
    assert_eq!(statements[1].word_count, word_count(expected_second));
}

/// What:
///     Checks that a line without a full stop stays one statement with its whole text.
/// Why:
///     A line that ends without punctuation must not lose its words or split on spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a text without a full stop is one statement', () => { ... });
/// ```
#[test]
fn a_text_without_a_full_stop_is_one_statement() {
    let text: &str = "A line with no final punctuation stays one whole statement";
    let statements: Vec<Statement> = statements_of_place(text);
    assert_eq!(statements.len(), 1);
    assert_eq!(statements[0].text, text);
    assert_eq!(statements[0].word_count, word_count(text));
}

/// What:
///     Checks that abbreviations and file names with dots do not start a new statement.
/// Why:
///     `rerank_api.rs` and `e.g.` hold dots that belong to one sentence,
///     and cutting there would send a fragment to the reranker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('abbreviations and file names stay inside their sentence', () => { ... });
/// ```
#[test]
fn abbreviations_and_file_names_stay_inside_their_sentence() {
    let first: &str = "The notes in rerank_api.rs explain why each request keeps its key.";
    let second: &str = "See e.g. the section on retries for details.";
    let text: String = format!("{first} {second}");
    let statements: Vec<Statement> = statements_of_place(text.as_str());
    assert_eq!(statements.len(), 2);
    assert_eq!(statements[0].text, first);
    assert_eq!(statements[0].word_count, word_count(first));
    assert_eq!(statements[1].text, second);
    assert_eq!(statements[1].word_count, word_count(second));
}

/// What:
///     Checks that one very long line cuts every sentence into its own statement.
/// Why:
///     Places are read line by line from paragraphs that can be very long,
///     and the cut must keep every sentence rather than stop at a size limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one very long line keeps every long sentence', () => { ... });
/// ```
#[test]
fn one_very_long_line_keeps_every_long_sentence() {
    let text: String = format!("{LONG_LINE_SENTENCE} ").repeat(LONG_LINE_SENTENCE_COUNT);
    let statements: Vec<Statement> = statements_of_place(text.as_str());
    assert_eq!(statements.len(), LONG_LINE_SENTENCE_COUNT);
    let expected_words: usize = word_count(LONG_LINE_SENTENCE);
    for statement in statements.iter() {
        assert_eq!(statement.word_count, expected_words);
        assert_eq!(statement.text, LONG_LINE_SENTENCE);
    }
}
