//! What:
//!     Builds what the service tells a command about its last undoable change.
//! Why:
//!     `wfwc undo` shows the one service record instead of keeping a second copy per person.

/// What:
///     `crate::data::{ UndoAction, UndoEarlier, UndoRecord, UNDO_WINDOW_SECONDS }` are the stored undo record and window.
/// Why:
///     The view is read from the same record undo applies and uses the one minute limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAction, UndoEarlier, UndoRecord, UNDO_WINDOW_SECONDS } from './data';
/// ```
use crate::data::{
    UNDO_WINDOW_SECONDS,
    UndoAction,
    UndoEarlier,
    UndoRecord,
};
/// What:
///     `wfwc_rule_core::screen::{ UndoAfter, UndoneChange }` are the screen descriptions of one undoable change and its outcome.
/// Why:
///     The command passes these values straight to the undo confirmation screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAfter, UndoneChange } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::screen::{
    UndoAfter,
    UndoneChange,
};
/// What:
///     `wfwc_rule_core::{ rule_choice_from_rule, Action, Expiry, Target }` describe stored answers for screens.
/// Why:
///     The view names a program,
///     folder or port answer with the same words the command shows,
///     and says how long a restored answer lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceFromRule, Action, Expiry, Target } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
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
///     `expiry_is_active` says whether a restored earlier decision still holds at the service clock.
/// Why:
///     An earlier answer whose end passed before undo is not what applies after undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expiryIsActive(expiry: Expiry, now: number, boot: number): boolean
/// ```
fn expiry_is_active(
    expiry: Expiry,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> bool {
    // `match` checks each stored end kind at the moment of the view.
    match expiry {
        Expiry::At {
            unix_seconds,
        } => return now_unix_seconds < unix_seconds,
        Expiry::UntilRestart {
            boot_id,
        } => return boot_id == current_boot_id,
        Expiry::Forever => return true,
    }
}

/// What:
///     `screen_after` turns the records outcome into what the undo screen may say.
/// Why:
///     An older record without the outcome says a sentence true in every case,
///     while a current record names the earlier decision or Windows' default on this PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function screenAfter(after: UndoEarlier, now: number, boot: number,
///   windowsLetsProgramsOut: boolean | undefined): UndoAfter
/// ```
fn screen_after(
    after: &UndoEarlier,
    now_unix_seconds: i64,
    current_boot_id: u32,
    windows_lets_programs_out: Option<bool>,
) -> UndoAfter {
    // `match` picks the recorded outcome for this answer edit.
    match after {
        UndoEarlier::EarlierDecision {
            action,
            expiry,
        } => {
            if expiry_is_active(*expiry, now_unix_seconds, current_boot_id) {
                return UndoAfter::EarlierDecision {
                    action: *action,
                    expiry: {
                        // `Some(...)` keeps the stored end so the screen can speak its length.
                        Some(*expiry)
                    },
                };
            }
            return match windows_lets_programs_out {
                Some(windows_allows) => UndoAfter::NobodyDecided {
                    windows_allows,
                },
                None => UndoAfter::NotRecorded,
            };
        }
        UndoEarlier::NobodyDecided => {
            return match windows_lets_programs_out {
                Some(windows_allows) => UndoAfter::NobodyDecided {
                    windows_allows,
                },
                None => UndoAfter::NotRecorded,
            };
        }
        UndoEarlier::NotRecorded => return UndoAfter::NotRecorded,
    }
}

/// What:
///     `rule_with_disk_case` returns a stored answer whose target path has the letter case Windows writes on disk.
/// Why:
///     Undo screens show a stored program or folder path the same way Windows writes it on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleWithDiskCase(rule: Rule): Rule
/// ```
fn rule_with_disk_case(rule: &wfwc_rule_core::Rule) -> wfwc_rule_core::Rule {
    let mut copy: wfwc_rule_core::Rule = rule.clone();
    crate::path_as_written_on_disk::write_target_as_on_disk(&mut copy.target);
    return copy;
}

/// What:
///     `other_rule_with_disk_case` returns another program's rule with its program path in disk case.
/// Why:
///     Undo screens show another rule's program path the way Windows writes it on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleWithDiskCase(rule: OtherRule): OtherRule
/// ```
fn other_rule_with_disk_case(
    rule: &wfwc_service_messages::OtherRule
) -> wfwc_service_messages::OtherRule {
    let mut copy: wfwc_service_messages::OtherRule = rule.clone();
    // `disk_case_path` spells the rule's program path as Windows writes it on disk.
    copy.application_name = wfwc_windows_access::disk_case_path(rule.application_name.as_str());
    return copy;
}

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
            let normalized_old: wfwc_rule_core::Rule = rule_with_disk_case(old_rule);
            return Some(UndoneChange::RuleChanged {
                name: None,
                rule: rule_choice_from_rule(&normalized_old),
            });
        }
        // `Rule` is the added answer with its target path spelled as Windows writes it on disk.
        let disk_added: wfwc_rule_core::Rule = rule_with_disk_case(added_rule);
        // `match` picks the answered target kind for the undo words.
        match &disk_added.target {
            Target::Program {
                path,
                ..
            } => {
                if disk_added.action == Action::Allow {
                    // `Some(...)` wraps the allowed-program description with no restored rule names.
                    return Some(UndoneChange::ProgramAllowed {
                        path: path.clone(),
                        restored_rule_names: Vec::new(),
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
                if disk_added.action == Action::Allow {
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
        let normalized_placed: wfwc_rule_core::Rule = rule_with_disk_case(&placed.rule);
        // `Some(...)` wraps the deleted-answer description from the first removed rule.
        return Some(UndoneChange::RuleDeleted {
            name: None,
            rule: rule_choice_from_rule(&normalized_placed),
        });
    }
    // `None` says this record has no description to show.
    return None;
}

/// What:
///     `change_description` turns one undo action into the words and outcome the undo screen shows.
/// Why:
///     Every stored answer and other-rule change has one screen description,
///     and an answer edit also carries what is true after undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeDescription(action: UndoAction, now: number, boot: number,
///   windowsLetsProgramsOut: boolean | undefined): [UndoneChange, UndoAfter] | undefined
/// ```
fn change_description(
    action: &UndoAction,
    now_unix_seconds: i64,
    current_boot_id: u32,
    windows_lets_programs_out: Option<bool>,
) -> Option<(UndoneChange, UndoAfter)> {
    // `match` picks the recorded action kind.
    match action {
        UndoAction::RulesEdit {
            added,
            removed,
            after,
        } => {
            let change: UndoneChange =
                answer_change_description(added.as_ref(), removed.as_slice())?;
            let outcome: UndoAfter = screen_after(
                after,
                now_unix_seconds,
                current_boot_id,
                windows_lets_programs_out,
            );
            return Some((change, outcome));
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
            return Some((
                UndoneChange::PortOpened {
                    port,
                    restored_rule_name,
                },
                UndoAfter::NotRecorded,
            ));
        }
        UndoAction::AnswerWithRestoredOtherRules {
            added,
            after,
            restored_other_rules,
            ..
        } => {
            let disk_added: wfwc_rule_core::Rule = rule_with_disk_case(added);
            let Target::Program {
                path,
                ..
            } = &disk_added.target
            else {
                return None;
            };
            let outcome: UndoAfter = screen_after(
                after,
                now_unix_seconds,
                current_boot_id,
                windows_lets_programs_out,
            );
            // What: `Vec::new()` starts the empty owned list of restored rule names.
            // Why: The undo screen names each rule that comes back with its properties.
            let mut restored_rule_names: Vec<String> = Vec::new();
            for other in restored_other_rules {
                restored_rule_names.push(other.name.clone());
            }
            return Some((
                UndoneChange::ProgramAllowed {
                    path: path.clone(),
                    restored_rule_names,
                },
                outcome,
            ));
        }
        UndoAction::RestoreOtherRule {
            rule,
        } => {
            let normalized: wfwc_service_messages::OtherRule = other_rule_with_disk_case(rule);
            // `Some(...)` wraps the deleted-other-rule description with its name.
            return Some((
                UndoneChange::RuleDeleted {
                    name: {
                        // `Some(...)` wraps a copied other-rule name.
                        Some(normalized.name.clone())
                    },
                    rule: rule_choice_from_other(&normalized),
                },
                UndoAfter::NotRecorded,
            ));
        }
        UndoAction::RevertOtherRule {
            before,
            ..
        } => {
            let normalized: wfwc_service_messages::OtherRule = other_rule_with_disk_case(before);
            // `Some(...)` wraps the changed-other-rule description with its earlier state.
            return Some((
                UndoneChange::RuleChanged {
                    name: {
                        // `Some(...)` wraps a copied other-rule name.
                        Some(normalized.name.clone())
                    },
                    rule: rule_choice_from_other(&normalized),
                },
                UndoAfter::NotRecorded,
            ));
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
///     its moment,
///     whether its minute has not passed,
///     and what undo truly brings back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastChangeView(record: UndoRecord, now: number, boot: number,
///   windowsLetsProgramsOut: boolean | undefined): LastChangeView | undefined
/// ```
pub fn last_change_view(
    record: &UndoRecord,
    now_unix_seconds: i64,
    current_boot_id: u32,
    windows_lets_programs_out: Option<bool>,
) -> Option<LastChangeView> {
    let (change, after): (UndoneChange, UndoAfter) = change_description(
        &record.action,
        now_unix_seconds,
        current_boot_id,
        windows_lets_programs_out,
    )?;
    let can_undo: bool = now_unix_seconds >= record.made_at_unix_seconds
        && now_unix_seconds.saturating_sub(record.made_at_unix_seconds) <= UNDO_WINDOW_SECONDS;
    // `Some(...)` wraps the one last-change view for the service state reply.
    return Some(LastChangeView {
        made_at_unix_seconds: record.made_at_unix_seconds,
        can_undo,
        change,
        after,
    });
}

/// What:
///     `mod after_tests` declares the sidecar controls for the outcome after undo.
/// Why:
///     The outcome mapping and old-record fallback are tested in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `undo_view_after_tests.rs` beside `undo_view.rs`.
/// ```
#[cfg(test)]
#[path = "undo_view_after_tests.rs"]
mod after_tests;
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
