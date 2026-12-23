//! What:
//!     Screens shown after an answer:
//!     Windows' permission window,
//!     leaving without a change,
//!     permission refused,
//!     a failed change,
//!     done screens and nothing to undo.
//! Why:
//!     Outcome wording belongs to the one screen place,
//!     not to the command loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function permissionWindowScreen(): Screen
//! export function doneAfterProgramChangeScreen(action: Action, program: ProgramMatch): Screen
//! ```

/// What:
///     `crate::rule::Action` says whether the finished change allowed or blocked.
/// Why:
///     An allow that followed refusals tells the person to try the program again,
///     while a block does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from '../rule.ts';
/// ```
use crate::rule::Action;
/// What:
///     `crate::screen::Screen` is the screen value these outcome builders return.
/// Why:
///     Outcome screens are lines with no question at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }`:
///     `Line` is one logical screen line,
///     `Span` one text run and `Emphasis` its style such as done or warning.
/// Why:
///     Each outcome screen is built from lines of spans,
///     and a completed change or a failure carries its own emphasis.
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
///     `crate::screen::rows::program_file_name` gets a safe file name from a program path.
/// Why:
///     The retry sentence names the program file without its extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programFileName } from './rows.ts';
/// ```
use crate::screen::rows::program_file_name;
/// What:
///     `crate::screen::stopped::command_line` builds a line holding `wfwc undo`.
/// Why:
///     Done screens point to the undo command with command emphasis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './stopped.ts';
/// ```
use crate::screen::stopped::command_line;
/// What:
///     `crate::screen::text.{ sanitize_external, strip_exe_extension }` make error messages safe
///     and name a program without its `.exe` suffix.
/// Why:
///     Windows may return a message with line breaks,
///     and the retry sentence says `cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal, stripExeExtension } from './text.ts';
/// ```
use crate::screen::text::{
    sanitize_external,
    strip_exe_extension,
};
/// What:
///     `crate::screen::values::ThisNetwork` is the kind of network this PC is on.
/// Why:
///     An opened port lets in people on a home network only,
///     and the last sentence says so when this is another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ThisNetwork } from './values.ts';
/// ```
use crate::screen::values::ThisNetwork;
/// What:
///     `crate::windows_programs::is_never_asked_about` says whether a program is `svchost.exe` or `System`.
/// Why:
///     Nobody starts these two,
///     so nobody can be told to try them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isNeverAskedAbout } from '../windows_programs.ts';
/// ```
use crate::windows_programs::is_never_asked_about;
/// What:
///     `crate::word_lookup_types::ProgramMatch` is the program a finished change applied to.
/// Why:
///     The done screen needs its file name and refusal count to decide whether to say to try again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;

/// What:
///     `done_word_spans` starts a line with two spaces and the green-bold `Done.` emphasis.
/// Why:
///     Every completed change begins with the same `Done.` meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneWordSpans(): Span[] { return [Span.plain('  '), Span.styled('Done.', 'done')]; }
/// ```
fn done_word_spans() -> Vec<Span> {
    // What: `Vec::from([...])` turns a fixed array of spans into an owned list;
    //       `Span::plain` is unstyled text and `Span::styled` carries the `Emphasis` style.
    // Why: Every completed change line starts with the same `Done.` word and colour.
    return Vec::from([Span::plain("  "), Span::styled("Done.", Emphasis::Done)]);
}

/// What:
///     `undo_hint_line` builds the `Changed your mind? wfwc undo works for one minute.` line.
/// Why:
///     Every change except undo itself can be taken back for one minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoHintLine(): Line
/// {
///   return commandLine('  Changed your mind?  ', 'wfwc undo', '  works for one minute.');
/// }
/// ```
fn undo_hint_line() -> Line {
    return command_line(
        "  Changed your mind?  ",
        "wfwc undo",
        "  works for one minute.",
    );
}

/// What:
///     `done_undo_hint_line` builds the one line with `Done.` followed by the undo hint.
/// Why:
///     A folder change,
///     a rule deletion and an allow with no refusal print this same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneUndoHintLine(): Line {
///   return Line.new([Span.plain('  '), Span.styled('Done.', 'done'),
///     Span.plain(' Changed your mind?  '), Span.styled('wfwc undo', 'command'),
///     Span.plain('  works for one minute.')]);
/// }
/// ```
fn done_undo_hint_line() -> Line {
    let spans: Vec<Span> = Vec::from([
        Span::plain("  "),
        Span::styled("Done.", Emphasis::Done),
        Span::plain(" Changed your mind?  "),
        Span::styled("wfwc undo", Emphasis::Command),
        Span::plain("  works for one minute."),
    ]);
    // `Line::new` wraps the runs as one logical screen line before wrapping.
    return Line::new(spans);
}

/// What:
///     `permission_window_screen` tells the person that Windows asks for permission in its own window.
/// Why:
///     The program shows this line without the recording's bracketed note before Windows opens its permission window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permissionWindowScreen(): Screen
/// ```
pub fn permission_window_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain(
        "  Windows asks for your permission in its own window.",
    )]);
    // What: `None` is the absent variant of `Option`, here "this screen asks no question".
    // Why: The permission window is Windows' own; wfwc only tells the person to expect it.
    return Screen::new(lines, None);
}

/// What:
///     `nothing_changed_screen` says nothing was changed after leaving a question.
/// Why:
///     Pressing Enter alone leaves without changing anything and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nothingChangedScreen(): Screen
/// ```
pub fn nothing_changed_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain("  Nothing was changed.")]);
    return Screen::new(lines, None);
}

