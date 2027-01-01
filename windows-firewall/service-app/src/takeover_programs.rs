//! What:
//!     Turning the older single-program rules into one new program answer per program.
//! Why:
//!     The older version made a separate incoming and outgoing Windows rule for one program decision,
//!     while the new version stores one program answer with its signer looked up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function addProgramAnswers(...): Record<string, ProgramDecision>
//! ```

/// What:
///     `std::collections::BTreeMap` groups outgoing candidates by program path in stable order.
/// Why:
///     Each program path becomes one answer and test order does not vary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`.
/// ```
use std::collections::BTreeMap;

/// What:
///     `crate::takeover_origin::RuleOrigin` separates manual rules from watch and foreign rules.
/// Why:
///     Only manual rules can become single-program answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleOrigin } from './takeover_origin';
/// ```
use crate::takeover_origin::RuleOrigin;
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Limit, PortLimit, PortProtocol, PresentFile, Protocol, Rule, Signature, Target, WindowsPath, WindowsRule }`
///     are the stored answer,
///     present-file and exact-rule values built here.
/// Why:
///     The new program answer and its present row use the same shapes the service stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, PortLimit, PortProtocol, PresentFile, Protocol, Rule, Signature, Target, WindowsPath, WindowsRule } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Limit,
    PortLimit,
    PortProtocol,
    PresentFile,
    Protocol,
    Rule,
    Signature,
    Target,
    WindowsPath,
    WindowsRule,
};
/// What:
///     `wfwc_windows_access::{ FirewallRule, windows_rule_from_firewall_rule }` read one older rule's exact fields.
/// Why:
///     Only a rule whose fields the new version can express may become a program answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, windowsRuleFromFirewallRule } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    windows_rule_from_firewall_rule,
};

/// What:
///     `PROGRAM_MULTIPLE_REASON` explains why two differing older decisions for one program stay unchanged.
/// Why:
///     The new version stores one answer per program and must not guess which action was meant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_MULTIPLE_REASON = "more than one older decision exists for this program";
/// ```
pub const PROGRAM_MULTIPLE_REASON: &str = "more than one older decision exists for this program";

/// What:
///     `ProgramObservation` is what the Windows side read about one older single program file.
/// Why:
///     The new program answer needs the valid signer and the real path the file resolves to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramObservation = { signer: Signature; real_path?: WindowsPath };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgramObservation {
    /// The valid signer,
    /// unsigned state or unchecked state read from the file.
    pub signer: Signature,
    /// The real path links resolve to,
    /// when the file exists now.
    pub real_path: Option<WindowsPath>,
}

/// What:
///     `ProgramDecision` says whether one program path became an answer or stayed unchanged.
/// Why:
///     Coverage uses this to decide which older manual rules the new answers cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramDecision = { kind: 'answer'; id: string } | { kind: 'kept'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProgramDecision {
    /// The path became one new program answer with this id.
    Answer {
        /// The answer id stored in the new service state.
        id: String,
    },
    /// The path could not become one answer and keeps its older rules.
    Kept {
        /// Why no single answer could be made.
        reason: String,
    },
}

/// What:
///     `outgoing_candidate` builds one candidate answer from an older outgoing manual rule.
/// Why:
///     Only outgoing rules with fields the new program answer can express can become answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outgoingCandidate(rule: FirewallRule): { action: Action; path: WindowsPath; limit?: Limit } | null
/// ```
fn outgoing_candidate(rule: &FirewallRule) -> Option<(Action, WindowsPath, Option<Limit>)> {
    if march_is_not_outgoing(rule) {
        return None;
    }
    // `windows_rule_from_firewall_rule` refuses disabled, service-scoped and detailed rules.
    let exact: WindowsRule = windows_rule_from_firewall_rule(rule).ok()?;
    let program: WindowsPath = exact.program?;
    if exact.local_port.is_some() {
        return None;
    }
    // `match` maps the exact protocol, remote port and address to a new program limit or no limit.
    let limit: Option<Limit> = match (exact.protocol, exact.remote_port, exact.address) {
        (Protocol::Any, None, None) => None,
        (Protocol::Any, None, Some(address)) => Some(Limit::Address {
            address,
        }),
        (Protocol::Tcp, Some(port), None) => Some(Limit::Port {
            port: PortLimit {
                port,
                protocol: PortProtocol::Tcp,
            },
        }),
        (Protocol::Udp, Some(port), None) => Some(Limit::Port {
            port: PortLimit {
                port,
                protocol: PortProtocol::Udp,
            },
        }),
        _ => return None,
    };
    return Some((exact.action, program, limit));
}

