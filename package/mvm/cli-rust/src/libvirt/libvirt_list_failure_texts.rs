//! What:
//!     Builds the failure sentences today's libvirt listing prints for a failed,
//!     stopped or unreachable virsh command.
//! Why:
//!     Every message quotes the command line,
//!     cuts long arguments and adds the start advice for the chosen tool origin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/libvirt-errors.ts and spawn-errors.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends,
///     including U+FEFF and excluding U+0085.
///     Its sibling is `str::trim`,
///which follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's error messages quote command output after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the finished answer's type.
/// What:
///     `ProgramAnswer` holds the exit status,
///     streams and deadline flag of one program run.
///     Its sibling is today's `CommandFailedError`,
///which also carries a signal name.
/// Why:
///     The failure sentences read the status and standard error from this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VirshAnswer } from './virsh.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the chosen tool and its origin.
/// What:
///     `VirshTool` holds the executable,
/// its leading arguments and origin,
///     and `ToolOrigin` names the three ways today's program chooses it.
///     Their sibling is today's `ToolCommand` type.
/// Why:
///     Each failure names the executable and prints the advice for its origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ToolCommand } from './libvirt-tools.ts';
/// ```
use crate::libvirt::libvirt_tool::{
    ToolOrigin,
    VirshTool,
    tool_json,
};

/// Import the JavaScript string length helper used to cut long arguments.
/// What:
///     `utf16_length` counts the UTF-16 code units JavaScript's `string.length` counts.
///     Its sibling `str::len` counts UTF-8 bytes.
/// Why:
///     Today's error renderer measures arguments by JavaScript string length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const length = (text: string) => text.length;
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::utf16_length;

/// Longest argument shown in full in a command line,
/// copied from `SHOWN_ARGUMENT_CHARACTERS` in `package/mvm/cli/src/spawn-errors.ts:17`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_ARGUMENT_CHARACTERS = 300;
/// ```
const SHOWN_ARGUMENT_CHARACTERS: usize = 300;

/// Cut one long argument the way today's command line renderer does.
/// What:
///     `fn shorten_argument` leaves a short argument whole,
///     or keeps its first 300 UTF-16 units and names the rest.
///     Its sibling is today's `renderCommandLine` argument shortening.
/// Why:
///     A long argument in an error must not fill the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shorten = (argument) => argument.length <= 300 ? argument : `${argument.slice(0, 300)}...(${argument.length - 300} more characters)`;
/// ```
fn shorten_argument(argument: &str) -> String {
    let length: usize = utf16_length(argument);
    if length <= SHOWN_ARGUMENT_CHARACTERS {
        return argument.to_owned();
    }
    let mut cut: String = String::new();
    let mut taken: usize = 0;
    for character in argument.chars() {
        let width: usize = character.len_utf16();
        if taken + width > SHOWN_ARGUMENT_CHARACTERS {
            break;
        }
        cut.push(character);
        taken += width;
    }
    return format!(
        "{cut}...({} more characters)",
        length - SHOWN_ARGUMENT_CHARACTERS
    );
}

/// Render one command and its arguments as a message names it.
/// What:
///     `fn render_command_line` joins the executable and each argument with spaces,
/// cutting long arguments.
///     Its sibling is today's `renderCommandLine`.
/// Why:
///     Every failed virsh message begins with this command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renderCommandLine = (command, args) => [command, ...args.map(shorten)].join(' ');
/// ```
pub(crate) fn render_command_line(
    command: &str,
    args: &[String],
) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(args.len() + 1);
    parts.push(command.to_owned());
    for argument in args {
        parts.push(shorten_argument(argument.as_str()));
    }
    return parts.join(" ");
}

/// The start advice today's failures add.
/// What:
///     `fn session_daemon_advice` builds the start commands for the tool's origin and quotes the configured virsh command.
///     Its sibling is today's `sessionDaemonAdvice`.
/// Why:
///     Both a failed connection and a stopped call end with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionDaemonAdvice(virsh) { return [ 'To see why ...', ...(virsh.origin === 'flatpak' ? [...] : []), ..., `mvm runs virsh as: ${JSON.stringify(virsh.argv)}` ].join('\n'); }
/// ```
pub(crate) fn session_daemon_advice(tool: &VirshTool) -> String {
    let flatpak_start: &str =
        "  flatpak run --command=virtqemud org.virt_manager.virt-manager --verbose";
    let host_start: &str = "  virtqemud --verbose";
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from(
        "To see why libvirt's session daemon does not come up, start it by hand in the background, with its output sent to a file rather than a pipe:",
    ));
    match tool.origin {
        ToolOrigin::Flatpak => lines.push(String::from(flatpak_start)),
        ToolOrigin::Path => lines.push(String::from(host_start)),
        ToolOrigin::Environment => {
            lines.push(String::from(host_start));
            lines.push(String::from(
                "  or, for the virt-manager Flatpak: flatpak run --command=virtqemud org.virt_manager.virt-manager --verbose",
            ));
        }
    }
    lines.push(format!("mvm runs virsh as: {}", tool_json(tool)));
    return lines.join("\n");
}

/// The message for one failed virsh command.
/// What:
///     `pub(crate) fn command_failed_message` builds today's `CommandFailedError` message from the status,
///     rendered command line and trimmed standard error.
///     Its sibling is today's `CommandFailedError` constructor.
/// Why:
///     A listing failure prints these exact words under `mvm: `.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = `${exitCode === undefined ? 'Command was ended by a signal' : `Command exited with status ${exitCode}`}: ${commandLine}${stderr.trim() === '' ? '' : `\n${stderr.trim()}`}`;
/// ```
pub(crate) fn command_failed_message(
    tool: &VirshTool,
    args: &[String],
    answer: &ProgramAnswer,
) -> String {
    let command_line: String = render_command_line(tool.executable.as_str(), args);
    let mut message: String = match answer.status {
        Some(code) => format!("Command exited with status {code}: {command_line}"),
        None => format!("Command was ended by a signal: {command_line}"),
    };
    let stderr: &str = trim_javascript(answer.stderr.as_str());
    if !stderr.is_empty() {
        message.push('\n');
        message.push_str(stderr);
    }
    return message;
}

/// The message for a virsh call that ran past its deadline.
/// What:
///     `pub(crate) fn unresponsive_message` builds today's `LibvirtUnresponsiveError` message naming the seconds,
///     the stopped command line and the start advice.
///     Its sibling is today's `LibvirtUnresponsiveError` constructor.
/// Why:
///     A daemon that does not answer leaves virsh running until its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new LibvirtUnresponsiveError({ cause, seconds: Math.round(deadlineMs / 1000), virsh })
/// ```
pub(crate) fn unresponsive_message(
    tool: &VirshTool,
    args: &[String],
    deadline_ms: u64,
) -> String {
    let seconds: f64 = (deadline_ms as f64) / 1_000.0;
    let rounded: i64 = seconds.round() as i64;
    let command_line: String = render_command_line(tool.executable.as_str(), args);
    return format!(
        "virsh did not finish within {rounded} seconds and was stopped; libvirt's session daemon is missing or not answering.\nCommand did not finish within {deadline_ms} ms and was stopped: {command_line}\n{}",
        session_daemon_advice(tool),
    );
}
