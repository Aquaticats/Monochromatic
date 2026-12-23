//! What:
//!     Turning stored answers and other programs' rules into the plain values
//!     that screens and service messages take.
//! Why:
//!     Commands name one rule by its Windows properties while screens describe it with rule choices.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ruleChoiceFromOther(rule: OtherRule): RuleChoice
//! export function ruleChoiceFromRule(rule: Rule): RuleChoice
//! export function otherRuleWithAction(rule: OtherRule, action: Action): OtherRule
//! ```

/// What:
///     `wfwc_rule_core::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     A rule's program path or a rule change's new target is Windows path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     This import brings the names below into this file.
/// Why:
///     The file uses those names directly.
use wfwc_rule_core::screen::{
    AudienceChoice,
    RuleChoice,
};
/// What:
///     `wfwc_rule_core::{ Action, Direction, Limit, Networks, Protocol, Rule, RuleChoice, Target }`
///     are the stored answer pieces and the screen-side rule choice.
/// Why:
///     Every conversion here between the service rule and the screen description uses these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Limit, Networks, Protocol, Rule, RuleChoice, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Limit,
    Networks,
    Protocol,
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::OtherRule` is every property of a rule of Windows or another program.
/// Why:
///     Commands read and change other rules through this serializable shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
/// What:
///     `wfwc_service_messages::OtherRule` is one Windows or program rule.
/// Why:
///     Rule choices map to and from other rules.
use wfwc_service_messages::OtherRule;

/// What:
///     `PORT_TCP` is the IP protocol number of TCP,
///     and `PORT_UDP` is the number of UDP.
/// Why:
///     An other rule's port names TCP or UDP through its protocol number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PORT_TCP = 6;
/// const PORT_UDP = 17;
/// ```
const PORT_TCP: i32 = 6;
/// The IP protocol number of UDP.
const PORT_UDP: i32 = 17;

/// What:
///     `parse_one_port` reads one numeric port from a Windows port list.
/// Why:
///     A rule's choice row shows a port only when the rule names exactly one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOnePort(text: string): number | undefined
/// ```
fn parse_one_port(text: &str) -> Option<u16> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() || trimmed.contains(',') || trimmed.contains('-') {
        return None;
    }
    // `trimmed.parse::<u16>()` reads one whole port or fails.
    let parsed: Result<u16, _> = trimmed.parse::<u16>();
    // `match` returns the port or nothing.
    match parsed {
        Ok(port) => return Some(port),
        Err(_) => return None,
    }
}

/// What:
///     `is_windows_builtin_other` says whether Windows itself ships this rule.
/// Why:
///     Deleting one of Windows' rules says an update may bring it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWindowsBuiltinOther(rule: OtherRule): boolean {
///   return rule.grouping.startsWith('@') && !rule.grouping.startsWith('@{');
/// }
/// ```
pub fn is_windows_builtin_other(rule: &OtherRule) -> bool {
    return rule.grouping.starts_with('@') && !rule.grouping.starts_with("@{");
}

/// What:
///     `rule_choice_from_other` builds the screen description of one rule of Windows or another program.
/// Why:
///     Choice lists,
///     confirmations and undo all describe an other rule through `RuleChoice`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoiceFromOther(rule: OtherRule): RuleChoice
/// ```
pub fn rule_choice_from_other(rule: &OtherRule) -> RuleChoice {
    let program_path: Option<WindowsPath> = if rule.application_name.trim().is_empty() {
        None
    } else {
        // `Some(...)` marks a rule that names one program file.
        Some(WindowsPath::new(rule.application_name.as_str()))
    };
    let address: Option<String> =
        if rule.remote_addresses.trim().is_empty() || rule.remote_addresses.trim() == "*" {
            None
        } else {
            Some(rule.remote_addresses.clone())
        };
    let local_port: Option<u16> = parse_one_port(rule.local_ports.as_str());
    let remote_port: Option<u16> = parse_one_port(rule.remote_ports.as_str());
    // `RuleChoice { ... }` copies the fields the screen builders read.
    return RuleChoice {
        action: rule.action,
        direction: rule.direction,
        networks: rule.networks,
        address,
        local_port,
        remote_port,
        program_path,
        came_with_windows: is_windows_builtin_other(rule),
    };
}

