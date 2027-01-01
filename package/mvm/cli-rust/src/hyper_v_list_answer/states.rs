//! What:
//!     Builds the one Hyper-V state question from a host's notes,
//!     parses its `STATE` lines and maps Hyper-V words to today's three states.
//! Why:
//!     One PowerShell call asks the real state of every noted machine by identifier or attempt folder,
//!     never by name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/operations.ts: machineStatesScript, parseMachineStates, hyperVMachineStates
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's parser trims every line and state word the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = line.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the host caller and its PowerShell call.
/// What:
///     `HostSsh` holds settings and warnings,
///     and `run_on_host_power_shell` sends the state script over standard input.
///     Their sibling is today's `runHostPowerShell`.
/// Why:
///     The state script can exceed a Windows command line and rides standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostPowerShell } from '../hosts/host-powershell.ts';
/// ```
use crate::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    run_on_host_power_shell,
};

/// Import the note type and its states.
/// What:
///     `HostNote` holds the attempt,
/// folder and machine identifier,
/// and `NoteState` tells ready from making.
///     Their sibling is today's `HostNote`.
/// Why:
///     Ready notes are asked by identifier and making notes by folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostNote } from './host-note-json.ts';
/// ```
use super::note_json::{
    HostNote,
    NoteState,
};

/// Import the PowerShell string quoting helper.
/// What:
///     `power_shell_quote` doubles single quotes inside outer quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     Attempt identifiers and machine identifiers are embedded in the script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellSingleQuoted = (text) => `'${text.replaceAll("'", "''")}'`;
/// ```
use super::host_files::power_shell_quote;

/// One machine's state answer matched to its note's attempt.
/// What:
///     `StateAnswer` holds the attempt identifier and one of `ended`,
/// `running` or `stopped`.
///     Its sibling is today's `HostMachineStateAnswer`.
/// Why:
///     The listing prints the answer for a note by its attempt and clears ended ready notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostMachineStateAnswer = { attempt: string; state: 'running' | 'stopped' | 'ended' };
/// ```
pub(super) struct StateAnswer {
    /// Attempt identifier the answer belongs to.
    pub(super) attempt: String,
    /// State word today's backend reports.
    pub(super) state: String,
}

/// Build the PowerShell that asks every noted machine's state.
/// What:
///     `fn machine_states_script(notes: &[HostNote]) -> String` writes ready lookups by identifier and making lookups by attempt folder,
///     each printing `STATE <attempt> <state>`.
///     Its sibling is today's `machineStatesScript`.
/// Why:
///     One host call asks every machine and nothing is found by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineStatesScript({ notes }) { ... }
/// ```
fn machine_states_script(notes: &[HostNote]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for note in notes {
        let quoted_attempt: String = power_shell_quote(note.attempt.as_str());
        if note.state == NoteState::Ready {
            let quoted_id: String = power_shell_quote(note.machine_id.as_deref().unwrap_or(""));
            lines.push(format!(
                "$mvmVm = Get-VM -Id {quoted_id} -ErrorAction SilentlyContinue"
            ));
            lines.push(format!(
                "if ($null -eq $mvmVm) {{ Write-Output (\"STATE \" + {quoted_attempt} + \" ended\") }} else {{ Write-Output (\"STATE \" + {quoted_attempt} + \" \" + $mvmVm.State) }}"
            ));
            continue;
        }
        let quoted_folder: String = power_shell_quote(note.folder.as_str());
        lines.push(format!(
            "$mvmVm = @(Get-VM | Where-Object {{ ($_.Path -eq {quoted_folder}) -or $_.Path.StartsWith({quoted_folder} + \"\\\", [StringComparison]::OrdinalIgnoreCase) }} | Select-Object -First 1)"
        ));
        lines.push(format!(
            "if ($mvmVm.Count -eq 0) {{ Write-Output (\"STATE \" + {quoted_attempt} + \" ended\") }} else {{ Write-Output (\"STATE \" + {quoted_attempt} + \" \" + $mvmVm[0].State) }}"
        ));
    }
    return lines.join("\n");
}

/// Parse the state script's answer.
/// What:
///     `fn parse_machine_states(stdout: &str) -> Vec<StateAnswer>` reads lines starting `STATE `,
///     trims the attempt and state word and maps `ended` and `running` lower-case while all else is `stopped`.
///     Its sibling is today's `parseMachineStates`.
/// Why:
///     Only the three words matter to the listing and clean-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMachineStates(stdout) { ... }
/// ```
fn parse_machine_states(stdout: &str) -> Vec<StateAnswer> {
    let mut answers: Vec<StateAnswer> = Vec::new();
    for line in stdout.split('\n') {
        let trimmed: String = trim_javascript(line).to_owned();
        if !trimmed.starts_with("STATE ") {
            continue;
        }
        let rest: String = trim_javascript(&trimmed["STATE ".len()..]).to_owned();
        let Some(gap) = rest.find(' ') else {
            continue;
        };
        let attempt: String = rest[..gap].to_owned();
        let raw: String = trim_javascript(&rest[gap + 1..]).to_owned();
        let lower: String = raw.to_lowercase();
        let state: String = if lower == "ended" {
            String::from("ended")
        } else if lower == "running" {
            String::from("running")
        } else {
            String::from("stopped")
        };
        answers.push(StateAnswer {
            attempt,
            state,
        });
    }
    return answers;
}

/// Ask the real state of every machine the notes name.
/// What:
///     `pub(super) fn ask_machine_states` answers no state for no notes,
///     sends the script with today's command deadline,
///     refuses a nonzero status with today's sentence and parses a successful answer.
///     Its sibling is today's `hyperVMachineStates`.
/// Why:
///     The listing prints these states and clears ended ready notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function hyperVMachineStates({ alias, notes }) { if (notes.length === 0) return []; const answer = await runHostPowerShell({ alias, script: machineStatesScript({ notes }) }); ... }
/// ```
pub(super) fn ask_machine_states(
    host: &mut HostSsh,
    alias: &str,
    notes: &[HostNote],
) -> Result<Vec<StateAnswer>, String> {
    if notes.is_empty() {
        return Ok(Vec::new());
    }
    let script: String = machine_states_script(notes);
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host_power_shell(host, alias, script.as_str(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    if answer.status != 0 {
        let stderr_trimmed: String = trim_javascript(answer.stderr.as_str()).to_owned();
        return Err(format!(
            "asking the state of the machines on host {alias} failed with status {}: {stderr_trimmed}",
            answer.status
        ));
    }
    return Ok(parse_machine_states(answer.stdout.as_str()));
}
