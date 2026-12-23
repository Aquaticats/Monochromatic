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
///     `changed_reply` builds the Changed reply after port conflicts are added to the plan.
/// Why:
///     Opening a port adds listener conflicts to the plan before replying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changedReply } from './change_reply';
/// ```
use crate::change_reply::changed_reply;
/// What:
///     `ChangeOutcome` is a change's reply,
///     plan and undo record;
///     `ObservedTarget` is the state
///     the person saw;
///     `normalize_put_answer` normalizes a put answer;
///     `refused` and `not_as_seen`
///     build refused and stale-precondition outcomes;
///     `seen_matches` and `target_matches_seen`
///     compare the current target with what the person saw;
///     and `seen_matches` also compares
///     the seen rule.
/// Why:
///     Every answer change in this module checks the seen target with these helpers
///     and returns `ChangeOutcome` values built by `refused` or `not_as_seen`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome, ObservedTarget, normalizePutAnswer, notAsSeen, refused, seenMatches,
///   targetMatchesSeen } from './changes_types.ts';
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
///     `crate::undo_earlier::earlier_decision` reads what applied before an answer edit.
/// Why:
///     The undo record stores the earlier decision or that nobody had decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { earlierDecision } from './undo_earlier';
/// ```
use crate::undo_earlier::earlier_decision;
/// What:
///     `Action` is allow or block,
///     `PresentFile` one known program file,
///     `Rule` one stored answer,
///     `Signature` a signer state (signed,
///     unsigned or unchecked),
///     `Target` what an answer covers,
///     and `put_answer` replaces or adds one answer in a rule list.
/// Why:
///     The answer changes build `Rule` values at their `Target`,
///     compare the file's `Signature`
///     with the person's seen signer,
///     and store answers through `put_answer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, PresentFile, Rule, Signature, Target, putAnswer } from 'wfwc_rule_core';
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
///     `wfwc_service_messages::{ Request, SeenTarget }` are the change requests and seen values.
/// Why:
///     One entry point handles every changing request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request, SeenTarget } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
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
            Request::PutAnswerOverRules {
                seen,
                answer,
                blocking_rules,
            } => {
                return self.change_put_answer_over_rules(
                    seen,
                    answer,
                    blocking_rules.as_slice(),
                    observed,
                    folder_scan,
                    existing,
                    now_unix_seconds,
                    current_boot_id,
                );
            }
            Request::OpenPortOverRule {
                seen,
                answer,
                blocking_rule,
            } => {
                return self.change_open_port_over_rule(
                    seen,
                    answer,
                    blocking_rule,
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
            Request::Undo {
                asked_at_unix_seconds,
                seen_made_at_unix_seconds,
            } => {
                return self.change_undo(
                    existing,
                    now_unix_seconds,
                    current_boot_id,
                    *asked_at_unix_seconds,
                    *seen_made_at_unix_seconds,
                );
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
    pub(crate) fn change_put_answer(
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
                Target::Program {
                    path,
                    ..
                },
                ObservedTarget::WindowsItself,
            ) => {
                // Windows itself has no file to read, so its present row names System twice and carries no signer.
                self.update_present_file(PresentFile {
                    path: path.clone(),
                    real_path: path.clone(),
                    signer: Signature::Unsigned,
                });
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
        let added: Rule = adjusted.clone();
        let rules_before: Vec<Rule> = self.data.rules.clone();
        let earlier: crate::data::UndoEarlier = earlier_decision(
            rules_before.as_slice(),
            &adjusted.target,
            now_unix_seconds,
            current_boot_id,
        );
        let replacement: wfwc_rule_core::AnswerReplacement =
            put_answer(&mut self.data.rules, adjusted);
        self.set_undo_rules(
            Some(added.clone()),
            replacement.replaced.clone(),
            earlier,
            now_unix_seconds,
        );
        let mut outcome: ChangeOutcome =
            self.plan_answer_change(Some(&added), existing, now_unix_seconds, current_boot_id);
        if let Some(plan) = outcome.plan.as_mut() {
            for conflict in port_conflicts {
                if !plan.conflicts.contains(&conflict) {
                    plan.conflicts.push(conflict);
                }
            }
            outcome.reply = changed_reply(plan, now_unix_seconds);
        }
        return outcome;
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
