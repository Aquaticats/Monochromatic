//! What:
//!     Every changing request:
//!     putting,
//!     deleting and changing stored answers,
//!     opening a port,
//!     changing or deleting another program's rule,
//!     undo,
//!     and checking what the person saw before changing anything.
//! Why:
//!     The service alone changes anything and every change requires the seen fact to still hold.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ObservedTarget = ...;
//! export function applyChange(core: ServiceCore, request: Request, observed: ObservedTarget,
//!   folderScan: PresentFile[] | null, existing: FirewallRule[], now: number, boot: number): ChangeOutcome
//! ```

/// What:
///     `changed_reply` lives in the sibling file to keep this module within the line limit.
/// Why:
///     The changed reply and its conflicts are one cohesive builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changedReply } from './change_reply';
/// ```
use crate::change_reply::changed_reply;
/// What:
///     `crate::changes_types::{ ChangeOutcome, ObservedTarget, normalize_put_answer, refused }`
///     are the shared observation,
///     outcome and answer-normalizing values.
/// Why:
///     The answer changes call the same outcome builders and seen checks as other changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome, ObservedTarget, normalizePutAnswer, refused } from './changes_types';
/// ```
use crate::changes_types::{
    ChangeOutcome,
    ObservedTarget,
    normalize_put_answer,
    not_as_seen,
    refused,
    seen_matches,
    target_matches_seen,
};
/// What:
///     `crate::core::ServiceCore` is the decision state a change updates and plans against.
/// Why:
///     A change mutates stored answers and asks for one reconcile plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::{ UNDO_WINDOW_SECONDS, UndoAction, UndoRecord }` hold the last change's undo.
/// Why:
///     Every successful person change replaces the undo record with its reverse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNDO_WINDOW_SECONDS, UndoAction, UndoRecord } from './data.ts';
/// ```
use crate::data::{
    UndoAction,
    UndoRecord,
};
/// What:
///     `crate::reconcile::FirewallPlan` is the exact Windows rule change plan returned to the driver.
/// Why:
///     Every answer change returns the additions and removals the driver applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan } from './reconcile.ts';
/// ```
use crate::reconcile::FirewallPlan;
/// What:
///     `wfwc_rule_core::{ Action, PresentFile, Rule, Target, put_answer }`
///     are the stored answer pieces and replacement operation.
/// Why:
///     Changing answers validates targets and uses the rule core's replacement semantics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, PresentFile, Rule, Target, putAnswer } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    PresentFile,
    Rule,
    Signature,
    Target,
    put_answer,
};
/// What:
///     `wfwc_service_messages::{ Reply, Request, SeenTarget }` are the change requests and reply values.
/// Why:
///     One entry point handles every changing request and returns one reply value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request, SeenTarget } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    Reply,
    Request,
    SeenTarget,
};
/// What:
///     `wfwc_windows_access::FirewallRule` is the plain Windows rule the existing-rule arguments hold.
/// Why:
///     The answer changes compare and plan against Windows' current plain rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `rule_position` returns the index of the stored answer equal to `seen`,
///     or `None`.
/// Why:
///     Delete and change act only on the exact answer the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulePosition(rules: Rule[], seen: Rule): number | undefined
/// ```
fn rule_position(
    rules: &[Rule],
    seen: &Rule,
) -> Option<usize> {
    for (index, rule) in rules.iter().enumerate() {
        if rule == seen {
            return Some(index);
        }
    }
    return None;
}

