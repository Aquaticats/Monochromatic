//! What:
//!     Builds the words and standard input of one PowerShell call on a Windows host.
//! Why:
//!     No remote shell may parse the script's quotes,
//!     and a long script rides standard input while the command line carries only a short bootstrap.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-powershell.ts: hostPowerShellCall
//! ```

/// Import the host caller type.
/// What:
///     `HostSsh` holds settings and warnings for this command line.
///     Its sibling is today's module-level settings.
/// Why:
///     The PowerShell call reads the configured command deadline from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { HostSsh } from './host_call.ts';
/// ```
use super::host_ssh_caller::HostSsh;
/// Import the script encodings and the host caller.
/// What:
///     `base64_encode` and `utf16le_bytes` encode the PowerShell command line,
///     and `HostSsh` carries the settings the call uses.
///     Their sibling is today's `Buffer.from(..., 'utf16le').toString('base64')`.
/// Why:
///     `-EncodedCommand` takes base64 UTF-16LE and the script on input takes base64 UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from.
/// ```
use super::settings::{
    base64_encode,
    utf16le_bytes,
};
/// Import the host caller and its command answer types.
/// What:
///     `HostSsh` holds settings and warnings,
/// `HostCommandAnswer` holds streams and status,
///     and `HostError` carries today's failure sentence.
///     Their sibling is today's `runHostPowerShell` and its errors.
/// Why:
///     This call hands its words and standard input to the shared host call flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './ssh-command-run.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_host_command_types::{
    HostCommandAnswer,
    HostError,
};
/// Import more names from the shared module.
use crate::starting_programs_and_ssh::ssh_to_a_host::host_call::run_on_host;

/// The bootstrap PowerShell handed on the command line when the real script travels on standard input,
/// copied from `STDIN_SCRIPT_BOOTSTRAP` in `package/mvm/cli/src/backend/hosts/host-powershell.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STDIN_SCRIPT_BOOTSTRAP = ['# mvm-stdin-script', '$mvmScript = ...', "& ([scriptblock]::Create($mvmScript + [char]10 + 'exit [int](-not $?)'))"].join('\n');
/// ```
const STDIN_SCRIPT_BOOTSTRAP: &str = "# mvm-stdin-script\n$mvmScript = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadLine()))\n& ([scriptblock]::Create($mvmScript + [char]10 + 'exit [int](-not $?)'))";

/// Build the words and standard input of one PowerShell call on a Windows host.
/// What:
///     `fn host_power_shell_call` encodes the script as UTF-16LE base64 for `-EncodedCommand`,
///     puts either the bootstrap or the script there,
///     and builds the base64 UTF-8 script text for standard input.
///     Its sibling is today's `hostPowerShellCall`.
/// Why:
///     No remote shell parses the script's quotes and a long script rides standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostPowerShellCall({ input, script }) { ... }
/// ```
fn host_power_shell_call(
    script: &str,
    input: Option<&str>,
) -> Result<(Vec<String>, String), HostError> {
    let input_line: Option<String> = match input {
        Some(text) => {
            if text.ends_with('\n') {
                Some(text[..text.len() - 1].to_owned())
            } else {
                Some(text.to_owned())
            }
        }
        None => Option::None,
    };
    if let Some(line) = input_line.as_ref()
        && line.contains('\n')
    {
        return Err(HostError {
            message: String::from(
                "a PowerShell script on a Windows host reads one line of standard input, and this input holds more",
            ),
        });
    }
    let carried: &str = if input.is_none() {
        STDIN_SCRIPT_BOOTSTRAP
    } else {
        script
    };
    let encoded: String = base64_encode(utf16le_bytes(carried).as_slice());
    let script_text: String = base64_encode(script.as_bytes());
    let stdin_text: String = match input_line {
        None => format!("{script_text}\n\n"),
        Some(line) => format!("{line}\n"),
    };
    let words: Vec<String> = vec![
        String::from("powershell"),
        String::from("-NoProfile"),
        String::from("-NonInteractive"),
        String::from("-EncodedCommand"),
        encoded,
    ];
    return Ok((words, stdin_text));
}

/// Run one PowerShell script on a Windows host with its output captured.
/// What:
///     `pub(crate) fn run_on_host_power_shell` builds the call and hands its words and standard input to `run_on_host`.
///     Its sibling is today's `runHostPowerShell`.
/// Why:
///     Notes,
///     states and clean-up all run PowerShell this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runHostPowerShell({ alias, deadlineMs, input, script }) { const { stdinText, words } = hostPowerShellCall({ input, script }); return await runOnHost({ alias, deadlineMs, input: stdinText, words }); }
/// ```
pub(crate) fn run_on_host_power_shell(
    host: &mut HostSsh,
    alias: &str,
    script: &str,
    input: Option<&str>,
    deadline_ms: u64,
) -> Result<HostCommandAnswer, HostError> {
    let (words, stdin_text) = host_power_shell_call(script, input)?;
    return run_on_host(
        host,
        alias,
        words.as_slice(),
        Some(stdin_text.as_str()),
        deadline_ms,
    );
}
