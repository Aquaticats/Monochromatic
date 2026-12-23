//! What:
//!     The exact Windows Firewall rules a set of stored rules requires,
//!     the conflicts Windows cannot express,
//!     and the smallest list of additions and removals against the rules that exist.
//! Why:
//!     Windows Firewall names one exact program file per rule,
//!     needs direction and protocol and network profiles on every rule,
//!     and lets a block beat an allow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function computeWindowsRules(stored: Rule[], present: PresentFile[],
//!   now: number, currentBootId: number): DesiredRules
//! export function planChanges(desired: WindowsRule[], existing: WindowsRule[]): RuleChanges
//! export function reconcile(stored: Rule[], present: PresentFile[], existing: WindowsRule[],
//!   now: number, currentBootId: number): RuleChanges
//! ```

/// What:
///     `crate::answer_name::windows_rule_name` builds the safe name every Windows rule for one answer carries.
/// Why:
///     The name is part of each exact Windows rule and identifies which stored answer owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsRuleName } from './answer_name.ts';
/// ```
use crate::answer_name::windows_rule_name;
/// What:
///     `crate::answer_replacement::is_hidden_by_ending` says whether an active answer with an end
///     hides a lasting answer for the same thing.
/// Why:
///     An active port answer with an end must hide the lasting port answer,
///     so Windows gets one rule and no conflict between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isHiddenByEnding } from './answer_replacement.ts';
/// ```
use crate::answer_replacement::is_hidden_by_ending;
/// What:
///     `crate::precedence::answers_for_file` returns every stored rule that applies to one file.
/// Why:
///     Every answer that applies has to count,
///     not only one winner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersForFile } from './precedence.ts';
/// ```
use crate::precedence::answers_for_file;
/// What:
///     `crate::rule::{ ... }` are the stored answer values used by the desired rules.
/// Why:
///     Compute and reconcile match stored rules against present files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Limit, Networks, PortProtocol, Protocol, Rule, Target } from './rule';
/// ```
use crate::rule::{
    Action,
    Direction,
    Limit,
    Networks,
    PortProtocol,
    Protocol,
    Rule,
    Target,
};
/// What:
///     `crate::rule::{ Action, Direction, Limit, Networks, PortProtocol, Protocol, Rule, Target }`
///     are the stored rule pieces and the Windows-level values they become.
/// Why:
///     The desired Windows rules carry the winning rule's action,
///     direction,
///     protocol and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Limit, Networks, PortProtocol, Protocol, Rule, Target } from './rule.ts';
/// ```
/// What:
///     `crate::signature::Signature` is the three-case signature state used by present files.
/// Why:
///     Present files distinguish unchecked,
///     unsigned and signed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Signature } from './signature';
/// ```
pub use crate::signature::Signature;
/// What:
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     A Windows rule names an exact program file as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn a value into stored data
///     and build it back from stored data.
/// Why:
///     Present files,
///     Windows rules and conflicts are carried between pieces that exchange JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `std::collections::BTreeMap` is an ordered map from a key to a value.
///     Its sibling `HashMap` has no order,
///     which would make output order vary between runs.
/// Why:
///     Counts of desired and existing rules must be matched and reported in one stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()` keeps insertion order.
/// ```
use std::collections::BTreeMap;

/// What:
///     `HOME_REMOTE_ADDRESS` is Windows' name for the local subnet.
///     `&'static str` is text built into the program,
///     where `String` would allocate a copy on every read.
/// Why:
///     Opening a port lets visitors in from the home network,
///     which Windows restricts to this address beside the private profile.
const HOME_REMOTE_ADDRESS: &str = "LocalSubnet";

/// What:
///     `PresentFile` is one file found on the PC,
///     its path as found,
///     its real path and its signer.
/// Why:
///     Folder rules judge the path as found,
///     Windows Firewall needs the real path links resolve to,
///     and update-following notes need the valid signer beside the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PresentFile = { path: WindowsPath; realPath: WindowsPath; signer?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PresentFile {
    /// Where the file was found,
    /// used to judge folder rules.
    pub path: WindowsPath,
    /// The real path links resolve to,
    /// used in the Windows rule.
    pub real_path: WindowsPath,
    /// What is known about the file's signature.
    pub signer: Signature,
}

