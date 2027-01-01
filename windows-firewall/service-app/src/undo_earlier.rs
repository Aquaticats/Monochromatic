//! What:
//!     Works out what a stored-answer edit brings back about its program,
//!     folder or port.
//! Why:
//!     The undo record must say whether an earlier decision returns,
//!     what it was and how long it lasts,
//!     or that nobody had decided before the change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function earlierDecision(rules: Rule[], target: Target, now: number, boot: number):
//!   UndoEarlier
//! ```

/// What:
///     `crate::data::UndoEarlier` is the recorded outcome stored with the answer edit.
/// Why:
///     This helper builds the same value the service record and undo view share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoEarlier } from './data';
/// ```
use crate::data::UndoEarlier;
/// What:
///     `wfwc_rule_core::{ Rule, Target, answers_for_file }` find the earlier active answers for one target.
/// Why:
///     The earlier decision is read from the rules before the edit with the rule core's own precedence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target, answersForFile } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Rule,
    Target,
    answers_for_file,
};

/// What:
///     `decision_of` wraps one active earlier rule as the undo outcome.
/// Why:
///     Every selected rule tells the undo screen its action and how long it lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decisionOf(rule: Rule): UndoEarlier
/// ```
fn decision_of(rule: &Rule) -> UndoEarlier {
    return UndoEarlier::EarlierDecision {
        action: rule.action,
        expiry: rule.expiry,
    };
}

/// What:
///     `earlier_program_decision` picks the earlier decision that applies to one program target.
/// Why:
///     A program's own rule comes before its folder's rule,
///     and a missing answer means nobody decided about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function earlierProgramDecision(
///   rules: Rule[], path: WindowsPath, signer: string | undefined,
///   limit: Limit | undefined, now: number, boot: number,
/// ): UndoEarlier
/// ```
fn earlier_program_decision(
    rules: &[Rule],
    path: &wfwc_rule_core::WindowsPath,
    signer: Option<&str>,
    limit: Option<&wfwc_rule_core::Limit>,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> UndoEarlier {
    let answers: Vec<&Rule> =
        answers_for_file(rules, path, signer, now_unix_seconds, current_boot_id);
    let mut same_target: Option<&Rule> = None;
    let mut unlimited_program: Option<&Rule> = None;
    let mut any_program: Option<&Rule> = None;
    let mut folder: Option<&Rule> = None;
    for rule in answers {
        // `match` separates program answers from the folder answer without moving a rule.
        match &rule.target {
            Target::Program {
                path: stored_path,
                limit: stored_limit,
                ..
            } => {
                if stored_path == path && stored_limit.as_ref() == limit {
                    same_target = Some(rule);
                }
                if stored_limit.is_none() {
                    unlimited_program = Some(rule);
                }
                any_program = Some(rule);
            }
            Target::Folder {
                ..
            } => {
                folder = Some(rule);
            }
            Target::Port {
                ..
            } => {}
        }
    }
    let chosen: Option<&Rule> = same_target.or(unlimited_program).or(any_program).or(folder);
    match chosen {
        Some(rule) => return decision_of(rule),
        None => return UndoEarlier::NobodyDecided,
    }
}

/// What:
///     `earlier_folder_decision` picks the earlier active folder answer that covers one folder.
/// Why:
///     Undo of a folder edit brings back the folder decision itself or its widest containing folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function earlierFolderDecision(rules: Rule[], path: WindowsPath, now: number, boot: number): UndoEarlier
/// ```
fn earlier_folder_decision(
    rules: &[Rule],
    path: &wfwc_rule_core::WindowsPath,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> UndoEarlier {
    let mut chosen: Option<&Rule> = None;
    for rule in rules {
        if !rule.is_active(now_unix_seconds, current_boot_id) {
            continue;
        }
        let Target::Folder {
            path: folder_path,
        } = &rule.target
        else {
            continue;
        };
        let covers: bool = folder_path == path || path.is_in_folder(folder_path);
        if !covers {
            continue;
        }
        let deeper_or_same: bool = match chosen {
            None => true,
            Some(previous) => {
                let Target::Folder {
                    path: previous_path,
                } = &previous.target
                else {
                    continue;
                };
                folder_path == previous_path || folder_path.is_in_folder(previous_path)
            }
        };
        if deeper_or_same {
            chosen = Some(rule);
        }
    }
    match chosen {
        Some(rule) => return decision_of(rule),
        None => return UndoEarlier::NobodyDecided,
    }
}

/// What:
///     `earlier_port_decision` picks the earlier active visitors answer for one port.
/// Why:
///     Opening a port or editing its answer records whether a visitors decision was already there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function earlierPortDecision(rules: Rule[], port: number, protocol: PortProtocol,
///   now: number, boot: number): UndoEarlier
/// ```
fn earlier_port_decision(
    rules: &[Rule],
    port: u16,
    protocol: wfwc_rule_core::PortProtocol,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> UndoEarlier {
    let mut chosen: Option<&Rule> = None;
    for rule in rules {
        if !rule.is_active(now_unix_seconds, current_boot_id) {
            continue;
        }
        let Target::Port {
            port: stored_port,
            protocol: stored_protocol,
        } = &rule.target
        else {
            continue;
        };
        if *stored_port == port && *stored_protocol == protocol {
            chosen = Some(rule);
        }
    }
    match chosen {
        Some(rule) => return decision_of(rule),
        None => return UndoEarlier::NobodyDecided,
    }
}

/// What:
///     `earlier_decision` reports what applied to one changed target before its edit.
/// Why:
///     Every answer change stores this outcome beside the rules undo puts back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function earlierDecision(rules: Rule[], target: Target, now: number, boot: number):
///   UndoEarlier
/// ```
pub(crate) fn earlier_decision(
    rules: &[Rule],
    target: &Target,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> UndoEarlier {
    // `match` picks the target kind the changed answer covered.
    match target {
        Target::Program {
            path,
            signer,
            limit,
        } => {
            return earlier_program_decision(
                rules,
                path,
                signer.as_deref(),
                limit.as_ref(),
                now_unix_seconds,
                current_boot_id,
            );
        }
        Target::Folder {
            path,
        } => {
            return earlier_folder_decision(rules, path, now_unix_seconds, current_boot_id);
        }
        Target::Port {
            port,
            protocol,
        } => {
            return earlier_port_decision(
                rules,
                *port,
                *protocol,
                now_unix_seconds,
                current_boot_id,
            );
        }
    }
}

/// What:
///     `mod tests` declares the sidecar controls for the earlier-decision helper.
/// Why:
///     Each target kind and the old-record case are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `undo_earlier_tests.rs` beside `undo_earlier.rs`.
/// ```
#[cfg(test)]
#[path = "undo_earlier_tests.rs"]
mod tests;