/// The change-request operations of the core.
impl ServiceCore {
    /// What:
    ///     `apply_change` validates one changing request,
    ///     updates stored answers and undo on success,
    ///     and returns the reply and the Windows plan.
    /// Why:
    ///     One pure entry point covers every changing request and its branch tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyChange(request: Request, observed: ObservedTarget, folderScan: PresentFile[] | null,
    ///   existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    pub fn apply_change(
        &mut self,
        request: &Request,
        observed: &ObservedTarget,
        folder_scan: Option<Vec<PresentFile>>,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        match request {
            Request::PutAnswer {
                seen,
                answer,
            } => {
                return self.change_put_answer(
                    seen,
                    answer,
                    observed,
                    folder_scan,
                    existing,
                    now_unix_seconds,
                    current_boot_id,
                );
            }
            Request::OpenPort {
                seen,
                answer,
            } => {
                if answer.action != Action::Allow {
                    return refused("opening a port needs an allow answer");
                }
                if !matches!(answer.target, Target::Port { .. }) {
                    return refused("opening a port needs a port answer");
                }
                return self.change_put_answer(
                    seen,
                    answer,
                    observed,
                    folder_scan,
                    existing,
                    now_unix_seconds,
                    current_boot_id,
                );
            }
            Request::DeleteAnswer {
                seen,
            } => {
                return self.change_delete_answer(
                    seen,
                    existing,
                    now_unix_seconds,
                    current_boot_id,
                );
            }
            Request::ChangeAnswer {
                seen,
                replacement,
            } => {
                return self.change_change_answer(
                    seen,
                    replacement,
                    existing,
                    now_unix_seconds,
                    current_boot_id,
                );
            }
            Request::DeleteOtherRule {
                seen,
            } => {
                return self.change_delete_other(seen, existing, now_unix_seconds);
            }
            Request::ChangeOtherRule {
                seen,
                replacement,
            } => {
                return self.change_change_other(seen, replacement, existing, now_unix_seconds);
            }
            Request::Undo => {
                return self.change_undo(existing, now_unix_seconds, current_boot_id);
            }
            _ => return refused("this request is not a changing request"),
        }
    }

    /// What:
    ///     `change_put_answer` checks the seen fact,
    ///     stores one answer and plans the rule change.
    /// Why:
    ///     Putting an answer searches a folder once and records the undo of the earlier answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changePutAnswer(...): ChangeOutcome
    /// ```
    #[allow(clippy::too_many_arguments)]
    fn change_put_answer(
        &mut self,
        seen: &SeenTarget,
        answer: &Rule,
        observed: &ObservedTarget,
        folder_scan: Option<Vec<PresentFile>>,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        if answer.id.trim().is_empty() {
            return refused("an answer needs an id");
        }
        if !target_matches_seen(&answer.target, seen) {
            return refused("the answer does not name the same thing the person saw");
        }
        if let Err(detail) = seen_matches(seen, observed) {
            return not_as_seen(detail.as_str());
        }
        let adjusted: Rule = normalize_put_answer(answer, seen);
        match (&adjusted.target, observed) {
            (
                Target::Program {
                    path,
                    ..
                },
                ObservedTarget::File {
                    real_path,
                    signer,
                    size,
                    modified_seconds,
                },
            ) => {
                let signature: Signature = match signer {
                    Some(company) => Signature::Signed {
                        company: company.clone(),
                    },
                    None => Signature::Unsigned,
                };
                self.update_present_file(PresentFile {
                    path: path.clone(),
                    real_path: real_path.clone(),
                    signer: signature.clone(),
                });
                self.store_signature(path, *size, *modified_seconds, signature);
            }
            (
                Target::Folder {
                    path,
                },
                ObservedTarget::Folder {
                    unreadable,
                },
            ) => {
                let Some(files) = folder_scan else {
                    return refused("the folder could not be searched");
                };
                self.apply_folder_scan_parts(
                    path,
                    files.as_slice(),
                    unreadable.as_slice(),
                    now_unix_seconds,
                );
            }
            _ => {}
        }
        let port_conflicts: Vec<wfwc_rule_core::RuleConflict> = match (&adjusted.target, observed) {
            (
                Target::Port {
                    ..
                },
                ObservedTarget::Port {
                    listeners,
                },
            ) => crate::port_conflicts::listener_conflicts(
                self,
                listeners.as_slice(),
                &adjusted,
                now_unix_seconds,
                current_boot_id,
            ),
            _ => Vec::new(),
        };
        let before: Vec<Rule> = self.data.rules.clone();
        put_answer(&mut self.data.rules, adjusted);
        self.set_undo_rules(before, now_unix_seconds);
        let mut outcome: ChangeOutcome =
            self.plan_answer_change(existing, now_unix_seconds, current_boot_id);
        if let Some(plan) = outcome.plan.as_mut() {
            for conflict in port_conflicts {
                if !plan.conflicts.contains(&conflict) {
                    plan.conflicts.push(conflict);
                }
            }
            outcome.reply = changed_reply(plan);
        }
        return outcome;
    }

    /// What:
    ///     `change_delete_answer` removes one stored answer that still equals what the person saw.
    /// Why:
    ///     A changed answer is not deleted silently,
    ///     and undo restores the earlier list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeDeleteAnswer(seen: Rule, existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    fn change_delete_answer(
        &mut self,
        seen: &Rule,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        let position: Option<usize> = rule_position(self.data.rules.as_slice(), seen);
        let Some(index) = position else {
            return not_as_seen("the stored answer is no longer as the person saw");
        };
        let before: Vec<Rule> = self.data.rules.clone();
        self.data.rules.remove(index);
        self.set_undo_rules(before, now_unix_seconds);
        return self.plan_answer_change(existing, now_unix_seconds, current_boot_id);
    }

    /// What:
    ///     `change_change_answer` replaces one stored answer that still equals what the person saw,
    ///     keeping its id.
    /// Why:
    ///     Changing a rule keeps its identity and undo restores the earlier list exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeChangeAnswer(seen: Rule, replacement: Rule, existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    fn change_change_answer(
        &mut self,
        seen: &Rule,
        replacement: &Rule,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        let position: Option<usize> = rule_position(self.data.rules.as_slice(), seen);
        let Some(index) = position else {
            return not_as_seen("the stored answer is no longer as the person saw");
        };
        let mut adjusted: Rule = replacement.clone();
        adjusted.id = seen.id.clone();
        let before: Vec<Rule> = self.data.rules.clone();
        self.data.rules.remove(index);
        put_answer(&mut self.data.rules, adjusted);
        self.set_undo_rules(before, now_unix_seconds);
        return self.plan_answer_change(existing, now_unix_seconds, current_boot_id);
    }

    /// What:
    ///     `set_undo_rules` stores the earlier answer list as the one undoable change.
    /// Why:
    ///     Only a person's answer change writes this,
    ///     so the service's own work never replaces undo.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setUndoRules(rules: Rule[], now: number): void
    /// ```
    fn set_undo_rules(
        &mut self,
        rules: Vec<Rule>,
        now_unix_seconds: i64,
    ) {
        self.data.undo = Some(UndoRecord {
            made_at_unix_seconds: now_unix_seconds,
            action: UndoAction::RestoreRules {
                rules,
            },
        });
    }

    /// What:
    ///     `plan_answer_change` prunes explained refusals and computes the reconcile plan for changed answers.
    /// Why:
    ///     After any answer change the Windows rules are compared again with what must exist.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// planAnswerChange(existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    fn plan_answer_change(
        &mut self,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        self.prune_explained(now_unix_seconds, current_boot_id);
        let plan: FirewallPlan = self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
        let reply: Reply = changed_reply(&plan);
        return ChangeOutcome {
            reply,
            plan: Some(plan),
        };
    }
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the changing controls in a separate file.
///
/// In TS you’d write (pseudocode):
/// ```ts
/// // `changes_tests.rs` beside `changes.rs`.
/// ```
#[cfg(test)]
#[path = "changes_tests.rs"]
mod tests;
