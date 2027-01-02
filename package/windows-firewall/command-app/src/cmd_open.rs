//! What:
//!     `wfwc open <port>`:
//!     finding the program waiting on the port and any rule that turns visitors away,
//!     confirming what it deletes and lets in,
//!     and applying the visitors answer.
//! Why:
//!     Friends at home reach a server on this PC without the built-in firewall window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runOpen(env: Environment, portText: string, yes: boolean): number
//! ```

/// What:
///     `crate::change_flow::{ ChangeKind, perform_confirmed_change }` runs the confirmed port opening.
/// Why:
///     It opens Windows' permission window once and shows the done screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeKind, performConfirmedChange } from './change_flow.ts';
/// ```
use crate::change_flow::{
    ChangeKind,
    perform_confirmed_change,
};
/// What:
///     `crate::deletion_facts::other_incoming_allow_on_port` finds another rule letting visitors in.
/// Why:
///     Opening a port says when another rule still lets visitors in on that port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherIncomingAllowOnPort } from './deletion_facts.ts';
/// ```
use crate::deletion_facts::other_incoming_allow_on_port;
/// What:
///     `crate::environment::{ ConfirmedChange, Environment, ReadAnswer }` are the machine and change types.
/// Why:
///     Looking reads the port and program through the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConfirmedChange, Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    ConfirmedChange,
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::other_rules::blocking_incoming_rule_on_port` finds a block rule for the port.
/// Why:
///     The confirmation names the rule it deletes before opening the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockingIncomingRuleOnPort } from './other_rules.ts';
/// ```
use crate::other_rules::blocking_incoming_rule_on_port;
/// What:
///     `crate::output::{ confirm_screen, show_screen }` print and ask through the environment.
/// Why:
///     The confirmation asks `y` and Enter leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    confirm_screen,
    show_screen,
};
/// What:
///     `crate::rule_shapes::is_windows_builtin_other` says whether Windows shipped a rule.
/// Why:
///     The confirmation says when the deleted rule came with Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsBuiltinOther } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::is_windows_builtin_other;
/// What:
///     `wfwc_rule_core::screen::{ BlockingRule, OpenPortRequest, Screen, WaitingProgram, not_a_port_screen,
///     open_port_confirmation_screen, service_not_answering_screen, service_not_running_screen }`
///     are the blocking-rule note,
///     the open-port request,
///     the Screen type,
///     the waiting-program value and the open-port screens.
/// Why:
///     Every word of `wfwc open` comes from the one screen place,
///     and the waiting-program value is read from the service reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule, OpenPortRequest, Screen, WaitingProgram, notAPortScreen, openPortConfirmationScreen, serviceNotAnsweringScreen, serviceNotRunningScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    BlockingRule,
    OpenPortRequest,
    Screen,
    WaitingProgram,
    not_a_port_screen,
    open_port_confirmation_screen,
    service_not_answering_screen,
    service_not_running_screen,
    service_still_working_screen,
};
/// What:
///     `wfwc_rule_core::{ Action, Expiry, PortProtocol, ProgramMatch, Rule, Target }` are the answer pieces.
/// Why:
///     Opening a port stores one visitors answer and names the waiting program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PortProtocol, ProgramMatch, Rule, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    PortProtocol,
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::{ OtherRule, SeenTarget, ServiceStateView }` are the change and state values.
/// Why:
///     Opening a port sends what the person saw and deletes a blocking rule by its full properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule, SeenTarget, ServiceStateView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    OtherRule,
    SeenTarget,
    ServiceStateView,
};

/// What:
///     `LOWEST_PORT` and `HIGHEST_PORT` are the ends of the Windows port range.
/// Why:
///     A typed port outside this range is refused with the not-a-port screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOWEST_PORT = 1;
/// const HIGHEST_PORT = 65535;
/// ```
const LOWEST_PORT: u16 = 1;
/// The highest port number Windows Firewall accepts.
const HIGHEST_PORT: u16 = 65_535;

