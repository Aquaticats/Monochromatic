//! What:
//!     The controls of `settings_text.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('settingsText', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './settings_text.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graph, merged } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    graph,
    merged,
};
/// Reading what was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSettings } from './settings.ts';
/// ```
use crate::settings::read_settings;

/// Settings with these graphs.
fn with(graphs: Vec<Graph>) -> Settings {
    return Settings {
        graphs,
        ..Settings::default()
    };
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_new_file_explains_itself() {
    let text: String = settings_text(&Settings::default(), "");
    assert_eq!(text, NEW_FILE);
    assert_eq!(read_settings(&text), Ok(Settings::default()));
}

#[test]
fn what_is_written_can_be_read_again() {
    let settings: Settings = Settings {
        span: 90,
        is_space_in_percent: false,
        graphs: vec![
            Graph {
                is_stacked: true,
                is_hidden: true,
                span: Some(3_600),
                ..graph(0, &["memory/programs", "a key with \"quotes\""])
            },
            graph(1, &["load/one"]),
        ],
    };
    let text: String = settings_text(&settings, "");
    assert_eq!(read_settings(&text), Ok(settings.clone()));
    assert_eq!(settings_text(&settings, &text), text);
}

#[test]
fn remarks_of_a_person_stay_with_what_they_stand_beside() {
    let old: &str = r#"# mine
span_seconds = 300 # short

# the first one
[[graph]]
lines = [
  "a", # the best one
  "b",
]
width_percent = 20
height_percent = 10
stacked = false

# the second one
[[graph]]
lines = ["c"]
width_percent = 20 # wide enough
height_percent = 10
span_seconds = 60
"#;
    let settings: Settings = Settings {
        span: 600,
        ..with(vec![
            Graph {
                width: 5,
                ..graph(0, &["c"])
            },
            graph(1, &["a", "b"]),
            graph(2, &["d"]),
        ])
    };
    let text: String = settings_text(&settings, old);
    assert_eq!(
        text,
        r#"# mine
span_seconds = 600 # short
used_space = "percent"

# the second one
[[graph]]
lines = ["c"]
width_percent = 50 # wide enough
height_percent = 10

# the first one
[[graph]]
lines = [
  "a", # the best one
  "b",
]
width_percent = 20
height_percent = 10
stacked = false

[[graph]]
lines = ["d"]
width_percent = 20
height_percent = 10
"#
    );
}

#[test]
fn graphs_can_be_written_in_one_line_too() {
    let old: &str = "graph = [{ lines = [\"a\"], width_percent = 20, height_percent = 10 }]\n";
    let settings: Settings = with(vec![Graph {
        width: 3,
        ..graph(0, &["a"])
    }]);
    assert_eq!(read_settings(&settings_text(&settings, old)), Ok(settings));
}

#[test]
fn the_page_of_the_first_start_has_no_graphs_in_the_file() {
    let old: String = settings_text(&with(vec![graph(0, &["a"])]), "");
    assert!(old.contains("[[graph]]\nlines"));
    assert!(!settings_text(&Settings::default(), &old).contains("[[graph]]\nlines"));
}

#[test]
fn a_merged_graph_remembers_what_it_was_made_of() {
    let settings: Settings = with(vec![
        Graph {
            width: 6,
            is_total: true,
            ..merged(
                0,
                vec![
                    Graph {
                        is_total: true,
                        is_stacked: true,
                        span: Some(60),
                        ..graph(0, &["thread/0/user", "thread/0/system"])
                    },
                    merged(1, vec![graph(0, &["a"]), graph(1, &["b", "c"])]),
                ],
            )
        },
        graph(1, &["load/one"]),
    ]);
    let text: String = settings_text(&settings, "");
    assert_eq!(read_settings(&text), Ok(settings.clone()));
    // A second save changes nothing.
    assert_eq!(settings_text(&settings, &text), text);
}

#[test]
fn a_merged_graph_is_easy_to_read_in_the_file() {
    let settings: Settings = with(vec![merged(
        0,
        vec![
            Graph {
                is_total: true,
                ..graph(0, &["thread/0/user", "thread/0/system"])
            },
            graph(0, &["thread/1/user"]),
        ],
    )]);
    let text: String = settings_text(&settings, "used_space = \"percent\"\n");
    assert_eq!(
        text,
        r#"used_space = "percent"
span_seconds = 300

[[graph]]
width_percent = 20
height_percent = 10

[[graph.merged]]
lines = ["thread/0/user", "thread/0/system"]
width_percent = 20
height_percent = 10
total = true

[[graph.merged]]
lines = ["thread/1/user"]
width_percent = 20
height_percent = 10
"#
    );
}

/// A graph and its copy have the same lines,
/// so a remark goes with the one that has the other settings beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('remarks stay with their copy', () => ...);
/// ```
#[test]
fn remarks_stay_with_the_copy_they_stand_beside() {
    let small: Graph = graph(0, &["a"]);
    let large: Graph = Graph {
        width: 9,
        is_stacked: true,
        span: Some(60),
        ..graph(1, &["a"])
    };
    let text: String = settings_text(&with(vec![small.clone(), large.clone()]), "").replacen(
        "\n[[graph]]",
        "\n# the small one\n[[graph]]",
        1,
    );
    let turned: String = settings_text(&with(vec![large.clone(), small.clone()]), &text);
    let (before, after): (&str, &str) = turned
        .split_once("# the small one")
        .expect("the remark is still there");
    assert!(before.contains("width_percent = 90") && !after.contains("width_percent = 90"));
    // A copy that was just made is written behind its original.
    let with_a_third: String = settings_text(&with(vec![small.clone(), small, large]), &text);
    assert_eq!(with_a_third.matches("lines = [\"a\"]").count(), 3);
    assert_eq!(with_a_third.matches("# the small one").count(), 1);
}