/// What:
///     `permission_denied_screen` says Windows' permission window was answered No and nothing changed.
/// Why:
///     Without Windows' permission no firewall rule changes,
///     and the outcome says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permissionDeniedScreen(): Screen
/// ```
pub fn permission_denied_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain(
        "  You did not give permission, so nothing was changed.",
    )]);
    return Screen::new(lines, None);
}

/// What:
///     `change_failed_screen` says the change did not work and quotes the reason.
/// Why:
///     The reason may come from Windows or from wfwc,
///     so the screen names neither and claims no state it cannot prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeFailedScreen(message: string): Screen
/// ```
pub fn change_failed_screen(message: &str) -> Screen {
    let warning_spans: Vec<Span> =
        Vec::from([Span::styled("  That did not work.", Emphasis::Warning)]);
    // What: `sanitize_external` copies the message into owned text with control characters escaped;
    //       `format!` builds the indented `String` from it.
    // Why: A message from Windows must not break the line or fake another screen line.
    let safe_message: String = sanitize_external(message);
    let second: String = format!("  {safe_message}");
    let lines: Vec<Line> = Vec::from([Line::new(warning_spans), Line::plain(&second)]);
    return Screen::new(lines, None);
}

/// What:
///     `done_after_program_change_screen` says a program change finished and points to undo.
/// Why:
///     An allowed program that was refused says `Try again in cargo.`,
///     while a program that was never refused only says done and undo.
///     So do `svchost.exe` and `System`:
///     they are parts of Windows that nobody starts,
///     and Windows tries again by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneAfterProgramChangeScreen(action: Action, program: ProgramMatch): Screen
/// ```
pub fn done_after_program_change_screen(
    action: Action,
    program: &ProgramMatch,
) -> Screen {
    let somebody_starts_it: bool = !is_never_asked_about(&program.path);
    // Only a program that was stopped has something to try again.
    if action == Action::Allow && program.refused_count > 0 && somebody_starts_it {
        let file_name: String = program_file_name(&program.path);
        // `strip_exe_extension` returns the name without its `.exe` suffix for the retry sentence.
        let stem: String = strip_exe_extension(&file_name);
        // `mut` allows pushing one more span onto the owned list returned by `done_word_spans`.
        let mut first_spans: Vec<Span> = done_word_spans();
        first_spans.push(Span::plain(&format!(" Try again in {stem}.")));
        let lines: Vec<Line> = Vec::from([Line::new(first_spans), undo_hint_line()]);
        return Screen::new(lines, None);
    }
    let lines: Vec<Line> = Vec::from([done_undo_hint_line()]);
    return Screen::new(lines, None);
}

/// What:
///     `done_after_folder_change_screen` says a folder change finished and points to undo.
/// Why:
///     A folder rule prints `Done.` and the undo hint on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneAfterFolderChangeScreen(): Screen
/// ```
pub fn done_after_folder_change_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([done_undo_hint_line()]);
    return Screen::new(lines, None);
}

/// What:
///     `done_after_open_port_screen` says the home network can now reach the port and adds the router note,
///     or says who still stays out when this PC is not on a home network.
/// Why:
///     Opening a port lets in people at home,
///     while a friend elsewhere also needs the router to let them in.
///     On another network the first try would fail right after "Done.",
///     and the person would look for the fault in the wrong place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneAfterOpenPortScreen(thisNetwork: ThisNetwork): Screen
/// ```
pub fn done_after_open_port_screen(this_network: ThisNetwork) -> Screen {
    let mut first_spans: Vec<Span> = done_word_spans();
    first_spans.push(Span::plain(" The firewall lets your home network in."));
    let who_else_line: &str = match this_network {
        ThisNetwork::Home => "  A friend somewhere else also needs your router to let them in.",
        ThisNetwork::Public => {
            "  Windows takes the network this PC is on for a public one, so nobody there gets in yet."
        }
        ThisNetwork::Work => "  This PC is on a work network now, so nobody there gets in.",
    };
    let lines: Vec<Line> = Vec::from([
        Line::new(first_spans),
        Line::plain(who_else_line),
        undo_hint_line(),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `done_after_rule_delete_screen` says an existing rule was deleted and points to undo.
/// Why:
///     Deleting a Windows rule is confirmed with the same done and undo line as a folder change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneAfterRuleDeleteScreen(): Screen
/// ```
pub fn done_after_rule_delete_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([done_undo_hint_line()]);
    return Screen::new(lines, None);
}

/// What:
///     `done_after_undo_screen` says undo finished,
///     with no further undo hint.
/// Why:
///     The undo screen ends with plain `Done.` because there is no second undo to offer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneAfterUndoScreen(): Screen
/// ```
pub fn done_after_undo_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::new(done_word_spans())]);
    return Screen::new(lines, None);
}

/// What:
///     `nothing_to_undo_screen` says there is nothing to undo.
/// Why:
///     `wfwc undo` with no last change reports that plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nothingToUndoScreen(): Screen
/// ```
pub fn nothing_to_undo_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain("  There is nothing to undo.")]);
    return Screen::new(lines, None);
}

/// What:
///     `undo_too_late_screen` says the last change is older than one minute and points to `wfwc rules`.
/// Why:
///     `wfwc undo` after the one-minute window reports why it cannot undo and how to change the rule by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoTooLateScreen(): Screen
/// ```
pub fn undo_too_late_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Your last change is more than a minute old, so it cannot be undone."),
        command_line("  To change it by hand:  ", "wfwc rules", ""),
    ]);
    return Screen::new(lines, None);
}
