//! What:
//!     The question before a port is opened to visitors.
//! Why:
//!     Before saying yes a person reads who waits on the port,
//!     which rule goes away for it,
//!     and who will be let in from which network.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function openPortConfirmationScreen(request: OpenPortRequest): Screen
//! ```

/// What:
///     `crate::screen::question::confirmation_question` is the question that takes `y` or Enter.
/// Why:
///     Opening a port is confirmed like every other change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::waiting_program_display_name` names a program with the services of Windows in it.
/// Why:
///     Many services share `svchost.exe`,
///     so its name alone would not say who waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitingProgramDisplayName } from './rows.ts';
/// ```
use crate::screen::rows::waiting_program_display_name;
/// What:
///     `crate::screen::text::sanitize_external` cleans a name that comes from outside.
/// Why:
///     Any program can name a rule,
///     and a name must not move the cursor or fake a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;
/// What:
///     `crate::screen::values::{ BlockingRule, OpenPortRequest, ThisNetwork, WaitingProgram }`
///     are what the command found out about the port,
///     the rule in the way,
///     the network and the waiting program.
/// Why:
///     This file turns them into sentences and asks Windows nothing itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule, OpenPortRequest, ThisNetwork, WaitingProgram } from './values.ts';
/// ```
use crate::screen::values::{
    BlockingRule,
    OpenPortRequest,
    ThisNetwork,
    WaitingProgram,
};
/// What:
///     `crate::screen::{ Line, Screen, Span }` are a line of a screen,
///     the whole screen and a piece of text within a line.
/// Why:
///     The path of the waiting program is a piece that must not be cut at the end of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line, Screen, Span } from './screen.ts';
/// ```
use crate::screen::{
    Line,
    Screen,
    Span,
};

/// What:
///     `indented` makes a line that starts two spaces in,
///     as every sentence of a question does.
/// Why:
///     What `wfwc` says stands apart from what the person typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indented = (text: string): Line => Line.plain(`  ${text}`);
/// ```
fn indented(text: &str) -> Line {
    return Line::plain(&format!("  {text}"));
}

/// What:
///     `rule_in_the_way` names the rule that turns visitors away.
///     `Option<&BlockingRule>` is a borrowed rule,
///     or `None` when there is none and so nothing to say.
/// Why:
///     Opening the port deletes this rule.
///     When Windows made it by itself,
///     the person learns where it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleInTheWay(rule: BlockingRule | undefined): Line | undefined
/// ```
fn rule_in_the_way(rule: Option<&BlockingRule>) -> Option<Line> {
    // `?` leaves with `None` when no rule is in the way.
    let found: &BlockingRule = rule?;
    let name: String = sanitize_external(&found.name);
    let origin: &str = if found.came_with_windows {
        " Windows made it when its pop-up was closed."
    } else {
        ""
    };
    return Some(indented(&format!(
        "A rule named \"{name}\" turns them away.{origin}"
    )));
}

/// What:
///     `who_waits` says which program waits for visitors on the port,
///     that Windows does not tell its name,
///     or that nothing waits.
/// Why:
///     An open port leads to this program and to nothing else,
///     and with nobody waiting the person has forgotten to start the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoWaits(request: OpenPortRequest): Line[]
/// ```
fn who_waits(request: &OpenPortRequest) -> Vec<Line> {
    let port: u16 = request.port;
    return match &request.waiting_program {
        WaitingProgram::Named {
            program,
            services,
        } => {
            let name: String = waiting_program_display_name(program, services.as_slice());
            Vec::from([
                indented(&format!("{name} is waiting for visitors on port {port}.")),
                Line::new(Vec::from([
                    Span::plain("  "),
                    Span::unbreakable(program.path.as_str()),
                ])),
            ])
        }
        WaitingProgram::Unnamed => Vec::from([
            indented(&format!(
                "A program is waiting for visitors on port {port}, but Windows does not tell its name."
            )),
            indented("Something is on this port, so opening it lets people in."),
        ]),
        WaitingProgram::Nothing => Vec::from([
            indented(&format!(
                "Nothing on this PC is waiting for visitors on port {port} right now."
            )),
            indented("Start the server first if you expected one."),
        ]),
    };
}

/// What:
///     `who_stays_out` says that people on this network are not let in,
///     and what to do when it is the home network after all.
///     On a home network there is nothing to say.
/// Why:
///     Windows takes every new network for a public one.
///     Without this sentence the port would be open,
///     the friend in the next room would not get in,
///     and nothing would say why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoStaysOut(network: ThisNetwork): Line[]
/// ```
fn who_stays_out(network: ThisNetwork) -> Vec<Line> {
    return match network {
        ThisNetwork::Home => Vec::new(),
        ThisNetwork::Public => Vec::from([
            indented(
                "But Windows takes the network this PC is on for a public one, so people there stay out.",
            ),
            indented(
                "If it is your home network, tell Windows in its settings: Network & internet, then this network, then Private network.",
            ),
        ]),
        ThisNetwork::Work => Vec::from([indented(
            "This PC is on a work network now, and people there stay out.",
        )]),
    };
}

/// What:
///     `open_port_confirmation_screen` says who waits on a port,
///     which rule turns visitors away and what opening it lets in,
///     and asks for `y`.
/// Why:
///     `wfwc open` lets other people reach this PC,
///     so all of it is said before the change and not after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPortConfirmationScreen(request: OpenPortRequest): Screen
/// ```
pub fn open_port_confirmation_screen(request: &OpenPortRequest) -> Screen {
    let nothing_waits: bool = request.waiting_program == WaitingProgram::Nothing;
    let mut lines: Vec<Line> = who_waits(request);
    if !nothing_waits {
        // `extend` adds the one line, or none when no rule is in the way.
        lines.extend(rule_in_the_way(request.blocking_rule.as_ref()));
    }
    lines.push(Line::empty());
    lines.push(indented(if request.blocking_rule.is_some() {
        "This deletes that rule, and lets in people on your home network."
    } else if nothing_waits {
        "This lets in people on your home network as soon as something does."
    } else {
        "This lets in people on your home network."
    }));
    lines.extend(who_stays_out(request.this_network));
    if let Some(other_name) = &request.other_rule_letting_visitors_in {
        let name: String = sanitize_external(other_name);
        lines.push(indented(&format!(
            "The rule \"{name}\" also lets visitors in on port {}.",
            request.port
        )));
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}
