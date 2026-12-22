//! Parses the `orca` control command:
//!  commands through the installed Orca 51 D-Bus interface.
//!
//! Orca 51 publishes `org.gnome.Orca1.Service` at `/org/gnome/Orca1/Service`
//!  (`SpeakMessage`,
//!  `PresentMessage`,
//!  `GetVersion`,
//!  `GetAtspiVersion`,
//!  `Quit`)
//!  and one `org.gnome.Orca1.<Module>` interface per registered module at
//!  `/org/gnome/Orca1/Service/<Module>`,
//!  whose command methods take one `notify_user` boolean.

/// Imports the command union shared with the rest of the protocol.
use super::Command;

/// One Orca D-Bus command a control client can request.
///
/// What:
///      `pub enum OrcaCommand { ... }`.
///  A closed set of the top-level service calls plus one generic module command.
/// Why:
///       Parsing turns the line into a typed request,
///  and execution can name the exact method it calls in errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OrcaCommand =
///   | { kind: "speak"; message: string }
///   | { kind: "present"; message: string }
///   | { kind: "version" }
///   | { kind: "atspiVersion" }
///   | { kind: "quit" }
///   | { kind: "module"; module: string; command: string; notifyUser: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrcaCommand {
    /// Speak a message through `org.gnome.Orca1.Service.SpeakMessage`.
    Speak {
        /// Text passed as the message.
        message: String,
    },
    /// Present a message through speech and braille using `PresentMessage`.
    Present {
        /// Text passed as the message.
        message: String,
    },
    /// Read Orca's version through `GetVersion`.
    Version,
    /// Read Orca's AT-SPI version through `GetAtspiVersion`.
    AtspiVersion,
    /// Ask Orca to quit through `Quit`.
    Quit,
    /// Run `command` on Orca's `module` interface with `notify_user`.
    Module {
        /// Interface suffix after `org.gnome.Orca1.` and path suffix after `/org/gnome/Orca1/Service/`.
        module: String,
        /// D-Bus method name on that interface.
        command: String,
        /// Whether Orca should announce the command's user-facing result.
        notify_user: bool,
    },
}

/// Answers whether a token is a usable D-Bus interface or path component.
///
/// What:
///      `fn valid_component(text: &str) -> bool`.
///  True for a nonempty string of ASCII letters and digits.
/// Why:
///       Module and command names are CamelCase Orca class and method names,
///  and refusing punctuation keeps a bad request from building a malformed interface name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const validComponent = (text: string) => /^[A-Za-z0-9]+$/.test(text);
/// ```
fn valid_component(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    return text.bytes().all(|byte| return byte.is_ascii_alphanumeric());
}

/// Parses the tokens after `orca command`.
///
/// What:
///      `fn parse_module_command(rest: &str) -> Result<OrcaCommand, String>`.
///  `MODULE COMMAND [notify-user=true|false]`.
/// Why:
///       One generic form reaches every Orca module command without guessing a per-command list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseModuleCommand(rest: string): OrcaCommand {
///   const [module, command, notify, ...extra] = rest.split(/\s+/);
///   if (!validComponent(module) || !validComponent(command)) throw "orca command requires MODULE COMMAND";
///   if (extra.length) throw "orca command takes at most a notify-user option";
///   let notifyUser = true;
///   if (notify === "notify-user=true") notifyUser = true;
///   else if (notify === "notify-user=false") notifyUser = false;
///   else if (notify !== undefined) throw "orca command notify-user must be true or false";
///   return { kind: "module", module, command, notifyUser };
/// }
/// ```
fn parse_module_command(rest: &str) -> Result<OrcaCommand, String> {
    let mut tokens = rest.split_whitespace();
    let Some(module) = tokens.next() else {
        return Err("orca command requires MODULE COMMAND".to_string());
    };
    if !valid_component(module) {
        return Err(format!(
            "orca command MODULE must be letters and digits, got: {module}"
        ));
    }
    let Some(command) = tokens.next() else {
        return Err("orca command requires MODULE COMMAND".to_string());
    };
    if !valid_component(command) {
        return Err(format!(
            "orca command COMMAND must be letters and digits, got: {command}"
        ));
    }
    let mut notify_user = true;
    if let Some(token) = tokens.next() {
        if token == "notify-user=true" {
            notify_user = true;
        } else if token == "notify-user=false" {
            notify_user = false;
        } else {
            return Err(format!(
                "orca command takes at most notify-user=true or notify-user=false, got: {token}"
            ));
        }
    }
    if tokens.next().is_some() {
        return Err("orca command takes at most a notify-user option".to_string());
    }
    return Ok(OrcaCommand::Module {
        module: module.to_string(),
        command: command.to_string(),
        notify_user,
    });
}

/// Parses one line's text after `orca `.
///
/// What:
///      `pub(super) fn parse(rest: &str) -> Result<Command, String>`.
///  Matches `speak`,
///      `present`,
///      `version`,
///      `atspi-version`,
///      `quit`,
///  or `command MODULE COMMAND [notify-user=...]`.
///  Message forms keep the rest of the line verbatim because messages contain spaces.
/// Why:
///       The control socket's one-line grammar must route every Orca D-Bus call through one
///  parser with clear refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOrca(rest: string): Command {
///   const space = rest.indexOf(" ");
///   const verb = space < 0 ? rest : rest.slice(0, space);
///   const argumentsText = space < 0 ? "" : rest.slice(space + 1);
///   switch (verb) { ... }
/// }
/// ```
pub(super) fn parse(rest: &str) -> Result<Command, String> {
    let (verb, arguments) = match rest.split_once(' ') {
        Some((verb, arguments)) => (verb, arguments),
        None => (rest, ""),
    };
    match verb {
        "speak" => {
            if arguments.is_empty() {
                return Err("orca speak requires a message".to_string());
            }
            return Ok(Command::Orca(OrcaCommand::Speak {
                message: arguments.to_string(),
            }));
        }
        "present" => {
            if arguments.is_empty() {
                return Err("orca present requires a message".to_string());
            }
            return Ok(Command::Orca(OrcaCommand::Present {
                message: arguments.to_string(),
            }));
        }
        "version" => {
            if !arguments.trim().is_empty() {
                return Err("orca version takes no arguments".to_string());
            }
            return Ok(Command::Orca(OrcaCommand::Version));
        }
        "atspi-version" => {
            if !arguments.trim().is_empty() {
                return Err("orca atspi-version takes no arguments".to_string());
            }
            return Ok(Command::Orca(OrcaCommand::AtspiVersion));
        }
        "quit" => {
            if !arguments.trim().is_empty() {
                return Err("orca quit takes no arguments".to_string());
            }
            return Ok(Command::Orca(OrcaCommand::Quit));
        }
        "command" => return Ok(Command::Orca(parse_module_command(arguments)?)),
        other => {
            return Err(format!(
                "orca does not take {other}; its commands are speak, present, version, atspi-version, quit and command"
            ));
        }
    }
}

/// Unit tests for the `orca` command parser.
#[cfg(test)]
#[path = "protocol_orca_tests.rs"]
mod tests;
