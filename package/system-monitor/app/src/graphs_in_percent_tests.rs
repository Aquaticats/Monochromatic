//! What:
//!     The controls of `graphs_in_percent.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { expect, test } from 'vitest';
//! ```

/// The functions under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './graphs_in_percent.ts';
/// ```
use super::*;
/// What is kept,
/// and the reader of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSettings, type Settings } from './settings.ts';
/// ```
use crate::settings::{
    Settings,
    read_settings,
};
/// The writer of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settingsText } from './settings_text.ts';
/// ```
use crate::settings_text::settings_text;

/// A file as version 0.1.0 wrote it.
const OF_VERSION_0_1_0: &str = r#"# My remark.
span_seconds = 900
used_space = "amount"

[[graph]]
lines = ["load/1", "load/5", "load/15"]
width_percent = 20
height_percent = 10
"#;

/// The page starts anew,
/// and everything else a person had set stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an old file keeps all but its graphs', () => ...);
/// ```
#[test]
fn an_old_file_keeps_all_but_its_graphs() {
    let settings: Settings = read_settings(OF_VERSION_0_1_0).expect("an old file is no mistake");
    assert_eq!(settings.span, 900);
    assert!(!settings.is_space_in_percent);
    assert!(settings.graphs.is_empty());
}

/// Saving over an old file leaves nothing in it that the next start would refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an old file can be saved over', () => ...);
/// ```
#[test]
fn an_old_file_can_be_saved_over() {
    let settings: Settings = Settings {
        graphs: vec![crate::lines_for_tests::graph(
            0,
            &["load/1", "load/5", "load/15"],
        )],
        ..read_settings(OF_VERSION_0_1_0).expect("an old file is no mistake")
    };
    let saved: String = settings_text(&settings, OF_VERSION_0_1_0);
    assert!(saved.contains("# My remark."), "{saved}");
    assert!(!saved.contains(OLD_WIDTH), "{saved}");
    assert_eq!(read_settings(&saved), Ok(settings));
}

/// The short form of a list is found too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an old list in one line is found', () => ...);
/// ```
#[test]
fn an_old_list_in_one_line_is_found() {
    let old: &str = "graph = [{ lines = [\"a\"], width_percent = 20, height_percent = 10 }]\n";
    assert_eq!(without_graphs_in_percent(old), Some(String::new()));
}

/// Files of today,
/// files without graphs and files with a mistake are left to the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.each(others)('%s is no old file', () => ...);
/// ```
#[test]
fn other_files_are_no_old_ones() {
    for text in [
        "",
        "span_seconds = 60\n",
        "[[graph]]\nlines = [\"a\"]\nwidth_twelfths = 2\nheight_twelfths = 1\n",
        "[[graph]\nwidth_percent = 20\n",
        "graph = 3\n",
    ] {
        assert_eq!(without_graphs_in_percent(text), None, "{text}");
    }
}
