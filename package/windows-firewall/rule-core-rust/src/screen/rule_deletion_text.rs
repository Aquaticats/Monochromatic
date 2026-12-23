//! What:
//!     The sentence a rule deletion screen shows about what remains after deleting one rule.
//! Why:
//!     The deletion screen tells the truth about other rules that still let visitors in or a program out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function deletionConsequenceText(deletion: RuleDeletion): string
//! ```

/// What:
///     `crate::rule::{ Action, Direction }` are the stored rule's action and traffic direction.
/// Why:
///     The deletion consequence depends on direction and action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Direction,
};
/// What:
///     `crate::screen::values::{ RuleChoice, RuleDeletion }` are the chosen rule and the facts after deleting it.
/// Why:
///     The sentence names the port or program and any other rule that still lets traffic through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice, RuleDeletion } from './values.ts';
/// ```
use crate::screen::values::{
    RuleChoice,
    RuleDeletion,
};

/// What:
///     `people_network_phrase` names the people a visitors rule covers,
///     such as `public networks` or `your home network`.
/// Why:
///     Deleting a port rule says which people can no longer reach the port,
///     using the same audience words the rule descriptions use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peopleNetworkPhrase(rule: RuleChoice): string
/// ```
fn people_network_phrase(rule: &RuleChoice) -> String {
    // `!` negates a flag and `.to_string()` copies the literal into owned text.
    if rule.networks.public && !rule.networks.private && !rule.networks.domain {
        return "public networks".to_string();
    }
    if rule.networks.private && !rule.networks.public && !rule.networks.domain {
        return "your home network".to_string();
    }
    if rule.networks.private && rule.networks.public && rule.networks.domain {
        return "any network".to_string();
    }
    return crate::screen::rule_choices::network_phrase(&rule.networks);
}

/// What:
///     `deletion_consequence_text` writes what changes when one existing rule is deleted.
/// Why:
///     Deleting a public port rule says public networks lose the port while home keeps it,
///     and deletion names another rule that still lets visitors in or the program out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deletionConsequenceText(deletion: RuleDeletion): string
/// ```
pub fn deletion_consequence_text(deletion: &RuleDeletion) -> String {
    let rule: &RuleChoice = &deletion.rule;
    // What: `match rule.direction` picks the incoming and outgoing arms;
    //       `Direction` is the stored enum of the two traffic directions.
    // Why: Visitors lose a port while programs lose permission to reach the internet.
    match rule.direction {
        Direction::Incoming => {
            // What: `.or(...)` picks the local port when present and the remote port otherwise,
            //       both `Option<u16>`; `let Some(port_number) = ... else` returns early on `None`.
            // Why: A visitors rule without a port has nothing a visitor could reach.
            let port_choice: Option<u16> = rule.local_port.or(rule.remote_port);
            let Some(port_number) = port_choice else {
                return "The rule no longer applies.".to_string();
            };
            let people: String = people_network_phrase(rule);
            if rule.action == Action::Allow {
                if let Some(other_name) = &deletion.other_visitors_rule {
                    // `sanitize_external` returns owned text with control characters escaped.
                    let safe_name: String = crate::screen::text::sanitize_external(other_name);
                    // `mut` allows `.push_str` to append to the owned sentence.
                    let mut text: String = format!(
                        "People on {people} will still reach port {port_number}: the rule \"{safe_name}\" lets them in."
                    );
                    if deletion.home_still_reaches {
                        text.push_str(" Home still can.");
                    }
                    return text;
                }
                let base: String =
                    format!("People on {people} will no longer reach port {port_number}.");
                if deletion.home_still_reaches {
                    return format!("{base} Home still can.");
                }
                return format!("{base} Then Windows decides.");
            }
            return format!(
                "This removes the rule that kept out people on {people} on port {port_number}. Then Windows decides."
            );
        }
        Direction::Outgoing => {
            // `match` on a borrow of the optional program path extracts the path or falls back.
            let name: String = match &rule.program_path {
                Some(path) => crate::screen::rows::program_file_name(path),
                None => "That program".to_string(),
            };
            if rule.action == Action::Allow {
                if let Some(other_name) = &deletion.other_blocks_program {
                    // `sanitize_external` strips control characters from the blocking rule's name.
                    let safe_name: String = crate::screen::text::sanitize_external(other_name);
                    return format!(
                        "The rule \"{safe_name}\" still keeps {name} off the internet."
                    );
                }
                if let Some(other_name) = &deletion.other_allows_program {
                    let safe_name: String = crate::screen::text::sanitize_external(other_name);
                    return format!(
                        "{name} can still use the internet: the rule \"{safe_name}\" still lets it out."
                    );
                }
                match deletion.windows_allows_programs_out {
                    Some(false) => {
                        return format!("{name} will no longer be able to use the internet.");
                    }
                    Some(true) => {
                        return format!(
                            "This removes the rule that let {name} use the internet. Nobody has decided about it then, and it can still use the internet."
                        );
                    }
                    None => {
                        return format!(
                            "This removes the rule that let {name} use the internet. What Windows does with it then could not be read."
                        );
                    }
                }
            }
            if let Some(other_name) = &deletion.other_blocks_program {
                // `sanitize_external` strips control characters from the blocking rule's name.
                let safe_name: String = crate::screen::text::sanitize_external(other_name);
                return format!("The rule \"{safe_name}\" still keeps {name} off the internet.");
            }
            if let Some(other_name) = &deletion.other_allows_program {
                let safe_name: String = crate::screen::text::sanitize_external(other_name);
                return format!(
                    "This removes the rule that kept {name} off the internet. The rule \"{safe_name}\" still lets it out."
                );
            }
            match deletion.windows_allows_programs_out {
                Some(true) => {
                    return format!(
                        "This removes the rule that kept {name} off the internet. It can use the internet again, like any program you did not decide on."
                    );
                }
                Some(false) => {
                    return format!(
                        "This removes the rule that kept {name} off the internet. It will stay blocked until you decide."
                    );
                }
                None => {
                    return format!(
                        "This removes the rule that kept {name} off the internet. What Windows does with it then could not be read."
                    );
                }
            }
        }
    }
}