/// What:
///     `parse_port` reads a typed port as a number in the Windows range.
/// Why:
///     `wfwc open` accepts only whole ports from 1 to 65535.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePort(text: string): number | undefined
/// ```
fn parse_port(text: &str) -> Option<u16> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    for character in trimmed.chars() {
        if !character.is_ascii_digit() {
            return None;
        }
    }
    // `trimmed.parse::<u16>()` reads the number or fails for overflow.
    let parsed: Result<u16, _> = trimmed.parse::<u16>();
    let port: u16 = match parsed {
        Ok(value) => value,
        Err(_) => return None,
    };
    if !(LOWEST_PORT..=HIGHEST_PORT).contains(&port) {
        return None;
    }
    // `Some(port)` wraps a whole port inside the range.
    return Some(port);
}

/// What:
///     `blocking_rule_of` turns one matching block rule into the screen's blocking-rule note.
/// Why:
///     The confirmation names the rule and says whether Windows shipped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingRuleOf(rule: OtherRule): BlockingRule { ... }
/// ```
fn blocking_rule_of(rule: &OtherRule) -> BlockingRule {
    return BlockingRule {
        name: rule.name.clone(),
        came_with_windows: is_windows_builtin_other(rule),
    };
}

/// What:
///     `run_open` validates the port,
///     shows what waits and what rule turns visitors away,
///     confirms and opens the port.
/// Why:
///     The person sees the waiting program and deleted rule before Windows' permission window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOpen(env: Environment, portText: string, yes: boolean): number
/// ```
pub fn run_open(
    env: &mut dyn Environment,
    port_text: &str,
    yes: bool,
) -> i32 {
    let parsed: Option<u16> = parse_port(port_text);
    let Some(port) = parsed else {
        let screen: Screen = not_a_port_screen(port_text);
        show_screen(env, &screen);
        return 2;
    };
    let state_answer: ReadAnswer<ServiceStateView> = env.service_state();
    match state_answer {
        ReadAnswer::Value(_) => {}
        ReadAnswer::Refused(_) => {
            let screen: Screen = service_not_running_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_running_screen();
            show_screen(env, &screen);
            return 1;
        }
    }
    let waiting_program: WaitingProgram = match env.waiting_program(port, PortProtocol::Tcp) {
        ReadAnswer::Value(waiting) => waiting,
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::Refused(_) | ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let all_rules: Result<Vec<OtherRule>, String> = env.all_other_rules();
    let rules: Vec<OtherRule> = match all_rules {
        Ok(list) => list,
        Err(_) => {
            let screen: Screen = service_not_running_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let blocking: Option<OtherRule> = blocking_incoming_rule_on_port(rules.as_slice(), port);
    let blocking_rule: Option<BlockingRule> = blocking.as_ref().map(blocking_rule_of);
    let other_rule_letting_visitors_in: Option<String> =
        other_incoming_allow_on_port(rules.as_slice(), port, true);
    let request: OpenPortRequest = OpenPortRequest {
        port,
        waiting_program,
        blocking_rule,
        blocked_program_rule: None,
        other_rule_letting_visitors_in,
        // A state that cannot be read counts as a home network, so nothing is claimed that nobody knows.
        this_network: env.firewall_report().unwrap_or_default().this_network,
    };
    let screen: Screen = open_port_confirmation_screen(&request);
    if !confirm_screen(env, &screen, yes) {
        return 1;
    }
    let id: String = env.new_rule_id();
    let target: Target = Target::Port {
        port,
        protocol: PortProtocol::Tcp,
    };
    let rule: Rule = Rule::new(id.as_str(), Action::Allow, target, Expiry::Forever);
    let seen: SeenTarget = SeenTarget::Port {
        port,
        protocol: PortProtocol::Tcp,
    };
    let confirmed: ConfirmedChange = ConfirmedChange::OpenPort {
        seen,
        answer: rule.clone(),
        blocking_rule: blocking.map(Box::new),
    };
    return perform_confirmed_change(env, &confirmed, ChangeKind::OpenPort, Some(&rule));
}