/// What:
///     `rule_choice_from_rule` builds the screen description of one of the person's own answers.
/// Why:
///     Undoing or changing an own answer confirms it with the same rule words as any rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoiceFromRule(rule: Rule): RuleChoice
/// ```
pub fn rule_choice_from_rule(rule: &Rule) -> RuleChoice {
    // `match` picks the target kind and builds one choice shape.
    match &rule.target {
        Target::Program {
            path,
            limit,
            ..
        } => {
            let remote_port: Option<u16> = match limit {
                Some(Limit::Port {
                    port,
                }) => Some(port.port),
                _ => None,
            };
            let address: Option<String> = match limit {
                Some(Limit::Address {
                    address,
                }) => Some(address.clone()),
                _ => None,
            };
            // `RuleChoice { ... }` describes an outgoing program answer.
            return RuleChoice {
                action: rule.action,
                direction: Direction::Outgoing,
                networks: Networks::ALL,
                address,
                local_port: None,
                remote_port,
                program_path: Some(path.clone()),
                came_with_windows: false,
            };
        }
        Target::Folder {
            path,
        } => {
            // `RuleChoice { ... }` describes an outgoing folder answer.
            return RuleChoice {
                action: rule.action,
                direction: Direction::Outgoing,
                networks: Networks::ALL,
                address: None,
                local_port: None,
                remote_port: None,
                program_path: Some(path.clone()),
                came_with_windows: false,
            };
        }
        Target::Port {
            port,
            ..
        } => {
            // `RuleChoice { ... }` describes an incoming visitors answer.
            return RuleChoice {
                action: rule.action,
                direction: Direction::Incoming,
                networks: Networks::HOME,
                address: Some("LocalSubnet".to_string()),
                local_port: Some(*port),
                remote_port: None,
                program_path: None,
                came_with_windows: false,
            };
        }
    }
}

/// What:
///     `other_rule_with_action` returns a copy of an other rule with the opposite action.
/// Why:
///     Changing another rule's action replaces one rule with one changed property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleWithAction(rule: OtherRule, action: Action): OtherRule
/// ```
pub fn other_rule_with_action(
    rule: &OtherRule,
    action: Action,
) -> OtherRule {
    let mut copy: OtherRule = rule.clone();
    copy.action = action;
    return copy;
}

/// What:
///     `protocol_for_rule` turns an other rule's protocol number into TCP,
///     UDP or any.
///     Its sibling is a bare number,
///     which Windows rules store but the rule core's protocol enum names.
/// Why:
///     A changed other rule keeps a protocol that still fits its port or lack of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolForRule(protocol: number): Protocol
/// ```
pub fn protocol_for_rule(protocol: i32) -> Protocol {
    if protocol == PORT_TCP {
        return Protocol::Tcp;
    }
    if protocol == PORT_UDP {
        return Protocol::Udp;
    }
    return Protocol::Any;
}

/// What:
///     `rule_choice_networks` maps one audience choice to Windows network profiles.
/// Why:
///     Changing who a rule is for sets the profiles the person chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audienceNetworks(choice: AudienceChoice): Networks
/// ```
pub fn audience_networks(choice: AudienceChoice) -> Networks {
    // `match` maps each audience variant to its profile set.
    match choice {
        AudienceChoice::HomeNetwork => return Networks::HOME,
        AudienceChoice::AnyPrivateNetwork => {
            return Networks {
                domain: false,
                private: true,
                public: true,
            };
        }
        AudienceChoice::Everyone => return Networks::ALL,
    }
}

/// What:
///     `other_rule_with_networks` returns a copy of an other rule with chosen networks.
/// Why:
///     Changing who a rule is for replaces only its network profiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleWithNetworks(rule: OtherRule, networks: Networks): OtherRule
/// ```
pub fn other_rule_with_networks(
    rule: &OtherRule,
    networks: Networks,
) -> OtherRule {
    let mut copy: OtherRule = rule.clone();
    copy.networks = networks;
    return copy;
}

/// What:
///     `other_rule_with_port` returns a copy of an other rule with a new local port.
/// Why:
///     Changing an incoming rule's port keeps its program,
///     action and networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleWithPort(rule: OtherRule, port: number): OtherRule
/// ```
pub fn other_rule_with_port(
    rule: &OtherRule,
    port: u16,
) -> OtherRule {
    let mut copy: OtherRule = rule.clone();
    copy.local_ports = port.to_string();
    return copy;
}

/// What:
///     `action_flipped` returns the opposite of an allow or block.
/// Why:
///     Changing a rule's action offers the opposite action instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function actionFlipped(action: Action): Action { return action === 'allow' ? 'block' : 'allow'; }
/// ```
pub fn action_flipped(action: Action) -> Action {
    if action == Action::Allow {
        return Action::Block;
    }
    return Action::Allow;
}
