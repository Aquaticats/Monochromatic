//! What:
//!     The confirmation screen shown before undoing the last change.
//! Why:
//!     Undo names how long ago the change happened and what will be taken back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function undoConfirmationScreen(undo: UndoConfirmation, now: number): Screen
//! ```

/// What:
///     `crate::rule::Expiry` is the stored end a restored decision carries:
///     forever,
///     until the PC restarts or at one moment.
/// Why:
///     The second sentence says how long a restored decision again lasts,
///     so undo reads the stored end of the answer it puts back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry } from '../rule.ts';
/// ```
use crate::rule::Expiry;
/// What:
///     `crate::screen::Screen` is the screen value this builder returns:
///     its lines and at most one question.
/// Why:
///     Undo is lines plus its confirmation question,
///     and `Screen::new` holds both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` and `Span` are one logical screen line
///     and one styled text run inside it.
/// Why:
///     Undo builds each sentence from spans and keeps a program path unbreakable by giving it a `Span` of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Line,
    Span,
};
/// What:
///     `crate::screen::question::confirmation_question` builds the `y` or Enter question
///     with the shared confirmation meanings.
/// Why:
///     Undo asks before taking back a change,
///     so the question matches every other confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::program_file_name` takes the file name of a program path
///     and `sanitized_path` escapes a full path for one screen line.
/// Why:
///     Undo names a program file in its first sentence and shows the folder path below it,
///     both safe against control characters in a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programFileName, sanitizedPath } from './rows.ts';
/// ```
use crate::screen::rows::{
    program_file_name,
    sanitized_path,
};
/// What:
///     `crate::screen::text` helpers:
///     `format_ago` speaks elapsed time,
///     `format_remaining` speaks a remaining duration and `sanitize_external` escapes outside text.
/// Why:
///     Undo says how long ago the change happened,
///     how long a restored decision lasts,
///     and keeps stranger rule names safe on screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatAgo, formatRemaining, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_ago,
    format_remaining,
    sanitize_external,
};
/// What:
///     `crate::screen::values` records undo reads:
///     `RuleChoice` describes an existing rule,
///     `UndoAfter` says what holds after undo,
///     `UndoConfirmation` is the screen's input
///     and `UndoneChange` names the earlier change.
/// Why:
///     Undo renders every earlier change kind and what truly follows it
///     from these plain records instead of reading stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice, UndoAfter, UndoConfirmation, UndoneChange } from './values.ts';
/// ```
use crate::screen::values::{
    RuleChoice,
    UndoAfter,
    UndoConfirmation,
    UndoneChange,
};

/// What:
///     `indented_line` wraps one sentence in the two-space screen margin.
/// Why:
///     Undo lines share the indentation of every confirmation screen.
fn indented_line(text: &str) -> Line {
    // What: `format!` builds an owned `String` and `&full` borrows it for `Line::plain`.
    // Why: Every undo sentence starts with the same two-space margin.
    let full: String = format!("  {text}");
    return Line::plain(&full);
}

/// What:
///     `undo_rule_phrase` writes the relative clause that says what an existing rule did.
/// Why:
///     `you deleted the rule "X", which ...` needs a verb phrase that reads as one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoRulePhrase(rule: RuleChoice): string
/// ```
fn undo_rule_phrase(rule: &RuleChoice) -> String {
    // `local_port.or(remote_port)` picks the one port a rule names, when it has one.
    let port: Option<u16> = rule.local_port.or(rule.remote_port);
    // What: `match` on `Option<u16>` picks the present port phrase or the absent empty text.
    // Why: A rule without a port reads as one sentence with no port clause.
    let port_text: String = match port {
        Some(value) => format!(" on port {value}"),
        None => String::new(),
    };
    // `match` picks incoming visitors and outgoing programs separately.
    match rule.direction {
        crate::rule::Direction::Incoming => {
            let networks: String = crate::screen::rule_choices::network_phrase(&rule.networks);
            if rule.action == crate::rule::Action::Allow {
                return format!("lets in {networks}{port_text}");
            }
            return format!("keeps out {networks}{port_text}");
        }
        crate::rule::Direction::Outgoing => {
            let name: String = match &rule.program_path {
                Some(path) => program_file_name(path),
                None => "a program".to_string(),
            };
            if rule.action == crate::rule::Action::Allow {
                return format!("lets {name} use the internet{port_text}");
            }
            return format!("keeps {name} off the internet{port_text}");
        }
    }
}

