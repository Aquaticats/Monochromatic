//! What:
//!     Turns one stored answer into the plain rule description the screen builders read.
//! Why:
//!     The service and the commands name an answered rule with the same words before undo.

/// What:
///     `crate::rule::{ Limit, Networks, Rule, Target, Direction }` are the stored answer pieces.
/// Why:
///     One stored answer is described from its action,
///     target,
///     limit and networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Limit, Networks, Rule, Target, Direction } from './rule.ts';
/// ```
use crate::rule::{
    Direction,
    Limit,
    Networks,
    Rule,
    Target,
};
/// What:
///     `crate::screen::RuleChoice` is the description of one rule shown to a person.
/// Why:
///     The undo screen and rule change screen speak of an answered rule through this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice } from './screen.ts';
/// ```
use crate::screen::RuleChoice;

/// What:
///     `rule_choice_from_rule` builds the screen description of one of the person's own answers.
///     Its sibling `rule_choice_from_other` describes a rule of Windows or another program.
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
            // What: `Option<u16>` is the other-side port when the rule has a port limit.
            // Why: The description shows that port beside the program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let remotePort: number | undefined;
            // ```
            let remote_port: Option<u16> = match limit {
                Some(Limit::Port {
                    port,
                }) => {
                    // What: `Some(...)` wraps the port the screen shows.
                    // Why: The screen shape needs the port present.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // remotePort = port.port;
                    // ```
                    Some(port.port)
                }
                _ => {
                    // What: `None` says the rule has no port limit.
                    // Why: The screen shape leaves the port absent.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // remotePort = undefined;
                    // ```
                    None
                }
            };
            // What: `Option<String>` is the other-side address when the rule has an address limit.
            // Why: The description shows that address beside the program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let address: string | undefined;
            // ```
            let address: Option<String> = match limit {
                Some(Limit::Address {
                    address,
                }) => {
                    // What: `Some(...)` wraps a copied address.
                    // Why: The screen shape owns its text.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // address = { ...address };
                    // ```
                    Some(address.clone())
                }
                _ => {
                    // What: `None` says the rule has no address limit.
                    // Why: The screen shape leaves the address absent.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // address = undefined;
                    // ```
                    None
                }
            };
            // What: `RuleChoice { ... }` describes an outgoing program answer.
            // Why: Screens read this plain shape without knowing stored rules.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { action: rule.action, direction: 'outgoing', ... };
            // ```
            return RuleChoice {
                action: rule.action,
                direction: Direction::Outgoing,
                networks: Networks::ALL,
                address,
                local_port: None,
                remote_port,
                program_path: {
                    // What: `Some(...)` wraps a copied program path.
                    // Why: The screen shape owns the path text.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // programPath = path.clone();
                    // ```
                    Some(path.clone())
                },
                came_with_windows: false,
            };
        }
        Target::Folder {
            path,
        } => {
            // What: `RuleChoice { ... }` describes an outgoing folder answer.
            // Why: Screens read the folder path through the same shape as a program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { action: rule.action, direction: 'outgoing', programPath: path, ... };
            // ```
            return RuleChoice {
                action: rule.action,
                direction: Direction::Outgoing,
                networks: Networks::ALL,
                address: None,
                local_port: None,
                remote_port: None,
                program_path: {
                    // What: `Some(...)` wraps the folder path the answer names.
                    // Why: The screen shape needs the path present.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // programPath = path.clone();
                    // ```
                    Some(path.clone())
                },
                came_with_windows: false,
            };
        }
        Target::Port {
            port,
            ..
        } => {
            // What: `RuleChoice { ... }` describes an incoming visitors answer.
            // Why: Screens show the opened port and its home network through this shape.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { action: rule.action, direction: 'incoming', localPort: port, ... };
            // ```
            return RuleChoice {
                action: rule.action,
                direction: Direction::Incoming,
                networks: Networks::HOME,
                address: {
                    // What: `Some(...)` wraps the home-network address limit.
                    // Why: Home visitors are limited to the local subnet.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // address = 'LocalSubnet';
                    // ```
                    Some("LocalSubnet".to_string())
                },
                local_port: {
                    // What: `Some(...)` wraps the local port visitors reach.
                    // Why: The screen shape names the opened port.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // localPort = port;
                    // ```
                    Some(*port)
                },
                remote_port: None,
                program_path: None,
                came_with_windows: false,
            };
        }
    }
}
