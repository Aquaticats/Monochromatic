//! What:
//!     Builds what the service tells a command about its last undoable change.
//! Why:
//!     `wfwc undo` shows the one service record instead of keeping a second copy per person.

/// What:
///     `crate::data::{ UndoAction, UndoRecord, UNDO_WINDOW_SECONDS }` are the stored undo record and window.
/// Why:
///     The view is read from the same record undo applies and uses the one minute limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAction, UndoRecord, UNDO_WINDOW_SECONDS } from './data';
/// ```
use crate::data::{
    UNDO_WINDOW_SECONDS,
    UndoAction,
    UndoRecord,
};
/// What:
///     `wfwc_rule_core::screen::UndoneChange` is the screen description of one undoable change.
/// Why:
///     The command passes this value straight to the undo confirmation screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoneChange } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::screen::UndoneChange;
/// What:
///     `wfwc_rule_core::{ rule_choice_from_rule, Action, Target }` describe stored answers for screens.
/// Why:
///     The view names a program,
///     folder or port answer with the same words the command shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceFromRule, Action, Target } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Target,
    rule_choice_from_rule,
};
/// What:
///     `wfwc_service_messages::{ rule_choice_from_other, LastChangeView }` are the message values.
/// Why:
///     The command reads the view from the service state reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceFromOther, LastChangeView } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    LastChangeView,
    rule_choice_from_other,
};

/// What:
///     `answer_change_description` names one stored-answer edit as the screen words.
/// Why:
///     Put,
///     delete and change of own answers each look different on the undo screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerChangeDescription(added: Rule | null, removed: ReplacedRule[]): UndoneChange | undefined
/// ```
fn answer_change_description(
    added: Option<&wfwc_rule_core::Rule>,
    removed: &[wfwc_rule_core::ReplacedRule],
) -> Option<UndoneChange> {
    if let Some(added_rule) = added {
        let mut previous: Option<&wfwc_rule_core::Rule> = None;
        for placed in removed {
            if placed.rule.id == added_rule.id {
                // What: `Some(...)` borrows the rule this change replaced under the same id.
                // Why: A kept id marks a changed answer rather than a new one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // previous = placed.rule;
                // ```
                previous = Some(&placed.rule);
                break;
            }
        }
        if let Some(old_rule) = previous {
            // `Some(...)` wraps the changed-answer description for undo.
            return Some(UndoneChange::RuleChanged {
                name: None,
                rule: rule_choice_from_rule(old_rule),
            });
        }
        // `match` picks the answered target kind for the undo words.
        match &added_rule.target {
            Target::Program {
                path,
                ..
            } => {
                if added_rule.action == Action::Allow {
                    // `Some(...)` wraps the allowed-program description.
                    return Some(UndoneChange::ProgramAllowed {
                        path: path.clone(),
                    });
                }
                // `Some(...)` wraps the blocked-program description.
                return Some(UndoneChange::ProgramBlocked {
                    path: path.clone(),
                });
            }
            Target::Folder {
                path,
            } => {
                if added_rule.action == Action::Allow {
                    // `Some(...)` wraps the allowed-folder description.
                    return Some(UndoneChange::FolderAllowed {
                        path: path.clone(),
                    });
                }
                // `Some(...)` wraps the blocked-folder description.
                return Some(UndoneChange::FolderBlocked {
                    path: path.clone(),
                });
            }
            Target::Port {
                port,
                ..
            } => {
                // `Some(...)` wraps the opened-visitors description.
                return Some(UndoneChange::PortOpened {
                    port: *port,
                    restored_rule_name: None,
                });
            }
        }
    }
    if let Some(placed) = removed.first() {
        // `Some(...)` wraps the deleted-answer description from the first removed rule.
        return Some(UndoneChange::RuleDeleted {
            name: None,
            rule: rule_choice_from_rule(&placed.rule),
        });
    }
    // `None` says this record has no description to show.
    return None;
}

/// What:
///     `change_description` turns one undo action into the words the undo screen shows.
/// Why:
///     Every stored answer and other-rule change has one screen description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeDescription(action: UndoAction): UndoneChange | undefined
/// ```
fn change_description(action: &UndoAction) -> Option<UndoneChange> {
    // `match` picks the recorded action kind.
    match action {
        UndoAction::RulesEdit {
            added,
            removed,
        } => {
            return answer_change_description(added.as_ref(), removed.as_slice());
        }
        UndoAction::OpenPort {
            added,
            restored_other_rule,
            ..
        } => {
            let port: u16 = match &added.target {
                Target::Port {
                    port,
                    ..
                } => *port,
                _ => return None,
            };
            let restored_rule_name: Option<String> =
                restored_other_rule.as_deref().map(other_rule_name);
            // `Some(...)` wraps the opened-port description with any restored rule name.
            return Some(UndoneChange::PortOpened {
                port,
                restored_rule_name,
            });
        }
        UndoAction::RestoreOtherRule {
            rule,
        } => {
            // `Some(...)` wraps the deleted-other-rule description with its name.
            return Some(UndoneChange::RuleDeleted {
                name: {
                    // `Some(...)` wraps a copied other-rule name.
                    Some(rule.name.clone())
                },
                rule: rule_choice_from_other(rule),
            });
        }
        UndoAction::RevertOtherRule {
            before,
            ..
        } => {
            // `Some(...)` wraps the changed-other-rule description with its earlier state.
            return Some(UndoneChange::RuleChanged {
                name: {
                    // `Some(...)` wraps a copied other-rule name.
                    Some(before.name.clone())
                },
                rule: rule_choice_from_other(before),
            });
        }
    }
}

/// What:
///     `other_rule_name` borrows the name of one restored other rule as owned text.
/// Why:
///     The undo screen needs the restored rule's name after the borrow ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleName(rule: OtherRule): string { return rule.name; }
/// ```
fn other_rule_name(rule: &wfwc_service_messages::OtherRule) -> String {
    return rule.name.clone();
}

/// What:
///     `last_change_view` builds the last change reply value from one undo record and clock.
/// Why:
///     The command sees the last change,
///     its moment and whether its minute has not passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastChangeView(record: UndoRecord, now: number): LastChangeView | undefined
/// ```
pub fn last_change_view(
    record: &UndoRecord,
    now_unix_seconds: i64,
) -> Option<LastChangeView> {
    let change: UndoneChange = change_description(&record.action)?;
    let can_undo: bool = now_unix_seconds >= record.made_at_unix_seconds
        && now_unix_seconds.saturating_sub(record.made_at_unix_seconds) <= UNDO_WINDOW_SECONDS;
    // `Some(...)` wraps the one last-change view for the service state reply.
    return Some(LastChangeView {
        made_at_unix_seconds: record.made_at_unix_seconds,
        can_undo,
        change,
    });
}

/// What:
///     `mod tests` declares the sidecar controls for the last-change view.
/// Why:
///     Every undo description and the minute boundary are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `undo_view_tests.rs` beside `undo_view.rs`.
/// ```
#[cfg(test)]
#[path = "undo_view_tests.rs"]
mod tests;