/// What:
///     `rule_undo_subject` names the rule by its Windows name when known and always its port when it has one.
/// Why:
///     The person must know which rule an undo takes back or restores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleUndoSubject(rule: RuleChoice, name: string | undefined): string
/// ```
fn rule_undo_subject(
    rule: &RuleChoice,
    name: Option<&String>,
) -> String {
    let phrase: String = undo_rule_phrase(rule);
    // What: `match name` picks the quoted Windows name when present and an unnamed phrase otherwise;
    //       `sanitize_external(text)` copies the borrowed name into owned safe text.
    // Why: A deleted rule is named when Windows gave it a name, and described otherwise.
    match name {
        Some(text) => {
            let safe_name: String = sanitize_external(text);
            return format!("the rule \"{safe_name}\", which {phrase}");
        }
        None => return format!("a rule that {phrase}"),
    }
}

/// What:
///     `restored_lasting_clause` says how long a restored stored decision or rule keeps its action.
/// Why:
///     After undo of a changed duration the person reads how long the restored decision holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoredLastingClause(expiry: Expiry, now: number): string
/// ```
fn restored_lasting_clause(
    expiry: Expiry,
    now_unix_seconds: i64,
) -> String {
    // `match` picks the length wording for each stored end kind.
    match expiry {
        // `String::new()` is the empty owned text: forever adds no duration clause.
        Expiry::Forever => return String::new(),
        Expiry::UntilRestart {
            ..
        } => return " until the PC restarts".to_string(),
        Expiry::At {
            unix_seconds,
        } => {
            // `.saturating_sub` subtracts `now` without going below zero.
            let remaining: i64 = unix_seconds.saturating_sub(now_unix_seconds);
            return format!(" {}", format_remaining(remaining));
        }
    }
}

/// What:
///     `undo_after_sentence` says what is truly so after undo removed the change.
/// Why:
///     The sentence restores the accepted wording when an earlier decision returns,
///     or says what Windows does when nobody has decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoAfterSentence(wasAllowed: boolean, after: UndoAfter, now: number): string
/// ```
fn undo_after_sentence(
    was_allowed: bool,
    after: &UndoAfter,
    now_unix_seconds: i64,
) -> String {
    // `match` picks the recorded outcome instead of guessing from the change kind.
    match after {
        UndoAfter::EarlierDecision {
            action,
            expiry,
        } => {
            // `match action` picks between the two stored outcomes as `&str` literals.
            let outcome: &str = match action {
                crate::rule::Action::Allow => "It will be allowed again",
                crate::rule::Action::Block => "It will be blocked again",
            };
            // What: `Some(end)` unwraps the optional stored expiry and `None` adds no clause.
            // Why: A lasting earlier decision has no duration to speak.
            let lasting: String = match expiry {
                Some(end) => restored_lasting_clause(*end, now_unix_seconds),
                None => String::new(),
            };
            return format!("{outcome}{lasting}.");
        }
        UndoAfter::NobodyDecided {
            windows_allows,
        } => {
            if *windows_allows {
                if was_allowed {
                    return "Nobody has decided about it then, and it can still use the internet."
                        .to_string();
                }
                return "It can use the internet again.".to_string();
            }
            if was_allowed {
                return "It will be stopped again until you decide.".to_string();
            }
            return "Nobody has decided about it then, and Windows goes on stopping it."
                .to_string();
        }
        UndoAfter::PortVisitors {
            ..
        } => return String::new(),
        UndoAfter::NotRecorded => return "What you decided is taken back.".to_string(),
    }
}

/// What:
///     `rule_return_sentence` says an existing rule comes back or goes back to what it did before,
///     and how long a restored stored answer lasts.
/// Why:
///     Deleting or changing an own answer has a stored duration that must be read again after undo,
///     while a Windows rule keeps the existing sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleReturnSentence(changed: boolean, after: UndoAfter, now: number): string
/// ```
fn rule_return_sentence(
    changed: bool,
    after: &UndoAfter,
    now_unix_seconds: i64,
) -> String {
    // `match` adds the stored duration only when the record names one.
    let expiry: Option<Expiry> = match after {
        UndoAfter::EarlierDecision {
            action: _,
            expiry,
        } => *expiry,
        UndoAfter::NobodyDecided {
            ..
        }
        | UndoAfter::PortVisitors {
            ..
        }
        | UndoAfter::NotRecorded => None,
    };
    // `if` picks between a deleted rule returning and a changed rule reverting.
    let base: &str = if changed {
        "It goes back to what it did before"
    } else {
        "It comes back"
    };
    // `Option::Some` says how long the restored stored decision holds.
    match expiry {
        Some(end) => {
            let lasting: String = restored_lasting_clause(end, now_unix_seconds);
            return format!("{base}{lasting}.");
        }
        None => return format!("{base}."),
    }
}