/// What:
///     `march_is_not_outgoing` says whether an older rule cannot seed a program answer before detail checks.
/// Why:
///     Incoming,
///     disabled,
///     service-scoped,
///     non-program and partial-network rules stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notOutgoing(rule: FirewallRule): boolean
/// ```
fn march_is_not_outgoing(rule: &FirewallRule) -> bool {
    let all_networks: bool = rule.networks.domain && rule.networks.private && rule.networks.public;
    return !rule.enabled
        || !rule.service_name.trim().is_empty()
        || rule.application_name.trim().is_empty()
        || rule.direction != wfwc_rule_core::Direction::Outgoing
        || !all_networks;
}

/// What:
///     `add_program_answers` builds one new program answer for each program the older version decided once.
/// Why:
///     Each program's outgoing rule becomes an answer with its signer looked up,
///     and conflicting or missing decisions keep their older rules unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addProgramAnswers(oldRules, origins, observations, answers, present): Map<string, ProgramDecision>
/// ```
pub fn add_program_answers(
    old_rules: &[FirewallRule],
    origins: &[RuleOrigin],
    observations: &BTreeMap<WindowsPath, ProgramObservation>,
    answers: &mut Vec<Rule>,
    present: &mut Vec<PresentFile>,
) -> BTreeMap<WindowsPath, ProgramDecision> {
    // Each candidate stores the old rule id, its action and limit, and its program path.
    let mut grouped: BTreeMap<WindowsPath, Vec<(String, Action, Option<Limit>)>> = BTreeMap::new();
    for (index, rule) in old_rules.iter().enumerate() {
        let Some(RuleOrigin::Manual {
            id,
        }) = origins.get(index)
        else {
            continue;
        };
        let Some((action, path, limit)) = outgoing_candidate(rule) else {
            continue;
        };
        grouped
            .entry(path)
            .or_default()
            .push((id.clone(), action, limit));
    }
    // `BTreeMap::new()` starts the decision map coverage reads.
    let mut decisions: BTreeMap<WindowsPath, ProgramDecision> = BTreeMap::new();
    for (path, candidates) in grouped {
        let mut distinct: Vec<(Action, Option<Limit>)> = Vec::new();
        for (_, action, limit) in &candidates {
            let decision: (Action, Option<Limit>) = (*action, limit.clone());
            if !distinct.contains(&decision) {
                distinct.push(decision);
            }
        }
        if distinct.len() != 1 {
            decisions.insert(
                path,
                ProgramDecision::Kept {
                    reason: PROGRAM_MULTIPLE_REASON.to_string(),
                },
            );
            continue;
        }
        let (selected_action, selected_limit): (Action, Option<Limit>) =
            distinct.first().cloned().unwrap_or((Action::Allow, None));
        let mut chosen_id: Option<String> = None;
        for (id, _, _) in &candidates {
            let better: bool = match chosen_id.as_deref() {
                None => true,
                Some(known) => id.as_str() < known,
            };
            if better {
                chosen_id = Some(id.clone());
            }
        }
        let id: String = chosen_id.unwrap_or_default();
        let observation: Option<&ProgramObservation> = observations.get(&path);
        let signer: Option<String> = match observation {
            Some(seen) => seen.signer.company().map(str::to_string),
            None => None,
        };
        answers.push(Rule::new(
            id.as_str(),
            selected_action,
            Target::Program {
                path: path.clone(),
                signer,
                limit: selected_limit,
            },
            Expiry::Forever,
        ));
        let (signer_state, real_path): (Signature, WindowsPath) = match observation {
            Some(seen) => {
                let real: WindowsPath = match &seen.real_path {
                    Some(real) => real.clone(),
                    None => path.clone(),
                };
                (seen.signer.clone(), real)
            }
            None => (Signature::Unchecked, path.clone()),
        };
        update_program_present(present, &path, &real_path, signer_state);
        decisions.insert(
            path,
            ProgramDecision::Answer {
                id,
            },
        );
    }
    return decisions;
}

/// What:
///     `update_program_present` keeps one present row for a program answer and its looked-up signer.
/// Why:
///     A folder scan row for the same path may not have read a signature yet,
///     and the program answer needs the signer for later updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function updateProgramPresent(present: PresentFile[], path: WindowsPath, realPath: WindowsPath, signer: Signature): void
/// ```
fn update_program_present(
    present: &mut Vec<PresentFile>,
    path: &WindowsPath,
    real_path: &WindowsPath,
    signer: Signature,
) {
    for existing in present.iter_mut() {
        if existing.path == *path {
            existing.real_path = real_path.clone();
            existing.signer = signer;
            return;
        }
    }
    present.push(PresentFile {
        path: path.clone(),
        real_path: real_path.clone(),
        signer,
    });
}
