//! What:
//!     The doctor screen:
//!     every check with its result first in one column,
//!     trouble details under it,
//!     and one last sentence.
//! Why:
//!     A person scans the result column by word and colour and sees the mend command in command colour.

/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use crate::screen::Screen;
/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use crate::screen::layout::{
    Emphasis,
    Line,
    Span,
};
/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use crate::screen::text::sanitize_external;

/// Width of the result column,
/// wide enough for `not checked`.
const RESULT_WIDTH: usize = 12;

/// What:
///     `result_word` writes the result words and their emphasis.
/// Why:
///     Fine,
///     trouble and not checked are told apart by word and colour.
fn result_word(result: crate::screen::command_values::DoctorResult) -> (&'static str, Emphasis) {
    return match result {
        crate::screen::command_values::DoctorResult::Fine => ("fine", Emphasis::Done),
        crate::screen::command_values::DoctorResult::Trouble => ("trouble", Emphasis::Warning),
        crate::screen::command_values::DoctorResult::CouldNotCheck => {
            ("not checked", Emphasis::Name)
        }
    };
}

/// What:
///     `doctor_screen` renders every check and the closing sentence.
/// Why:
///     Result,
///     check name and reason share the first line;
///     explanations and the mend command follow indented.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorScreen(report: DoctorReport): Screen
/// ```
pub fn doctor_screen(report: &crate::screen::command_values::DoctorReport) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    for check in &report.checks {
        let (word, emphasis) = result_word(check.result);
        let padding: String = " ".repeat(RESULT_WIDTH.saturating_sub(word.len()));
        let name: String = sanitize_external(&check.name);
        let reason: String = sanitize_external(&check.reason);
        let spans: Vec<Span> = Vec::from([
            Span::plain("  "),
            Span::styled(&format!("{word}{padding}"), emphasis),
            Span::plain(&format!("  {name}: {reason}")),
        ]);
        lines.push(Line::new(spans).with_continuation(2 + RESULT_WIDTH + 2));
        let indent: String = " ".repeat(2 + RESULT_WIDTH + 2);
        for detail in &check.details {
            let safe: String = sanitize_external(detail);
            lines.push(
                Line::plain(&format!("{indent}{safe}")).with_continuation(2 + RESULT_WIDTH + 2),
            );
        }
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
    lines.push(Line::empty());
    let last: String = sanitize_external(&report.last_line);
    lines.push(Line::plain(&format!("  {last}")));
    return Screen::new(lines, None);
}
