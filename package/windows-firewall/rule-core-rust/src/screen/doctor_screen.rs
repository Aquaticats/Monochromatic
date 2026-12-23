//! What:
//!     The doctor screen:
//!     one line per check,
//!     trouble details under the line,
//!     and one last sentence on how the PC stands.
//! Why:
//!     Doctor always shows every check in the same order so a person can compare runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function doctorScreen(report: DoctorReport): Screen
//! ```

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::screen::Screen;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::screen::layout::Line;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::screen::text::sanitize_external;

/// What:
///     `doctor_screen` renders every check line and the closing sentence.
/// Why:
///     Each check keeps its name,
///     result word and reason on one line,
///     with trouble explanation and mend command under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorScreen(report: DoctorReport): Screen
/// ```
pub fn doctor_screen(report: &crate::screen::command_values::DoctorReport) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    for check in &report.checks {
        let name: String = sanitize_external(&check.name);
        let reason: String = sanitize_external(&check.reason);
        let result_word: &str = match check.result {
            crate::screen::command_values::DoctorResult::Fine => "fine",
            crate::screen::command_values::DoctorResult::Trouble => "trouble",
            crate::screen::command_values::DoctorResult::CouldNotCheck => "could not check",
        };
        lines.push(Line::plain(&format!("  {name}: {result_word}, {reason}")));
        for detail in &check.details {
            let safe: String = sanitize_external(detail);
            lines.push(Line::plain(&format!("    {safe}")));
        }
    }
    lines.push(Line::empty());
    let last: String = sanitize_external(&report.last_line);
    lines.push(Line::plain(&format!("  {last}")));
    return Screen::new(lines, None);
}
