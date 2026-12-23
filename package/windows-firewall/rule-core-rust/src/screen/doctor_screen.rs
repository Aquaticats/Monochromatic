//! What:
//!     The doctor screen:
//!     every check with its result first in one column,
//!     trouble details under it,
//!     and one last sentence.
//! Why:
//!     A person scans the result column by word and colour and sees the mend command in command colour.

/// What:
///     `crate::screen::Screen` is the finished screen value this file returns:
///     its lines and at most one question.
/// Why:
///     `doctor_screen` hands back lines without a question,
///     so `wfwc doctor` renders through the shared screen value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` is one logical screen line,
///     `Span` one styled text run inside it and `Emphasis` the colour and weight
///     the result word or mend command asks for.
/// Why:
///     Every doctor check becomes one line of spans,
///     and the mend command is painted with command emphasis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Emphasis,
    Line,
    Span,
};
/// What:
///     `crate::screen::text::sanitize_external` escapes control characters in text
///     that came from outside this program so it stays on one screen line.
/// Why:
///     A check name,
///     its reason,
///     details and the mend command come from Windows and the service,
///     so a hostile name cannot redraw the doctor screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;

/// What:
///     `RESULT_WIDTH` is the fixed column width of the result words `fine`,
///     `trouble` and `not checked` before the check name begins.
/// Why:
///     The longest result word `not checked` fills the column,
///     so every check name starts at the same column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_WIDTH = 12;
/// ```
const RESULT_WIDTH: usize = 12;

/// What:
///     `result_word` turns one `DoctorResult` into the result word
///     and the `Emphasis` colour that word is drawn in.
/// Why:
///     Fine,
///     trouble and not checked are told apart by word and colour,
///     so a person scanning `wfwc doctor` sees a problem without reading the line.
fn result_word(result: crate::screen::command_values::DoctorResult) -> (&'static str, Emphasis) {
    // What: `match` reads which of the three result kinds this check has.
    // Why: Each kind has its own fixed word and colour in the result column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (result) {
    //   case 'fine': return ['fine', Emphasis.Done];
    //   case 'trouble': return ['trouble', Emphasis.Warning];
    //   case 'couldNotCheck': return ['not checked', Emphasis.Name];
    // }
    // ```
    return match result {
        crate::screen::command_values::DoctorResult::Fine => ("fine", Emphasis::Done),
        crate::screen::command_values::DoctorResult::Trouble => ("trouble", Emphasis::Warning),
        crate::screen::command_values::DoctorResult::CouldNotCheck => {
            ("not checked", Emphasis::Name)
        }
    };
}

/// What:
///     `doctor_screen` renders every check of a `DoctorReport`
///     and its closing sentence as one `Screen`.
/// Why:
///     Result,
///     check name and reason share the first line;
///     explanations and the mend command follow indented,
///     so the person sees every problem and the command that mends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorScreen(report: DoctorReport): Screen
/// ```
pub fn doctor_screen(report: &crate::screen::command_values::DoctorReport) -> Screen {
    // What: `Vec::new()` starts an empty owned list of `Line`; `Vec` is the growable
    //       array where `&[Line]` only borrows and `[Line; N]` has a fixed length.
    // Why: Every check adds one or more lines while the report is walked.
    let mut lines: Vec<Line> = Vec::new();
    // `&report.checks` borrows the checks read-only without copying the list.
    for check in &report.checks {
        // Destructuring splits the returned tuple into the result word and its emphasis.
        let (word, emphasis) = result_word(check.result);
        // What: `.saturating_sub` subtracts without going below zero (it stops at `0`),
        //       so a word longer than `RESULT_WIDTH` leaves an empty padding.
        // Why: The column stays aligned and can never panic on a long word.
        let padding: String = " ".repeat(RESULT_WIDTH.saturating_sub(word.len()));
        // `sanitize_external` returns a new owned `String` with control characters escaped.
        let name: String = sanitize_external(&check.name);
        let reason: String = sanitize_external(&check.reason);
        // What: `Vec::from([...])` builds an owned list from a fixed array of spans;
        //       `Span::plain` is unstyled text and `Span::styled` carries the emphasis colour.
        // Why: The first line holds the result column, the check name and its reason as one line.
        let spans: Vec<Span> = Vec::from([
            Span::plain("  "),
            Span::styled(&format!("{word}{padding}"), emphasis),
            Span::plain(&format!("  {name}: {reason}")),
        ]);
        // `with_continuation` sets the column a wrapped second line aligns under.
        lines.push(Line::new(spans).with_continuation(2 + RESULT_WIDTH + 2));
        let indent: String = " ".repeat(2 + RESULT_WIDTH + 2);
        for detail in &check.details {
            let safe: String = sanitize_external(detail);
            lines.push(
                Line::plain(&format!("{indent}{safe}")).with_continuation(2 + RESULT_WIDTH + 2),
            );
        }
        // What: `if let Some(command)` runs only when the check has a mend command;
        //       `check.mend_command` is an `Option<String>`, Rust's "value or nothing" wrapper.
        // Why: A check without a repair command gets no command line.
        if let Some(command) = &check.mend_command {
            let safe: String = sanitize_external(command);
            lines.push(
                Line::new(Vec::from([
                    Span::plain(&indent),
                    Span::plain("Type: "),
                    Span::styled(&safe, Emphasis::Command),
                ]))
                .with_continuation(2 + RESULT_WIDTH + 2),
            );
        }
    }
    // `Line::empty()` is a blank separator line before the closing sentence.
    lines.push(Line::empty());
    let last: String = sanitize_external(&report.last_line);
    lines.push(Line::plain(&format!("  {last}")));
    // What: `Screen::new(lines, None)` wraps the lines and the absent-variant `None` as "no question".
    // Why: `wfwc doctor` asks nothing, so the screen has no question at its end.
    return Screen::new(lines, None);
}
