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
///     `crate::rule::{ Action, Expiry }` are the stored decision pieces a restored answer carries.
/// Why:
///     The second sentence says whether the program is allowed or blocked again and how long that holds.
use crate::rule::{
    Action,
    Expiry,
};
/// What:
///     `crate::screen::Screen` is the screen value this builder returns.
/// Why:
///     Undo is lines plus its confirmation question.
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ Line, Span }` are the screen structure pieces.
/// Why:
///     Undo lines are built from spans.
use crate::screen::layout::{
    Line,
    Span,
};
/// What:
///     `crate::screen::question::confirmation_question` builds the `y` question.
/// Why:
///     Undo asks before changing anything.
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::{ program_file_name, sanitized_path }` name paths safely.
/// Why:
///     Undo shows the program or folder path safely.
use crate::screen::rows::{
    program_file_name,
    sanitized_path,
};
/// What:
///     `crate::screen::text::{ format_ago, format_remaining, sanitize_external }` speak elapsed time and escape external text.
/// Why:
///     Undo says how long ago the change happened,
///     how long a restored decision lasts,
///     and keeps stranger names safe.
use crate::screen::text::{
    format_ago,
    format_remaining,
    sanitize_external,
};
/// What:
///     `crate::screen::values::{ RuleChoice, UndoAfter, UndoConfirmation, UndoneChange }` are the undo shapes.
/// Why:
///     Undo renders every earlier change kind and what truly follows it.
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
    match name {
        Some(text) => {
            let safe_name: String = sanitize_external(text);
            return format!("the rule \"{safe_name}\", which {phrase}");
        }
        None => return format!("a rule that {phrase}"),
    }
}

/// What:
///     `changed_thing` says whether the undone change named one program or a whole folder.
/// Why:
///     A restored folder decision speaks about the programs inside it,
///     while a program decision speaks about the one program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangedThing = 'program' | 'folder';
/// ```
#[derive(Clone, Copy)]
enum ChangedThing {
    /// One program file changed.
    Program,
    /// One folder changed.
    Folder,
}

/// What:
///     `restored_action_phrase` says what a restored decision does to the changed thing.
/// Why:
///     The person reads whether the program or folder's programs will be allowed or blocked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoredActionPhrase(thing: ChangedThing, action: Action): string
/// ```
fn restored_action_phrase(
    thing: ChangedThing,
    action: Action,
) -> String {
    // `match` picks the words for a program and for a folder's programs separately.
    let subject: &str = match thing {
        ChangedThing::Program => "it",
        ChangedThing::Folder => "its programs",
    };
    // `match` picks the action the restored decision takes.
    let outcome: &str = match action {
        Action::Allow => "will be allowed again",
        Action::Block => "will be blocked again",
    };
    return format!("{subject} {outcome}");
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
        Expiry::Forever => return " until you change it".to_string(),
        Expiry::UntilRestart {
            ..
        } => return " until the PC restarts".to_string(),
        Expiry::At {
            unix_seconds,
        } => {
            let remaining: i64 = unix_seconds.saturating_sub(now_unix_seconds);
            return format!(" {}", format_remaining(remaining));
        }
    }
}

/// What:
///     `undo_after_sentence` says what is truly so after undo removed the change.
/// Why:
///     The sentence names a returning earlier decision or says nobody has decided and what Windows does then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoAfterSentence(thing: ChangedThing, after: UndoAfter, now: number): string
/// ```
fn undo_after_sentence(
    thing: ChangedThing,
    after: UndoAfter,
    now_unix_seconds: i64,
) -> String {
    // `match` picks the recorded outcome instead of guessing from the change kind.
    match after {
        UndoAfter::EarlierDecision {
            action,
            expiry,
        } => {
            let action_phrase: String = restored_action_phrase(thing, action);
            let lasting: String = match expiry {
                Some(end) => restored_lasting_clause(end, now_unix_seconds),
                None => String::new(),
            };
            return format!("Your earlier decision comes back: {action_phrase}{lasting}.");
        }
        UndoAfter::NobodyDecided {
            windows_allows,
        } => {
            // `if` picks the Windows default that holds on this PC.
            if windows_allows {
                return "After this, nobody has decided about it, and Windows lets programs go out by default on this PC.".to_string();
            }
            return "After this, nobody has decided about it, and Windows blocks programs from going out by default on this PC.".to_string();
        }
        UndoAfter::NotRecorded => {
            return "Your decision is taken back; then an earlier decision of yours applies, or nobody has decided and Windows decides as usual.".to_string();
        }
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
    after: UndoAfter,
    now_unix_seconds: i64,
) -> String {
    // `match` adds the stored duration only when the record names one.
    let expiry: Option<Expiry> = match after {
        UndoAfter::EarlierDecision {
            action: _,
            expiry,
        } => expiry,
        UndoAfter::NobodyDecided {
            ..
        } => None,
        UndoAfter::NotRecorded => None,
    };
    // `if` picks between a deleted rule returning and a changed rule reverting.
    let base: &str = if changed {
        "It goes back to what it did before"
    } else {
        "It comes back"
    };
    // `Option::Some` says how long the restored stored answer holds.
    match expiry {
        Some(end) => {
            let lasting: String = restored_lasting_clause(end, now_unix_seconds);
            // `starts_with` joins an "until" clause with " and stays", while a measured length follows directly.
            if lasting.starts_with(" until") {
                return format!("{base} and stays{lasting}.");
            }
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
    let mut lines: Vec<Line> = Vec::new();
    let seconds_ago: i64 = now_unix_seconds.saturating_sub(undo.changed_at_unix_seconds);
    let ago: String = format_ago(seconds_ago);
    // `match` picks the earlier change's kind without moving the borrowed value.
    match &undo.change {
        UndoneChange::ProgramAllowed {
            path,
        } => {
            let file_name: String = program_file_name(path);
            let after: String =
                undo_after_sentence(ChangedThing::Program, undo.after, now_unix_seconds);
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
            let after: String =
                undo_after_sentence(ChangedThing::Program, undo.after, now_unix_seconds);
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
            let after: String =
                undo_after_sentence(ChangedThing::Folder, undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you allowed the folder {folder_text}. {after}"
            )));
        }
        UndoneChange::FolderBlocked {
            path,
        } => {
            let folder_text: String = sanitized_path(path);
            let after: String =
                undo_after_sentence(ChangedThing::Folder, undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you blocked the folder {folder_text}. {after}"
            )));
        }
        UndoneChange::PortOpened {
            port,
            restored_rule_name,
        } => {
            lines.push(indented_line(&format!(
                "{ago} you let in visitors on port {port}. They will be turned away again."
            )));
            // `Option<&String>` is either the rule name that returns or nothing.
            let restored: Option<&String> = restored_rule_name.as_ref();
            if let Some(rule_name) = restored {
                let safe_name: String = sanitize_external(rule_name);
                lines.push(indented_line(&format!(
                    "The rule \"{safe_name}\" comes back."
                )));
            }
        }
        UndoneChange::RuleDeleted {
            name,
            rule,
        } => {
            let subject: String = rule_undo_subject(rule, name.as_ref());
            let returned: String = rule_return_sentence(false, undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you deleted {subject}. {returned}"
            )));
        }
        UndoneChange::RuleChanged {
            name,
            rule,
        } => {
            let subject: String = rule_undo_subject(rule, name.as_ref());
            let returned: String = rule_return_sentence(true, undo.after, now_unix_seconds);
            lines.push(indented_line(&format!(
                "{ago} you changed {subject}. {returned}"
            )));
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}
