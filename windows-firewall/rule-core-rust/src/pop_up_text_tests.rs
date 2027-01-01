//! What:
//!     Controls the pop-up's words against the accepted testdata.
//! Why:
//!     Every label,
//!     sentence and diagnostic the window shows must match the owner's wording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('pop up text', () => { ... });
//! ```

/// Import the pop-up text functions under test.
/// What:
///     `crate::pop_up_text` holds all label,
///     sentence and diagnostic functions from this crate.
/// Why:
///     Tests compare every function's output with the fixture file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockLabel, allowLabel, durationLabel, ... } from './pop_up_text';
/// ```
use crate::pop_up_text::{
    PopUpDuration,
    allow_label,
    answer_serialization_error,
    block_label,
    choice_list_create_error,
    choice_list_hide_error,
    choice_list_show_error,
    choice_list_show_failed,
    choice_list_style_failed,
    duration_label,
    empty_name_message,
    empty_path_message,
    empty_question_message,
    event_loop_failed,
    event_loop_stop_error,
    invalid_connection_message,
    invalid_question_message,
    message_sentence,
    path_middle_marker,
    pop_up_create_error,
    pop_up_show_error,
    pop_up_window_missing,
    scope_address_label,
    scope_port_label,
    scope_program_label,
    signer_sentence,
    slint_backend_start_error,
    standard_input_read_error,
    stderr_line,
    window_closed_without_answer,
    windows_only_message,
};

/// What:
///     `const FIXTURE` holds the accepted pop-up text file at build time.
/// Why:
///     The accepted words live in testdata beside the other screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = readFileSync('testdata/pop-up-text.txt', 'utf8');
/// ```
const FIXTURE: &str = include_str!("../testdata/pop-up-text.txt");

/// What:
///     `fn section(name) -> Vec<String>` returns the nonblank lines under one testdata heading.
/// Why:
///     Each test compares one headed group of accepted words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function section(name: string): string[]
/// ```
fn section(name: &str) -> Vec<String> {
    // What: Start with no collected lines.
    // Why: The list is built while walking the fixture text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: Remember whether the wanted heading has been seen.
    // Why: Lines before it belong to other sections.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inside = false;
    // ```
    let mut inside = false;
    // What: Walk every fixture line in order.
    // Why: Headings and their following nonblank lines form one section.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of fixture.split('\n')) { ... }
    // ```
    for raw in FIXTURE.lines() {
        // What: Check whether this line is the wanted heading.
        // Why: The heading text alone identifies the section.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const heading = `=== ${name}`;
        // ```
        let heading = format!("=== {name}");
        // What: Handle a heading line by starting or ending collection.
        // Why: Every section ends at the next heading or comment line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (raw === heading) { inside = true; continue; }
        // if (raw.startsWith('=== ') || raw.startsWith('# ')) { inside = false; continue; }
        // ```
        if raw == heading {
            // What: Start collecting this section.
            // Why: The wanted heading was found.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // inside = true;
            // ```
            inside = true;
            continue;
        }
        if raw.starts_with("=== ") || raw.starts_with("# ") {
            // What: Stop collecting on another section or comment.
            // Why: Only this heading's lines belong to the result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // inside = false;
            // ```
            inside = false;
            continue;
        }
        if !inside || raw.trim().is_empty() {
            // What: Skip lines outside the section and blank separators.
            // Why: Blank lines are layout only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!inside || raw.length === 0) continue;
            // ```
            continue;
        }
        // What: Add this accepted line.
        // Why: The comparison uses exact strings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(raw);
        // ```
        lines.push(raw.to_string());
    }
    // What: Return the collected lines for the caller.
    // Why: Each test compares one section as a whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines;
    // ```
    return lines;
}

/// What:
///     Checks the Allow and Block button words against testdata.
/// Why:
///     The action buttons must show the exact owner-chosen labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('button labels', () => { ... });
/// ```
#[test]
fn button_labels_match_the_fixture() {
    assert_eq!(section("Allow button"), vec![allow_label()]);
    assert_eq!(
        section("Block button while counting"),
        vec![block_label(Some(30)), block_label(Some(1))]
    );
    assert_eq!(
        section("Block button after a choice stopped the countdown"),
        vec![block_label(None)]
    );
}

/// What:
///     Checks all eight time labels and the three scope labels against testdata.
/// Why:
///     The time and scope lists must show the exact accepted words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('time and scope labels', () => { ... });
/// ```
#[test]
fn time_and_scope_labels_match_the_fixture() {
    let periods = [
        PopUpDuration::Seconds30,
        PopUpDuration::Minutes5,
        PopUpDuration::Minutes15,
        PopUpDuration::Minutes30,
        PopUpDuration::Hour1,
        PopUpDuration::Hours12,
        PopUpDuration::UntilRestart,
        PopUpDuration::Forever,
    ];
    let labels: Vec<String> = periods
        .iter()
        .map(|period| return duration_label(*period).to_string())
        .collect();
    assert_eq!(section("Time choices"), labels);
    assert_eq!(
        section("Scope choices"),
        vec![
            scope_program_label().to_string(),
            scope_port_label(443, false),
            scope_port_label(5353, true),
            scope_address_label("20.42.65.92"),
        ]
    );
}

/// What:
///     Checks the message and signer sentences,
///     the path marker and every diagnostic against testdata.
/// Why:
///     All remaining person-read words must also live and match here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('sentences and diagnostics', () => { ... });
/// ```
#[test]
fn sentences_and_diagnostics_match_the_fixture() {
    assert_eq!(
        section("Message sentences"),
        vec![
            message_sentence("20.42.65.92", 443, false),
            message_sentence("2001:db8::1", 5353, true),
        ]
    );
    assert_eq!(
        section("Signer sentences"),
        vec![signer_sentence(""), signer_sentence("Lenovo"),]
    );
    assert_eq!(section("Shortened path middle"), vec![path_middle_marker()]);
    assert_eq!(
        section("Question and program diagnostics"),
        vec![
            empty_question_message().to_string(),
            invalid_question_message("missing field `name`"),
            empty_name_message().to_string(),
            empty_path_message().to_string(),
            invalid_connection_message().to_string(),
            standard_input_read_error("bad pipe"),
            windows_only_message().to_string(),
            slint_backend_start_error("no display"),
            pop_up_create_error("no component"),
            pop_up_show_error("hidden"),
            event_loop_failed("stopped"),
            window_closed_without_answer().to_string(),
            pop_up_window_missing().to_string(),
            event_loop_stop_error("no loop"),
            choice_list_show_failed().to_string(),
            choice_list_show_error("no list"),
            choice_list_hide_error("no list"),
            choice_list_create_error("no component"),
            choice_list_style_failed().to_string(),
            answer_serialization_error("bad value"),
            stderr_line(&event_loop_stop_error("no loop")),
        ]
    );
}