/// What:
///     `WindowsRule` is one exact rule Windows Firewall can hold.
///     Its sibling is `Rule`,
///     which may cover a folder;
///     Windows needs one file per rule,
///     a direction,
///     a protocol and the network profiles.
/// Why:
///     Comparing what must exist with what exists needs the Windows-level fields only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowsRule = {
///   direction: Direction;
///   program?: WindowsPath;
///   action: Action;
///   protocol: Protocol;
///   local_port?: number;
///   remote_port?: number;
///   address?: string;
///   networks: Networks;
/// };
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct WindowsRule {
    /// The Windows Firewall display name every rule for one stored answer carries;
    /// it is part of comparing what exists with what must exist.
    pub name: String,
    /// Whether traffic leaves this PC or arrives at it.
    pub direction: Direction,
    /// The exact program file,
    /// or `None` for a rule about visitors on a port.
    pub program: Option<WindowsPath>,
    /// Whether matching traffic is allowed or blocked.
    pub action: Action,
    /// Any protocol,
    /// TCP or UDP.
    pub protocol: Protocol,
    /// This PC's local port for an incoming visitors rule,
    /// or `None` otherwise.
    ///
    /// `u16` is the width of a Windows Firewall port;
    /// `u32` would need a range check.
    pub local_port: Option<u16>,
    /// The other side's port for an outgoing program limit,
    /// or `None` otherwise.
    pub remote_port: Option<u16>,
    /// The other-side address limit,
    /// `LocalSubnet` for home visitors,
    /// or `None` for any address.
    pub address: Option<String>,
    /// The Windows network profiles the rule applies to.
    pub networks: Networks,
}

/// What:
///     `RuleConflict` names a limited allow that a wider block hides,
///     together with the file it was meant for.
/// Why:
///     Windows lets a block beat an allow,
///     so the block is kept and the caller can tell the person both rules clash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleConflict = { file: WindowsPath; block: Rule; allow: Rule };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleConflict {
    /// The present file the answers were for.
    pub file: WindowsPath,
    /// The block rule that covers the allow.
    pub block: Rule,
    /// The allow rule Windows cannot express under that block.
    pub allow: Rule,
}

/// What:
///     `DesiredRules` holds the exact Windows rules that must exist
///     and the conflicts found while computing them.
/// Why:
///     A caller that only computes desired rules still gets the conflicts to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DesiredRules = { rules: WindowsRule[]; conflicts: RuleConflict[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DesiredRules {
    /// Rules that must exist.
    pub rules: Vec<WindowsRule>,
    /// Limited allows covered by a wider block.
    pub conflicts: Vec<RuleConflict>,
}

/// What:
///     `RuleChanges` is the smallest list of additions and removals needed to turn
///     the existing Windows rules into the desired ones,
///     plus any conflicts found.
/// Why:
///     The caller applies only what changed,
///     in either direction,
///     and shows conflicts instead of silently dropping a block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleChanges = {
///   additions: WindowsRule[];
///   removals: WindowsRule[];
///   conflicts: RuleConflict[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleChanges {
    /// Rules that must be added.
    pub additions: Vec<WindowsRule>,
    /// Rules that must be removed.
    pub removals: Vec<WindowsRule>,
    /// Limited allows covered by a wider block.
    pub conflicts: Vec<RuleConflict>,
}