/// What:
///     `undo_confirmation_screen` says how long ago the last change happened and what undo will do.
/// Why:
///     `wfwc undo` confirms what returns to the firewall,
///     including a deleted rule's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoConfirmationScreen(undo: UndoConfirmation, now: number): Screen
/// ```
pub fn undo_confirmation_screen(
    undo: &UndoConfirmation,
    now_unix_seconds: i64,
) -> Screen {
    // What: `Vec::new()` starts an empty owned list of `Line`.
    // Why: The confirmation adds one line per undone change kind and the question line.
    let mut lines: Vec<Line> = Vec::new();
    let seconds_ago: i64 = now_unix_seconds.saturating_sub(undo.changed_at_unix_seconds);
    let ago: String = format_ago(seconds_ago);
    // `match` picks the earlier change's kind without moving the borrowed value.
    match &undo.change {
        UndoneChange::ProgramAllowed {
            path,
        } => {
            let file_name: String = program_file_name(path);
            let after: String = undo_after_sentence(true, &undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you allowed {file_name}. {after}"
            )));
            let path_spans: Vec<Span> =
                Vec::from([Span::plain("  "), Span::unbreakable(path.as_str())]);
            lines.push(Line::new(path_spans));
        }
        UndoneChange::ProgramBlocked {
            path,
        } => {
            let file_name: String = program_file_name(path);
            let after: String = undo_after_sentence(false, &undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you blocked {file_name}. {after}"
            )));
            let path_spans: Vec<Span> =
                Vec::from([Span::plain("  "), Span::unbreakable(path.as_str())]);
            lines.push(Line::new(path_spans));
        }
        UndoneChange::FolderAllowed {
            path,
        } => {
            let folder_text: String = sanitized_path(path);
            let after: String = undo_after_sentence(true, &undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you allowed the folder {folder_text}. {after}"
            )));
        }
        UndoneChange::FolderBlocked {
            path,
        } => {
            let folder_text: String = sanitized_path(path);
            let after: String = undo_after_sentence(false, &undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you blocked the folder {folder_text}. {after}"
            )));
        }
        UndoneChange::PortOpened {
            port,
            restored_rule_name,
        } => {
            // `Option<&String>` is either the rule name that returns or nothing.
            let restored: Option<&String> = restored_rule_name.as_ref();
            // `if let Some(rule_name)` runs only when a Windows rule comes back.
            if let Some(rule_name) = restored {
                lines.push(indented_line(&format!(
                    "{ago} you let in visitors on port {port}. They will be turned away again."
                )));
                let safe_name: String = sanitize_external(rule_name);
                lines.push(indented_line(&format!(
                    "The rule \"{safe_name}\" comes back."
                )));
            } else {
                match &undo.after {
                    UndoAfter::PortVisitors {
                        other_rule_name: Some(name),
                        ..
                    } => {
                        let safe_name: String = sanitize_external(name);
                        lines.push(indented_line(&format!(
                            "{ago} you let in visitors on port {port}. The rule \"{safe_name}\" still lets them in."
                        )));
                    }
                    UndoAfter::PortVisitors {
                        rules_read_failed: true,
                        ..
                    } => {
                        lines.push(indented_line(&format!(
                            "{ago} you let in visitors on port {port}. Other rules could not be read, so what happens to visitors now is unknown."
                        )));
                    }
                    _ => {
                        lines.push(indented_line(&format!(
                            "{ago} you let in visitors on port {port}. They will be turned away again."
                        )));
                    }
                }
            }
        }
        UndoneChange::RuleDeleted {
            name,
            rule,
        } => {
            let subject: String = rule_undo_subject(rule, name.as_ref());
            let returned: String = rule_return_sentence(false, &undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you deleted {subject}. {returned}"
            )));
        }
        UndoneChange::RuleChanged {
            name,
            rule,
        } => {
            let subject: String = rule_undo_subject(rule, name.as_ref());
            let returned: String = rule_return_sentence(true, &undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you changed {subject}. {returned}"
            )));
        }
    }
    lines.push(Line::empty());
    // What: `Some(confirmation_question())` wraps the question as the present variant of `Option`;
    //       `None` would mean no question at the end.
    // Why: Undo asks `y` before taking back the last change.
    return Screen::new(lines, Some(confirmation_question()));
}
