//! What:
//!     The controls of `settings.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('readSettings', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './settings.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AGREED_FILE, agreed_settings } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    AGREED_FILE,
    agreed_settings,
};

/// What:
///     The mistake in a text,
///     which has to have one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mistakeIn = (text: string): string => ...;
/// ```
fn mistake_in(text: &str) -> String {
    return read_settings(text).expect_err("this text has a mistake");
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn an_empty_file_is_the_first_start() {
    for text in ["", " \n", "{}", "// Nothing yet.\n{\n}\n"] {
        assert_eq!(read_settings(text), Ok(Settings::default()), "{text}");
    }
}

#[test]
fn everything_can_be_written_in_the_file() {
    assert_eq!(read_settings(AGREED_FILE), Ok(agreed_settings()));
}

#[test]
fn every_step_of_the_page_is_a_size() {
    for size in 1..=WHOLE_PAGE {
        let text: String = format!(
            "{{ \"graphs\": {{ \"a\": {{ \"width_twelfths\": {size}, \"height_twelfths\": {size} }} }} }}"
        );
        let settings: Settings = read_settings(&text).expect("the text is right");
        let (_name, graph) = &settings.changes.graphs[0];
        assert_eq!((graph.width, graph.height), (Some(size), Some(size)));
    }
}

#[test]
fn a_mistake_is_named_with_its_line() {
    for (text, line, words) in [
        (
            "{ \"span_seconds\": 5 }",
            1,
            "A time span is between 10 s and 24 h.",
        ),
        (
            "{\n\"span_second\": 60 }",
            2,
            "There is no setting \"span_second\".",
        ),
        (
            "{ \"span_seconds\": \"5m\" }",
            1,
            "This has to be a whole number.",
        ),
        (
            "{ \"span_seconds\": 99999999999999999999 }",
            1,
            "This has to be a whole number.",
        ),
        (
            "{\n\"used_space\":\n\"bytes\" }",
            3,
            "\"percent\" or \"amount\"",
        ),
        ("{\n\"hidden\": \"a\" }", 2, "a list in [ ]"),
        (
            "{\n\"order\": [\n\"a\",\n\"a\"] }",
            4,
            "\"a\" is in this list twice.",
        ),
        (
            "{ \"order\": [],\n\"order\": [] }",
            2,
            "\"order\" is there twice.",
        ),
        (
            "{ \"graphs\": {\n\"a\": { \"width_twelfths\": 13 } } }",
            2,
            "between 1 and 12 twelfths",
        ),
        (
            "{ \"graphs\": {\n\"a\": { \"height_twelfths\": 0 } } }",
            2,
            "between 1 and 12 twelfths",
        ),
        (
            "{ \"graphs\": {\n\"a\": {\n\"wide\": 1 } } }",
            3,
            "A graph has no setting \"wide\".",
        ),
        (
            "{ \"graphs\": { \"a\": {},\n\"a\": {} } }",
            2,
            "\"a\" is there twice.",
        ),
        ("{ \"graphs\": {\n\"a\": 4 } }", 2, "{ }"),
        ("[\n]", 1, "{ }"),
        ("{\n\"order\": []\n\"hidden\": [] }", 3, "comma"),
        ("{\n'order': [] }", 2, "double-quoted"),
    ] {
        let mistake: String = mistake_in(text);
        assert!(
            mistake.starts_with(&format!("Line {line}: ")),
            "{text}\n{mistake}"
        );
        assert!(mistake.contains(words), "{text}\n{mistake}");
    }
}

#[test]
fn what_is_said_about_a_graph_fits_its_name() {
    for (graph, words) in [
        ("\"merged/1\": {}", "\"merged/1\" has to say in \"made_of\""),
        (
            "\"merged/1\": { \"made_of\": [] }",
            "\"merged/1\" has to say in \"made_of\"",
        ),
        (
            "\"mine\": { \"made_of\": [\"a\"] }",
            "begins with \"merged/\"",
        ),
        ("\"a#2\": { \"split\": true }", "neither merged nor a copy"),
        (
            "\"merged/1\": { \"made_of\": [\"a\"], \"split\": true }",
            "neither merged nor a copy",
        ),
        (
            "\"a\": { \"split\": true, \"total\": true }",
            "\"a\" is split",
        ),
        (
            "\"merged/1\": { \"made_of\": [\"merged/1\"] }",
            "made of itself",
        ),
    ] {
        let mistake: String = mistake_in(&format!("{{ \"graphs\": {{\n{graph} }} }}"));
        assert!(mistake.starts_with("Line 2: "), "{graph}\n{mistake}");
        assert!(mistake.contains(words), "{graph}\n{mistake}");
    }
    assert_eq!(
        mistake_in("{ \"hidden\": [\"a\"], \"shown\": [\"b\", \"a\"] }"),
        "\"a\" is both hidden and shown."
    );
}
