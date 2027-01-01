//! What:
//!     Turns one rule of Windows or another program into the plain description the screens read.
//! Why:
//!     The service and the commands describe another rule with the same words before undo and change.

/// What:
///     `crate::types::OtherRule` is every property of one rule made by Windows or another program.
/// Why:
///     The description reads the program,
///     direction,
///     networks,
///     ports,
///     action and group from that rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from './types.ts';
/// ```
use crate::types::OtherRule;
/// What:
///     `wfwc_rule_core::WindowsPath` is the case-insensitive Windows path text.
/// Why:
///     A rule naming a program file carries that path to the screen unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_rule_core::screen::RuleChoice` is the plain rule description the screen builders read.
/// Why:
///     The description is shared with the commands that show the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::RuleChoice;

/// What:
///     `parse_one_port` reads one whole port from a Windows port list.
///     Its siblings are the port range and a list of several ports,
///     which this description does not name as one port.
/// Why:
///     A rule's choice row shows a port only when the rule names exactly one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOnePort(text: string): number | undefined
/// ```
fn parse_one_port(text: &str) -> Option<u16> {
    // What: `trim()` ignores spaces Windows may keep around the port text.
    // Why: A port with surrounding spaces should still read as one port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.trim();
    // ```
    let trimmed: &str = text.trim();
    if trimmed.is_empty() || trimmed.contains(',') || trimmed.contains('-') {
        // What: `None` says this text names no single port.
        // Why: A range or comma list is not one port to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: `trimmed.parse::<u16>()` reads one whole port or fails.
    // Why: The screen shows one port number when the rule names one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed: number | undefined = Number.isInteger(Number(trimmed)) ? Number(trimmed) : undefined;
    // ```
    let parsed: Result<u16, _> = trimmed.parse::<u16>();
    // `match` returns the port or nothing.
    match parsed {
        Ok(port) => {
            // What: `Some(...)` wraps the single parsed port.
            // Why: The caller shows this port.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return port;
            // ```
            return Some(port);
        }
        Err(_) => {
            // What: `None` says the text was not a whole port number.
            // Why: A non-number names no port to show.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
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
    // What: `starts_with` checks the group prefix Windows' own rules use.
    // Why: A Windows group starts with `@` but not with a custom `@{`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rule.grouping.startsWith('@') && !rule.grouping.startsWith('@{');
    // ```
    return rule.grouping.starts_with('@') && !rule.grouping.starts_with("@{");
}

/// What:
///     `rule_choice_from_other` builds the screen description of one rule of Windows or another program.
/// Why:
///     Rule choices,
///     confirmations and undo all describe an other rule through `RuleChoice`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoiceFromOther(rule: OtherRule): RuleChoice
/// ```
pub fn rule_choice_from_other(rule: &OtherRule) -> RuleChoice {
    // What: `Option<WindowsPath>` is the program file when the rule names one.
    // Why: The description shows a program path only when present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let programPath: WindowsPath | undefined;
    // ```
    let program_path: Option<WindowsPath> = if rule.application_name.trim().is_empty() {
        // What: `None` says the rule names no program file.
        // Why: A port-only rule has no program path to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // programPath = undefined;
        // ```
        None
    } else {
        // What: `Some(...)` marks a rule that names one program file.
        // Why: The description carries the rule's program path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // programPath = new WindowsPath(rule.application_name);
        // ```
        Some(WindowsPath::new(rule.application_name.as_str()))
    };
    // What: `Option<String>` is the other-side address when the rule limits one.
    // Why: The description shows an address only when it limits one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let address: string | undefined;
    // ```
    let address: Option<String> =
        if rule.remote_addresses.trim().is_empty() || rule.remote_addresses.trim() == "*" {
            // What: `None` says the rule covers every address.
            // Why: A star address is no limit to show.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // address = undefined;
            // ```
            None
        } else {
            // What: `Some(...)` keeps the address text for the rule description.
            // Why: The screen shape owns its text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // address = rule.remote_addresses;
            // ```
            Some(rule.remote_addresses.clone())
        };
    // What: `Option<u16>` is this PC's port when the rule names exactly one.
    // Why: An incoming rule's port is shown beside its audience.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const localPort = parseOnePort(rule.local_ports);
    // ```
    let local_port: Option<u16> = parse_one_port(rule.local_ports.as_str());
    // What: `Option<u16>` is the other side's port when the rule names exactly one.
    // Why: An outgoing rule's port is shown beside its program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remotePort = parseOnePort(rule.remote_ports);
    // ```
    let remote_port: Option<u16> = parse_one_port(rule.remote_ports.as_str());
    // What: `RuleChoice { ... }` copies the fields the screen builders read.
    // Why: Every screen describes this rule through one shared shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { action, direction, networks, address, localPort, remotePort, programPath, cameWithWindows };
    // ```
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
