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
    assert_eq!(read_settings(""), Ok(Settings::default()));
}

#[test]
fn everything_can_be_written_in_the_file() {
    let text: &str = r#"
span_seconds = 60
used_space = "amount"

[[graph]]
lines = ["memory/programs", "memory/zfs-cache"]
width_twelfths = 4
height_twelfths = 2
stacked = true
hidden = true
span_seconds = 3600

[[graph]]
lines = ["load/one"]
width_twelfths = 10
height_twelfths = 1
"#;
    assert_eq!(
        read_settings(text),
        Ok(Settings {
            span: 60,
            is_space_in_percent: false,
            graphs: vec![
                Graph {
                    id: 0,
                    lines: vec![
                        "memory/programs".to_string(),
                        "memory/zfs-cache".to_string()
                    ],
                    merged: Vec::new(),
                    is_total: false,
                    is_stacked: true,
                    width: 4,
                    height: 2,
                    is_hidden: true,
                    span: Some(3_600),
                },
                Graph {
                    id: 1,
                    lines: vec!["load/one".to_string()],
                    merged: Vec::new(),
                    is_total: false,
                    is_stacked: false,
                    width: 10,
                    height: 1,
                    is_hidden: false,
                    span: None,
                },
            ],
        })
    );
}

#[test]
fn every_step_of_the_page_is_a_size() {
    for size in 1..=WHOLE_PAGE {
        let text: String = format!(
            "[[graph]]\nlines = [\"a\"]\nwidth_twelfths = {size}\nheight_twelfths = {size}\n"
        );
        let settings: Settings = read_settings(&text).expect("the text is right");
        assert_eq!(settings.graphs[0].width, size);
        assert_eq!(settings.graphs[0].height, size);
    }
}

#[test]
fn a_mistake_is_named_with_its_line() {
    for (text, line, words) in [
        (
            "span_seconds = 5",
            1,
            "A time span is between 10 s and 24 h.",
        ),
        ("\nspan_second = 60", 2, "unknown name `span_second`"),
        ("span_seconds = \"5m\"", 1, "expected a whole number"),
        ("used_space = \"bytes\"", 1, "unknown value `bytes`"),
        (
            "[[graph]]\nlines = [\"a\"]\nwidth_twelfths = 13\nheight_twelfths = 1",
            3,
            "between 1 and 12 twelfths",
        ),
        (
            "[[graph]]\nlines = [\"a\"]\nheight_twelfths = 1",
            1,
            "missing name `width_twelfths`",
        ),
        ("span_seconds = 300\nused_space", 2, "expected"),
    ] {
        let mistake: String = mistake_in(text);
        assert!(mistake.starts_with(&format!("Line {line}: ")), "{mistake}");
        assert!(mistake.contains(words), "{mistake}");
    }
}

#[test]
fn a_line_can_be_in_several_graphs_but_once_in_each() {
    let graph: &str = "[[graph]]\nlines = [\"a\"]\nwidth_twelfths = 1\nheight_twelfths = 1\n";
    let copies: Settings = read_settings(&graph.repeat(2)).expect("a graph can have a copy");
    assert_eq!(copies.graphs.len(), 2);
    assert_eq!(copies.graphs[0].lines, copies.graphs[1].lines);
    assert_eq!(
        mistake_in(&graph.replace("\"a\"", "\"a\", \"a\"")),
        "A [[graph]] has the line \"a\" twice."
    );
    assert_eq!(
        mistake_in(&graph.replace("\"a\"", "")),
        "A [[graph]] has no lines."
    );
}

#[test]
fn a_graph_has_lines_or_merged_graphs() {
    let size: &str = "width_twelfths = 1\nheight_twelfths = 1\n";
    let part: &str = "[[graph.merged]]\nlines = [\"b\"]\nwidth_twelfths = 1\nheight_twelfths = 1\n";
    assert_eq!(
        mistake_in(&format!("[[graph]]\n{size}lines = [\"a\"]\n{part}")),
        "A [[graph]] has either lines or merged graphs."
    );
    // A graph can be merged with its own copy.
    let with_its_copy: Settings =
        read_settings(&format!("[[graph]]\n{size}{part}{part}")).expect("this is allowed");
    assert_eq!(with_its_copy.graphs[0].merged.len(), 2);
}
