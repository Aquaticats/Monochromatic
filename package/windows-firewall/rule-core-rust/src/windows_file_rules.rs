//! What:
//!     Building the out and in Windows rules for one stored answer on one file.
//! Why:
//!     Unlimited blocks need two rules while allows and limited blocks stay outgoing-only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function windowsRulesForFile(filePath: WindowsPath, rule: Rule): WindowsRule[]
//! ```

/// What:
///     `crate::answer_name::windows_rule_name` builds the rule's safe display name.
/// Why:
///     The moved outgoing rule builder carries the answer name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsRuleName } from './answer_name';
/// ```
use crate::answer_name::windows_rule_name;
/// What:
///     `crate::rule::{ Action, Direction, Limit, Networks, PortProtocol, Protocol, Rule, Target }`
///     are the stored rule pieces this helper turns into Windows rules.
/// Why:
///     `windows_rule_for_file` reads the answer's action,
///     target and limit and maps them to a Windows rule's direction,
///     protocol and networks.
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
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     `windows_rules_for_file` names one exact program file as a `WindowsPath`
///     and clones it into the outgoing rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::windows_rules::WindowsRule` is the exact rule shape built here.
/// Why:
///     The incoming rule is a copy with the other direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsRule } from './windows_rules';
/// ```
use crate::windows_rules::WindowsRule;

/// What:
///     `windows_rules_for_file` builds the out and in Windows rules for one applying answer.
/// Why:
///     An unlimited block must stop both leaving and arriving traffic,
///     while allows and limited blocks stay outgoing-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsRulesForFile(filePath: WindowsPath, rule: Rule): WindowsRule[]
/// ```
pub(super) fn windows_rules_for_file(
    file_path: &WindowsPath,
    rule: &Rule,
) -> Vec<WindowsRule> {
    // What: `let Some(outgoing) = ... else { return Vec::new(); }` binds the present rule
    //       and returns an empty owned list when the answer makes no Windows rule.
    // Why: A port answer never answers for one program file.
    let Some(outgoing) = windows_rule_for_file(file_path, rule) else {
        return Vec::new();
    };
    // `vec![outgoing]` is the macro building a one-element owned list;
    // `mut` allows pushing the incoming rule after it.
    let mut rules: Vec<WindowsRule> = vec![outgoing];
    // What: `&&` joins the block action with a `match` that is true when the target has no limit;
    //       `limit.is_none()` is true for a folder and an unlimited program, false for a port.
    // Why: Only an unlimited block must also stop traffic arriving at this PC.
    let unlimited_block: bool = rule.action == Action::Block
        && match &rule.target {
            Target::Program {
                limit,
                ..
            } => limit.is_none(),
            Target::Folder {
                ..
            } => true,
            Target::Port {
                ..
            } => false,
        };
    if unlimited_block {
        // `.clone()` copies the outgoing rule so the incoming one owns its own fields;
        // indexing `rules[0]` borrows the first rule to clone it.
        let mut incoming: WindowsRule = rules[0].clone();
        // `incoming.direction = ...` changes the copy's direction field.
        incoming.direction = Direction::Incoming;
        rules.push(incoming);
    }
    return rules;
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
    // What: `Some(WindowsRule { ... })` wraps the present variant of `Option`;
    //       `local_port: None` records that an outgoing program rule names no local port.
    // Why: The caller gets one rule or nothing when the answer makes none.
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