/// What:
///     `compute_windows_rules` turns active stored rules and present files into the exact
///     Windows Firewall rules that must exist and the conflicts found.
/// Why:
///     Every applying answer counts,
///     unlimited program rules beat folder rules,
///     and a limited allow under a block is reported while the block is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function computeWindowsRules(rules: Rule[], present: PresentFile[],
///   nowUnixSeconds: number, currentBootId: number): DesiredRules
/// ```
pub fn compute_windows_rules(
    rules: &[Rule],
    present: &[PresentFile],
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> DesiredRules {
    // An owned list starts empty; `Vec::new()` makes one.
    let mut desired: Vec<WindowsRule> = Vec::new();
    let mut conflicts: Vec<RuleConflict> = Vec::new();
    // Answers are grouped by the real file path, so two paths reaching one real file decide together.
    let mut answers_by_real: BTreeMap<&WindowsPath, Vec<&Rule>> = BTreeMap::new();
    for file in present {
        // `.as_deref()` lends the signer text instead of copying the owned String.
        let answers: Vec<&Rule> = answers_for_file(
            rules,
            &file.path,
            file.signer.company(),
            now_unix_seconds,
            current_boot_id,
        );
        let entry = answers_by_real.entry(&file.real_path).or_default();
        entry.extend(answers);
    }
    for (real_path, answers) in &answers_by_real {
        // Collect the allows that a wider block covers, including across two folders reaching one real file.
        let mut hidden_allows: Vec<&Rule> = Vec::new();
        for candidate in answers {
            if candidate.action != Action::Allow {
                continue;
            }
            for blocker in answers {
                if blocker.action != Action::Block {
                    continue;
                }
                if block_covers_allow(blocker, candidate) {
                    // `(*blocker).clone()` and `(*candidate).clone()` own copies for the conflict record.
                    let conflict: RuleConflict = RuleConflict {
                        file: (*real_path).clone(),
                        block: (*blocker).clone(),
                        allow: (*candidate).clone(),
                    };
                    if !conflicts.contains(&conflict) {
                        conflicts.push(conflict);
                    }
                    if !hidden_allows.contains(candidate) {
                        hidden_allows.push(candidate);
                    }
                }
            }
        }
        for candidate in answers {
            if hidden_allows.contains(candidate) {
                continue;
            }
            if let Some(windows_rule) = windows_rule_for_file(real_path, candidate) {
                desired.push(windows_rule);
            }
        }
    }
    for rule in rules {
        if !rule.is_active(now_unix_seconds, current_boot_id) {
            continue;
        }
        // An active answer with an end hides the lasting answer for the same port and protocol.
        if is_hidden_by_ending(rules, rule, now_unix_seconds, current_boot_id) {
            continue;
        }
        if let Some(windows_rule) = windows_rule_for_port(rule) {
            desired.push(windows_rule);
        }
    }
    // Sorting and `dedup()` make duplicate desired rules collapse to one exact rule.
    desired.sort();
    desired.dedup();
    return DesiredRules {
        rules: desired,
        conflicts,
    };
}

/// What:
///     `block_covers_allow` says whether a block applies to every kind of traffic its allow does.
/// Why:
///     A block on that scope hides the allow in Windows,
///     while a narrower block beside a wider allow can exist as two Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCoversAllow(block: Rule, allow: Rule): boolean
/// ```
fn block_covers_allow(
    block: &Rule,
    allow: &Rule,
) -> bool {
    // Both rules answer for the same file, so only their optional limits narrow scope.
    return limit_covers(block.target.limit(), allow.target.limit());
}

/// What:
///     `limit_covers` says whether a block's limit includes everything an allow's limit includes.
/// Why:
///     No limit covers every port and address;
///     an equal port or address limit covers the same scope;
///     a different or wider allow is not covered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitCovers(block: Limit | undefined, allow: Limit | undefined): boolean
/// ```
fn limit_covers(
    block_limit: Option<&Limit>,
    allow_limit: Option<&Limit>,
) -> bool {
    // `match` reads the block's limit first, then the allow's.
    match block_limit {
        None => return true,
        Some(Limit::Port {
            port: block_port,
        }) => {
            // `match` extracts the allow's port limit only when it has one.
            match allow_limit {
                Some(Limit::Port {
                    port: allow_port,
                }) => return block_port == allow_port,
                _ => return false,
            }
        }
        Some(Limit::Address {
            address: block_address,
        }) => {
            // The allow is covered only when it names the same address.
            match allow_limit {
                Some(Limit::Address {
                    address: allow_address,
                }) => return block_address == allow_address,
                _ => return false,
            }
        }
    }
}

/// What:
///     `windows_rule_for_file` builds one outgoing Windows rule for a present file
///     from one stored answer that applies to it.
/// Why:
///     The answer's action and limit become the Windows direction,
///     protocol,
///     port or address
///     and the every-network set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsRuleForFile(filePath: WindowsPath, rule: Rule): WindowsRule | undefined
/// ```
fn windows_rule_for_file(
    file_path: &WindowsPath,
    rule: &Rule,
) -> Option<WindowsRule> {
    // A port target never answers for one program file.
    match &rule.target {
        Target::Port {
            ..
        } => return None,
        Target::Program {
            ..
        }
        | Target::Folder {
            ..
        } => {}
    }
    // Only a program target carries a limit; a folder answer has none.
    let limit: Option<&Limit> = rule.target.limit();
    // `let ...` unpacks the protocol, other-side port and address fields from one limit.
    let (protocol, remote_port, address) = fields_for_limit(limit);
    // `.clone()` copies the borrowed path into the owned Windows rule.
    let program: Option<WindowsPath> = Some(file_path.clone());
    let name: String = windows_rule_name(rule);
    return Some(WindowsRule {
        name,
        direction: Direction::Outgoing,
        program,
        action: rule.action,
        protocol,
        local_port: None,
        remote_port,
        address,
        networks: Networks::ALL,
    });
}

/// What:
///     `fields_for_limit` turns one stored limit into the protocol,
///     other-side port and address fields of a Windows rule.
/// Why:
///     Windows needs a separate protocol and remote port field,
///     and a rule with no port has protocol `Any`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldsForLimit(limit: Limit | undefined): [Protocol, number | undefined, string | undefined]
/// ```
fn fields_for_limit(limit: Option<&Limit>) -> (Protocol, Option<u16>, Option<String>) {
    // `match` on the optional limit picks no limit, a port limit or an address limit.
    match limit {
        None => return (Protocol::Any, None, None),
        Some(Limit::Port {
            port: port_limit,
        }) => {
            let protocol: Protocol = match port_limit.protocol {
                PortProtocol::Tcp => Protocol::Tcp,
                PortProtocol::Udp => Protocol::Udp,
            };
            return (protocol, Some(port_limit.port), None);
        }
        Some(Limit::Address {
            address,
        }) => {
            return (Protocol::Any, None, Some(address.clone()));
        }
    }
}

/// What:
///     `windows_rule_for_port` builds one incoming Windows rule for visitors on a local port.
/// Why:
///     Opening a port lets visitors in on this PC's port from the private network and local subnet,
///     with TCP or UDP and no program named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsRuleForPort(rule: Rule): WindowsRule | undefined
/// ```
fn windows_rule_for_port(rule: &Rule) -> Option<WindowsRule> {
    // `let ... else` extracts the port and protocol or stops for a non-port rule.
    let Target::Port {
        port,
        protocol,
    } = &rule.target
    else {
        return None;
    };
    let wire_protocol: Protocol = match protocol {
        PortProtocol::Tcp => Protocol::Tcp,
        PortProtocol::Udp => Protocol::Udp,
    };
    // `.to_string()` allocates the owned address text for the Windows rule.
    let address: Option<String> = Some(HOME_REMOTE_ADDRESS.to_string());
    let name: String = windows_rule_name(rule);
    return Some(WindowsRule {
        name,
        direction: Direction::Incoming,
        program: None,
        action: rule.action,
        protocol: wire_protocol,
        local_port: Some(*port),
        remote_port: None,
        address,
        networks: Networks::HOME,
    });
}

/// What:
///     `plan_changes` finds the smallest list of additions and removals between the desired
///     rules and the rules that exist.
/// Why:
///     Comparing counts per exact rule removes nothing that is needed and adds nothing already present,
///     and repeated existing copies are removed down to the one desired copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planChanges(desired: WindowsRule[], existing: WindowsRule[]): RuleChanges
/// ```
pub fn plan_changes(
    desired: &[WindowsRule],
    existing: &[WindowsRule],
) -> RuleChanges {
    // Count both sides by exact rule so duplicates and differences are visible.
    let desired_counts: BTreeMap<&WindowsRule, usize> = count_rules(desired);
    // The existing side gets the same count map.
    let existing_counts: BTreeMap<&WindowsRule, usize> = count_rules(existing);
    // Both lists start empty; each difference appends exact rules to change.
    let mut additions: Vec<WindowsRule> = Vec::new();
    let mut removals: Vec<WindowsRule> = Vec::new();
    for (rule, desired_count) in &desired_counts {
        let existing_count: usize = match existing_counts.get(rule) {
            Some(count) => *count,
            None => 0,
        };
        if *desired_count > existing_count {
            for _ in 0..(*desired_count - existing_count) {
                // `(*rule).clone()` dereferences the borrowed map key and owns a copy for the list.
                additions.push((*rule).clone());
            }
        }
    }
    for (rule, existing_count) in &existing_counts {
        let desired_count: usize = match desired_counts.get(rule) {
            Some(count) => *count,
            None => 0,
        };
        if *existing_count > desired_count {
            for _ in 0..(*existing_count - desired_count) {
                // `(*rule).clone()` copies the key, so the committed rule outlives the count map.
                removals.push((*rule).clone());
            }
        }
    }
    return RuleChanges {
        additions,
        removals,
        conflicts: Vec::new(),
    };
}

/// What:
///     `count_rules` counts how many times each exact rule appears in a list.
/// Why:
///     Windows allows duplicates,
///     so one desired copy among two existing copies needs one removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countRules(rules: WindowsRule[]): Map<WindowsRule, number>
/// ```
fn count_rules(rules: &[WindowsRule]) -> BTreeMap<&WindowsRule, usize> {
    // An ordered map starts empty with `BTreeMap::new()`.
    let mut counts: BTreeMap<&WindowsRule, usize> = BTreeMap::new();
    for rule in rules {
        // `.entry(rule)` looks up the rule and `.or_insert(0)` starts its count at zero.
        let count: &mut usize = counts.entry(rule).or_insert(0);
        // `*count += 1` writes through the lent counter.
        *count += 1;
    }
    return counts;
}

/// What:
///     `reconcile` computes the desired exact Windows rules,
///     the smallest changes from the existing ones and any conflicts in one call.
/// Why:
///     The service needs both answers together after every rule,
///     file or boot check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconcile(rules: Rule[], present: PresentFile[], existing: WindowsRule[],
///   nowUnixSeconds: number, currentBootId: number): RuleChanges
/// ```
pub fn reconcile(
    rules: &[Rule],
    present: &[PresentFile],
    existing: &[WindowsRule],
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> RuleChanges {
    let desired: DesiredRules =
        compute_windows_rules(rules, present, now_unix_seconds, current_boot_id);
    // `&desired.rules` lends the list to the diff without giving it up.
    let mut changes: RuleChanges = plan_changes(&desired.rules, existing);
    // The conflicts come from the same desired computation the diff used.
    changes.conflicts = desired.conflicts;
    return changes;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "windows_rules_tests.rs"]
mod tests;
