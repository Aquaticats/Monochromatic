//! What:
//!     What is said after an allow when an earlier decision of the person still blocks something.
//! Why:
//!     Links can lead from two folders to one program.
//!     When one of them is blocked and the other is allowed,
//!     Windows lets the block win,
//!     and a plain "Done."
//!     would be untrue.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ownBlockWinsScreen(stillBlocked: WindowsPath[], blockedPlace: WindowsPath): Screen
//! ```

/// What:
///     `crate::screen::rows::{ program_file_name, program_place_line, sanitized_path }`
///     give a program's name,
///     the line with its place and a path that is safe to show.
/// Why:
///     The program that stays blocked is named the way every list names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programFileName, programPlaceLine, sanitizedPath } from './rows.ts';
/// ```
use crate::screen::rows::{
    program_file_name,
    program_place_line,
    sanitized_path,
};
/// What:
///     `crate::screen::stopped::command_line` makes a line that ends with a command to type.
/// Why:
///     The person learns how to change the decision that is in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './stopped.ts';
/// ```
use crate::screen::stopped::command_line;
/// What:
///     `crate::screen::{ Line, Screen }` are a line of a screen and the whole screen.
/// Why:
///     The outcome is a few lines without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line, Screen } from './screen.ts';
/// ```
use crate::screen::{
    Line,
    Screen,
};
/// What:
///     `crate::windows_path::WindowsPath` is a path compared without regard to the size of letters.
/// Why:
///     Programs and decided places are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `own_block_wins_screen` says that the allow is stored,
///     which programs stay blocked all the same,
///     and which decision keeps them blocked.
///     `still_blocked` has at least one program.
/// Why:
///     Which of the two decisions should hold is for the person to say,
///     so nothing is taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownBlockWinsScreen(stillBlocked: WindowsPath[], blockedPlace: WindowsPath): Screen
/// ```
pub fn own_block_wins_screen(
    still_blocked: &[WindowsPath],
    blocked_place: &WindowsPath,
) -> Screen {
    let place: String = sanitized_path(blocked_place);
    let mut lines: Vec<Line> = Vec::new();
    // A slice pattern with one name fits a list with exactly one entry.
    if let [program] = still_blocked {
        lines.push(Line::plain(&format!(
            "  This is stored, but {} stays blocked.",
            program_file_name(program)
        )));
        lines.push(program_place_line("  ", program));
        lines.push(Line::plain(&format!(
            "  You blocked {place}, which leads to it too."
        )));
    } else {
        lines.push(Line::plain(&format!(
            "  This is stored, but {} programs stay blocked.",
            still_blocked.len()
        )));
        lines.push(Line::plain(&format!(
            "  You blocked {place}, which leads to them too."
        )));
    }
    lines.push(command_line(
        "  To change that decision:  ",
        &format!("wfwc rules {place}"),
        "",
    ));
    return Screen::new(lines, None);
}
