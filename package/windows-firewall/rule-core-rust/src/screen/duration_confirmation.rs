//! What:
//!     The screen that confirms changing how long one of the person's own answers lasts.
//! Why:
//!     A duration change still names the rule and both durations before asking `y`,
//!     and Enter alone changes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ownDurationConfirmationScreen(change: OwnDurationChange, now: number): Screen
//! ```

/// What:
///     `crate::rule::{ Action, Expiry, Target }` are the stored answer pieces this screen reads.
/// Why:
///     The sentence names the rule's action and target and speaks both durations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Expiry,
    Target,
};
/// What:
///     `crate::screen::Screen` is the screen value this builder returns:
///     its lines and the shared `y` question.
/// Why:
///     The duration confirmation names the rule and both durations
///     and returns one `Screen` whose question the command loop reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::command_values::OwnDurationChange` holds the rule and its new expiry.
/// Why:
///     The screen takes the plain change value rather than reading stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OwnDurationChange } from './command_values.ts';
/// ```
use crate::screen::command_values::OwnDurationChange;
/// What:
///     `crate::screen::layout::Line` builds one plain sentence line.
/// Why:
///     Both lines are plain sentences before wrapping and colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::question::confirmation_question` builds the `y` or Enter question
///     with the shared confirmation meanings.
/// Why:
///     Changing a duration asks with the same words as every other change,
///     and Enter alone leaves the duration as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::program_file_name` names a program target by its file name.
/// Why:
///     A program rule's duration sentence names the program file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programFileName } from './rows.ts';
/// ```
use crate::screen::rows::program_file_name;
/// What:
///     `crate::screen::text::{ format_remaining, sanitize_external }` speak time and make paths safe.
/// Why:
///     A time expiry is spoken from remaining seconds and folder paths are sanitized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatRemaining, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_remaining,
    sanitize_external,
};

/// What:
///     `duration_phrase` writes one expiry as a length of time without `for` or `more`.
/// Why:
///     `will now last 1 hour` and `until now it lasted until you change it` read as plain sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function durationPhrase(expiry: Expiry, now: number): string
/// ```
fn duration_phrase(
    expiry: &Expiry,
    now_unix_seconds: i64,
) -> String {
    // `match` picks each expiry shape without moving the stored rule.
    match expiry {
        Expiry::At {
            unix_seconds,
        } => {
            // `.saturating_sub` subtracts without going below zero for an already passed time.
            let remaining: i64 = unix_seconds.saturating_sub(now_unix_seconds);
            let spoken: String = format_remaining(remaining);
            // `.strip_prefix("for ")` returns the rest without the prefix or `None`.
            let without_for: &str = match spoken.strip_prefix("for ") {
                Some(rest) => rest,
                None => spoken.as_str(),
            };
            // `.replace` removes the word `more` from a remaining-time phrase.
            return without_for.replace(" more ", " ");
        }
        Expiry::UntilRestart {
            ..
        } => return "until the PC restarts".to_string(),
        Expiry::Forever => return "until you change it".to_string(),
    }
}

/// What:
///     `target_phrase` writes what a stored answer covers,
///     with the full folder path or the program's file name.
/// Why:
///     The duration confirmation names the exact answer whose duration changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetPhrase(target: Target): string
/// ```
fn target_phrase(target: &Target) -> String {
    // `match` reads each target kind and keeps the full folder path.
    match target {
        Target::Program {
            path,
            ..
        } => return program_file_name(path),
        Target::Folder {
            path,
        } => return sanitize_external(path.as_str()),
        Target::Port {
            port,
            ..
        } => return format!("port {port}"),
    }
}

/// What:
///     `own_duration_confirmation_screen` says what the answer will last and what it lasted until now.
/// Why:
///     Changing a duration is a change and needs the exact rule and both durations before `y`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownDurationConfirmationScreen(change: OwnDurationChange, now: number): Screen
/// ```
pub fn own_duration_confirmation_screen(
    change: &OwnDurationChange,
    now_unix_seconds: i64,
) -> Screen {
    // `&str` borrows the two fixed words chosen by the stored action.
    let action_word: &str = if change.rule.action == Action::Allow {
        "Allowed"
    } else {
        "Blocked"
    };
    let target: String = target_phrase(&change.rule.target);
    let new_duration: String = duration_phrase(&change.new_expiry, now_unix_seconds);
    let old_duration: String = duration_phrase(&change.rule.expiry, now_unix_seconds);
    // What: `Vec::from([...])` makes the owned line list from a fixed array;
    //       `format!` builds each indented sentence as owned text.
    // Why: The confirmation shows the new duration and the old one before asking.
    let lines: Vec<Line> = Vec::from([
        Line::plain(&format!(
            "  {action_word}: {target} will now last {new_duration}."
        )),
        Line::plain(&format!("  Until now it lasted {old_duration}.")),
        Line::empty(),
    ]);
    return Screen::new(lines, Some(confirmation_question()));
}
