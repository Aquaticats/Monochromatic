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
/// import { AGREED_FILE, about_graphs, agreed_settings, names } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    AGREED_FILE,
    about_graphs,
    agreed_settings,
    names,
};
/// What a person changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Changes } from './what_was_changed.ts';
/// ```
use crate::what_was_changed::Changes;
/// Fails when time grows much faster than the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// Settings with nothing but these changes.
fn with(changes: Changes) -> Settings {
    return Settings {
        changes,
        ..Settings::default()
    };
}

/// The settings in a text without a mistake.
fn read(text: &str) -> Settings {
    return read_settings(text).expect("the text has no mistake");
}

/// A graph with this width.
fn wide(width: u8) -> GraphChanges {
    return GraphChanges {
        width: Some(width),
        ..GraphChanges::default()
    };
}

/// The same content as the agreed file,
/// with one value in each line.
#[test]
fn a_new_file_says_what_was_changed_and_nothing_else() {
    let text: String = settings_text(&agreed_settings(), "");
    assert_eq!(
        text,
        r#"// Settings of Monochromatic System Monitor.
// Change them here or in the window. The window follows as soon as this file is saved.
// Anything left out is as it was at the first start.
{
  "span_seconds": 600,
  "used_space": "amount",
  // These come first, all other graphs follow in their usual order.
  "order": [
    "space",
    "merged/1",
    "processor",
  ],
  "hidden": [
    "pressure/cpu",
  ],
  "graphs": {
    "processor": {
      "width_twelfths": 4,
      "height_twelfths": 2,
      "stacked": false,
    },
    "processor#2": {
      "span_seconds": 3600,
    },
    "merged/1": {
      "made_of": [
        "thread/0",
        "thread/1",
      ],
      "total": true,
    },
    "load": {
      "split": true,
    },
  },
}
"#
    );
    assert_eq!(read(&text), agreed_settings());
    assert_eq!(settings_text(&Settings::default(), ""), NEW_FILE);
}

/// Not even a blank line of a person goes while nothing is different.
#[test]
fn a_text_that_says_the_same_stays_as_it_is() {
    assert_eq!(settings_text(&agreed_settings(), AGREED_FILE), AGREED_FILE);
}

#[test]
fn taking_everything_back_leaves_an_empty_file() {
    let full: String = settings_text(&agreed_settings(), "");
    assert_eq!(settings_text(&Settings::default(), &full), NEW_FILE);
}

#[test]
fn remarks_go_and_move_with_what_they_are_about() {
    let old: &str = r#"// mine
{
  // about the span
  "span_seconds": 60, // a minute
  "order": [
    "a", // first
    "b", // second
  ],
  "graphs": {
    // about a
    "a": { "width_twelfths": 4 /* wide */ },
    // about b
    "b": { "height_twelfths": 2 },
  },
}
"#;
    let mut settings: Settings = read(old);
    settings.span = 90;
    settings.changes.order = names(&["b", "c", "a"]);
    settings.changes.graphs = about_graphs(&[("a", wide(5))]).graphs;
    assert_eq!(
        settings_text(&settings, old),
        r#"// mine
{
  // about the span
  "span_seconds": 90, // a minute
  "order": [
    "b", // second
    "c",
    "a", // first
  ],
  "graphs": {
    // about a
    "a": {
      "width_twelfths": 5, // wide 
    },
  },
}
"#
    );
}

#[test]
fn a_setting_of_the_first_start_stays_only_when_a_person_wrote_it() {
    let old: &str = "{ \"span_seconds\": 300, \"used_space\": \"percent\" }";
    let mut settings: Settings = read(old);
    settings.changes.hidden = names(&["a"]);
    let text: String = settings_text(&settings, old);
    assert!(
        text.contains("\"span_seconds\": 300,") && text.contains("\"percent\""),
        "{text}"
    );
    settings.span = 60;
    settings.is_space_in_percent = false;
    let changed: String = settings_text(&settings, &text);
    assert_eq!(read(&changed), settings);
    settings.span = Settings::default().span;
    settings.is_space_in_percent = true;
    let back: String = settings_text(&settings, &changed);
    assert!(
        !back.contains("span_seconds") && !back.contains("used_space"),
        "{back}"
    );
}

/// A person can write the settings in any order,
/// and new ones go in front of those that come later in a new file.
#[test]
fn a_new_setting_finds_its_place() {
    let old: &str = "{ \"graphs\": { \"a\": { \"total\": true } }, \"span_seconds\": 60 }";
    let mut settings: Settings = read(old);
    settings.changes.hidden = names(&["b"]);
    settings.changes.graphs[0].1.width = Some(4);
    let text: String = settings_text(&settings, old);
    let mut places: Vec<Option<usize>> = Vec::new();
    for name in [
        "hidden",
        "graphs",
        "width_twelfths",
        "total",
        "span_seconds",
    ] {
        places.push(text.find(name));
    }
    assert!(places.is_sorted() && places[0].is_some(), "{text}");
    assert_eq!(read(&text), settings);
}

/// Names come from the computer:
/// a folder can be called anything.
#[test]
fn any_name_can_be_written_and_read() {
    let mut changes: Changes = Changes::default();
    for name in [
        "a \"quoted\" one",
        "back\\slash\\",
        "line\nbreak\r\n\ttab",
        "*/ // /* {[,]}",
        "\u{0}\u{1f}\u{7f}\u{2028}",
        "é 漢 🖥",
        "#2",
        "",
        "${HOME} $(id) `id`",
    ] {
        changes.order.push(name.to_string());
        changes.graphs.push((name.to_string(), wide(3)));
    }
    let settings: Settings = with(changes);
    let text: String = settings_text(&settings, "");
    assert_eq!(read(&text), settings);
    // The second time, the names are looked for in the text.
    let mut next: Settings = settings.clone();
    next.changes.order.reverse();
    assert_eq!(read(&settings_text(&next, &text)), next);
}

/// What the menu copies can be put into the file as it is.
#[test]
fn copied_names_fit_into_the_file() {
    let all: Vec<String> = names(&[
        "processor",
        "space//mnt/a \"b\" \\ c",
        "line\nbreak",
        "chip#2",
    ]);
    assert_eq!(names_for_the_file(&all[..1]), "\"processor\"");
    assert_eq!(names_for_the_file(&[]), "");
    let copied: String = names_for_the_file(&all);
    assert_eq!(
        read(&format!("{{ \"hidden\": [{copied}] }}"))
            .changes
            .hidden,
        all
    );
    let one: String = names_for_the_file(&all[1..2]);
    let about: Settings = read(&format!(
        "{{ \"graphs\": {{ {one}: {{ \"total\": true }} }} }}"
    ));
    assert_eq!(about.changes.graphs[0].0, all[1]);
}

#[test]
fn writing_grows_with_the_number_of_graphs() {
    assert_time_grows_linearly(
        "a settings file with something about every graph",
        100,
        |count: usize| {
            let mut changes: Changes = Changes::default();
            for number in 0..count {
                changes.order.push(format!("thread/{number}"));
                changes.graphs.push((format!("thread/{number}"), wide(3)));
            }
            let settings: Settings = with(changes);
            let old: String = settings_text(&settings, "");
            let mut next: Settings = settings;
            next.changes.order.reverse();
            return (next, old);
        },
        |(settings, old): &mut (Settings, String)| {
            // `black_box` keeps the compiler from leaving out work whose result nobody uses.
            std::hint::black_box(settings_text(settings, old));
        },
    );
}
