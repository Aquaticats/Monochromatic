//! What:
//!     Cleans up a ready note whose machine the host no longer lists,
//!     and removes the note only after clean-up proves nothing of the attempt remains.
//! Why:
//!     Hyper-V's create goes on after a cut-off client,
//!     so clean-up waits for the maker process and for two quiet looks before removing its folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/cut-off-create.ts, maker-identity.ts and scheduled-task.ts
//! ```

/// Import the map that keys state answers by attempt identifier.
/// What:
///     `HashMap` looks up one attempt's state in constant expected time.
///     Its sibling `Vec` would scan each note's answer.
/// Why:
///     Each ready note is checked against its state answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const states = new Map(answers.map((answer) => [answer.attempt, answer.state]));
/// ```
use std::collections::HashMap;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's clean-up parses output lines and trims stderr the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the PowerShell quoting helper.
/// What:
///     `power_shell_quote` doubles single quotes inside outer quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     Folder and machine identifiers are embedded in the clean-up scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellSingleQuoted = (text) => `'${text.replaceAll("'", "''")}'`;
/// ```
use crate::notes_on_a_host::{
    HostOs,
    power_shell_quote,
    remove_host_file,
};

/// Import the host caller,
/// its PowerShell call and its answer type.
/// What:
///     `HostSsh` holds settings and warnings,
///     `run_on_host_power_shell` sends the clean-up script and `HostCommandAnswer` holds its streams.
///     Their sibling is today's `runHostPowerShell`.
/// Why:
///     Clean-up is one long PowerShell script with a two-minute deadline.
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

/// Import the state answer type and state lookup.
/// What:
///     `StateAnswer` holds one attempt's state.
///     Its sibling is today's `HostMachineStateAnswer`.
/// Why:
///     A ready note is cleared only when its state is `ended`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { HostMachineStateAnswer } from '../hosts/host-machine.ts';
/// ```
use crate::notes_on_a_host::StateAnswer;
/// Import the note type and its state.
/// What:
///     `HostNote` holds the folder and machine identifier,
/// and `NoteState` tells ready from making.
///     Their sibling is today's `HostNote`.
/// Why:
///     Clean-up names the machine identifier only for a ready note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostNote } from './host-note-json.ts';
/// ```
use crate::notes_on_a_host::{
    HostNote,
    NoteState,
};

/// Milliseconds clean-up waits for the maker process to end by default,
/// copied from `DEFAULT_MAKER_WAIT_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/cut-off-create.ts:35`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_MAKER_WAIT_MILLISECONDS = 30_000;
/// ```
const DEFAULT_MAKER_WAIT_MILLISECONDS: u64 = 30_000;

/// Milliseconds between two quiet looks for a machine by default,
/// copied from `DEFAULT_SETTLE_MILLISECONDS` in `package/mvm/cli/src/backend/hyper-v/cut-off-create.ts:49`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_SETTLE_MILLISECONDS = 2_000;
/// ```
const DEFAULT_SETTLE_MILLISECONDS: u64 = 2_000;

/// Quiet looks allowed by the whole clean-up loop,
/// copied from `SETTLE_GAP_ALLOWANCE` in `package/mvm/cli/src/backend/hyper-v/cut-off-create.ts:41`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLE_GAP_ALLOWANCE = 4;
/// ```
const SETTLE_GAP_ALLOWANCE: u64 = 4;

/// Deadline clean-up's PowerShell call gets,
/// from `deadlineMs: 120_000` in `package/mvm/cli/src/backend/hyper-v/operations.ts:401`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLEANUP_DEADLINE_MS = 120_000;
/// ```
const CLEANUP_DEADLINE_MS: u64 = 120_000;

/// Path of the maker identity file inside an attempt folder.
/// What:
///     `fn maker_identity_path(folder: &str) -> String` joins `maker.json` with a backslash.
///     Its sibling is today's `makerIdentityPath`.
/// Why:
///     Clean-up reads the maker's process number and start time there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makerIdentityPath = (folder) => `${folder}\\maker.json`;
/// ```
fn maker_identity_path(folder: &str) -> String {
    return format!("{folder}\\maker.json");
}

/// PowerShell that ends the maker process named by the identity file or waits until it is gone.
/// What:
///     `fn end_maker_process_script(folder: &str, wait_ms: u64) -> String` prints `MAKER_GONE` or `MAKER_LEFT`.
///     Its sibling is today's `endMakerProcessScript`.
/// Why:
///     The maker may still create a machine after the client went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endMakerProcessScript({ folder, waitMilliseconds }) { ... }
/// ```
fn end_maker_process_script(
    folder: &str,
    wait_ms: u64,
) -> String {
    let quoted_file: String = power_shell_quote(maker_identity_path(folder).as_str());
    return [
        format!(
            "if (!(Test-Path -LiteralPath {quoted_file})) {{ Write-Output 'MAKER_GONE'; exit 0 }}"
        ),
        format!("$mvmMaker = Get-Content -LiteralPath {quoted_file} -Raw | ConvertFrom-Json"),
        format!("$mvmDeadline = (Get-Date).AddMilliseconds({wait_ms})"),
        String::from("while ($true) {"),
        String::from("  $mvmProcess = Get-Process -Id $mvmMaker.pid -ErrorAction SilentlyContinue"),
        String::from("  if ($null -eq $mvmProcess) { break }"),
        String::from("  $mvmStart = $mvmProcess.StartTime.ToUniversalTime().ToString('o')"),
        String::from("  if ($mvmStart -ne $mvmMaker.startTime) { break }"),
        String::from("  Stop-Process -Id $mvmMaker.pid -Force -ErrorAction SilentlyContinue"),
        String::from("  if ((Get-Date) -ge $mvmDeadline) { Write-Output 'MAKER_LEFT'; exit 0 }"),
        String::from("  Start-Sleep -Milliseconds 200"),
        String::from("}"),
        String::from("Write-Output 'MAKER_GONE'"),
    ]
    .join("\n");
}

/// PowerShell that removes one machine's deadline task.
/// What:
///     `fn remove_deadline_task_script(machine_id: &str) -> String` unregisters `mvm-deadline-<id>` quietly.
///     Its sibling is today's `removeDeadlineTaskScript`.
/// Why:
///     Ending a machine takes its scheduled deadline task along.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removeDeadlineTaskScript = ({ machineId }) => `Unregister-ScheduledTask -TaskName 'mvm-deadline-${machineId}' ...`;
/// ```
fn remove_deadline_task_script(machine_id: &str) -> String {
    let task_name: String = power_shell_quote(format!("mvm-deadline-{machine_id}").as_str());
    return format!(
        "Unregister-ScheduledTask -TaskName {task_name} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null"
    );
}

/// PowerShell that ends what a cut-off create left and removes its folder.
/// What:
///     `fn clean_up_script(folder: &str, machine_id: Option<&str>) -> String` runs the maker end,
///     looks for machines in the folder and by identifier until two quiet looks,
///     ends each machine and removes the folder.
///     Its sibling is today's `cutOffCreateCleanUpScript`.
/// Why:
///     Nothing may be looked for before the maker ended,
///     and a late machine is still found by two quiet looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cutOffCreateCleanUpScript({ folder, machineId }) { ... }
/// ```
fn clean_up_script(
    folder: &str,
    machine_id: Option<&str>,
) -> String {
    let quoted_folder: String = power_shell_quote(folder);
    let wait_ms: u64 = DEFAULT_MAKER_WAIT_MILLISECONDS;
    let settle_ms: u64 = DEFAULT_SETTLE_MILLISECONDS;
    let mut lines: Vec<String> = Vec::new();
    lines.push(end_maker_process_script(folder, wait_ms));
    lines.push(String::from("$mvmQuiet = $false"));
    lines.push(format!(
        "$mvmDeadline = (Get-Date).AddMilliseconds({})",
        wait_ms + (settle_ms * SETTLE_GAP_ALLOWANCE)
    ));
    lines.push(String::from("while ((Get-Date) -lt $mvmDeadline) {"));
    lines.push(String::from("  $mvmRound = @()"));
    lines.push(format!(
        "  $mvmRound += Get-VM | Where-Object {{ ($_.Path -eq {quoted_folder}) -or $_.Path.StartsWith({quoted_folder} + \"\\\", [StringComparison]::OrdinalIgnoreCase) }}"
    ));
    if let Some(id_text) = machine_id {
        let quoted_id: String = power_shell_quote(id_text);
        lines.push(format!(
            "  $mvmRound += Get-VM | Where-Object {{ $_.Id.ToString() -eq {quoted_id} }}"
        ));
    }
    lines.push(String::from(
        "  $mvmRound = @($mvmRound | Sort-Object Id -Unique)",
    ));
    lines.push(String::from("  if ($mvmRound.Count -eq 0) {"));
    lines.push(String::from("    if ($mvmQuiet) { break }"));
    lines.push(String::from("    $mvmQuiet = $true"));
    lines.push(String::from("  } else {"));
    lines.push(String::from("    $mvmQuiet = $false"));
    lines.push(String::from("    foreach ($mvmMachine in $mvmRound) {"));
    lines.push(String::from(
        "      $mvmFoundId = $mvmMachine.Id.ToString()",
    ));
    lines.push(String::from(
        "      Stop-VM -VM $mvmMachine -Force -TurnOff -ErrorAction SilentlyContinue",
    ));
    lines.push(String::from(
        "      Remove-VM -VM $mvmMachine -Force -ErrorAction SilentlyContinue",
    ));
    lines.push(String::from(
        "      if ($null -ne (Get-VM -Id $mvmFoundId -ErrorAction SilentlyContinue)) { Write-Output (\"MACHINE \" + $mvmFoundId) }",
    ));
    if let Some(id_text) = machine_id {
        lines.push(format!("      {}", remove_deadline_task_script(id_text)));
    }
    lines.push(String::from("    }"));
    lines.push(String::from("  }"));
    lines.push(format!("  Start-Sleep -Milliseconds {settle_ms}"));
    lines.push(String::from("}"));
    lines.push(format!(
        "if (Test-Path -LiteralPath {quoted_folder}) {{ Remove-Item -LiteralPath {quoted_folder} -Recurse -Force -ErrorAction SilentlyContinue }}"
    ));
    lines.push(format!(
        "if (Test-Path -LiteralPath {quoted_folder}) {{ Write-Output 'FOLDER_LEFT' }} else {{ Write-Output 'FOLDER_GONE' }}"
    ));
    return lines.join("\n");
}

/// What one clean-up answer proved.
/// What:
///     `CleanUpOutcome` holds whether the maker is gone and the machine identifiers still standing.
///     Its sibling is today's `CutOffCreateOutcome`.
/// Why:
///     The note is removed only when the maker is gone and no machine stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CutOffCreateOutcome = { makerGone: boolean; machines: string[] };
/// ```
struct CleanUpOutcome {
    /// Whether the maker process was proved gone.
    maker_gone: bool,
    /// Machine identifiers clean-up still found.
    machines: Vec<String>,
}

/// Whether one clean-up answer line is the maker-gone marker.
/// What:
///     `fn is_maker_gone_line(line: &String) -> bool` answers whether the line says `MAKER_GONE`.
/// Why:
///     Only that word proves the maker process ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMakerGoneLine = (line: string) => line === 'MAKER_GONE';
/// ```
fn is_maker_gone_line(line: &String) -> bool {
    return line == "MAKER_GONE";
}

/// Parse what the clean-up script printed.
/// What:
///     `fn parse_clean_up_outcome(stdout: &str) -> CleanUpOutcome` reads trimmed non-empty lines for `MAKER_GONE`,
///     `MACHINE <id>` and `FOLDER_GONE`.
///     Its sibling is today's `parseCutOffCreateOutcome`.
/// Why:
///     Only proof that the maker and every machine are gone clears the note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCutOffCreateOutcome(stdout) { ... }
/// ```
fn parse_clean_up_outcome(stdout: &str) -> CleanUpOutcome {
    let mut lines: Vec<String> = Vec::new();
    for line in stdout.split('\n') {
        let trimmed: String = trim_javascript(line).to_owned();
        if !trimmed.is_empty() {
            lines.push(trimmed);
        }
    }
    let maker_gone: bool = lines.iter().any(is_maker_gone_line);
    let mut machines: Vec<String> = Vec::new();
    for line in lines.iter() {
        if line.starts_with("MACHINE ") {
            let id_text: String = trim_javascript(&line["MACHINE ".len()..]).to_owned();
            machines.push(id_text);
        }
    }
    return CleanUpOutcome {
        maker_gone,
        machines,
    };
}

/// End what a ready note names on the host and prove nothing remains.
/// What:
///     `fn end_hyper_v_machine` runs today's clean-up script with its two-minute deadline,
///     refuses a failed command and answers whether the maker and every machine are gone.
///     Its sibling is today's `endHyperVMachine`.
/// Why:
///     A ready note whose machine is gone is cleaned up before its note is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endHyperVMachine({ alias, note }) { ... }
/// ```
fn end_hyper_v_machine(
    host: &mut HostSsh,
    alias: &str,
    note: &HostNote,
) -> Result<bool, String> {
    let machine_id: Option<&str> = if note.state == NoteState::Ready {
        note.machine_id.as_deref()
    } else {
        Option::None
    };
    let script: String = clean_up_script(note.folder.as_str(), machine_id);
    let answer: HostCommandAnswer = match run_on_host_power_shell(
        host,
        alias,
        script.as_str(),
        Option::None,
        CLEANUP_DEADLINE_MS,
    ) {
        Ok(finished) => finished,
        Err(error) => return Err(error.message),
    };
    if answer.status != 0 {
        let stderr_trimmed: String = trim_javascript(answer.stderr.as_str()).to_owned();
        return Err(format!(
            "clean-up on host {alias} failed with status {}: {stderr_trimmed}",
            answer.status
        ));
    }
    let outcome: CleanUpOutcome = parse_clean_up_outcome(answer.stdout.as_str());
    return Ok(outcome.maker_gone && outcome.machines.is_empty());
}

/// Clear ready notes whose machine the host no longer lists.
/// What:
///     `pub(super) fn clear_gone_notes` cleans each ended ready note and removes its note only when clean-up proved it gone.
///     Its sibling is today's `clearGoneNotes`.
/// Why:
///     A row for an ended machine shows only when clean-up could not prove it gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function clearGoneNotes({ entry, notes, states }) { ... }
/// ```
pub(super) fn clear_gone_notes(
    host: &mut HostSsh,
    alias: &str,
    notes: &[HostNote],
    states: &[StateAnswer],
) -> Result<Vec<HostNote>, String> {
    let mut by_attempt: HashMap<String, String> = HashMap::new();
    for answer in states {
        by_attempt.insert(answer.attempt.clone(), answer.state.clone());
    }
    let mut removed: Vec<String> = Vec::new();
    for note in notes {
        if note.state != NoteState::Ready {
            continue;
        }
        if by_attempt.get(note.attempt.as_str()).map(String::as_str) != Some("ended") {
            continue;
        }
        let gone: bool = end_hyper_v_machine(host, alias, note)?;
        if !gone {
            continue;
        }
        let path: String = note_path_for_remove(note.attempt.as_str());
        remove_host_file(host, alias, HostOs::Windows, path.as_str())?;
        removed.push(note.attempt.clone());
    }
    let mut kept: Vec<HostNote> = Vec::new();
    for note in notes {
        if !removed.contains(&note.attempt) {
            kept.push(note.clone());
        }
    }
    return Ok(kept);
}

/// Path of one note file to remove after clean-up proved its machine gone.
/// What:
///     `fn note_path_for_remove(attempt: &str) -> String` joins the attempt's file onto today's notes folder.
///     Its sibling is today's `hostNotePath`.
/// Why:
///     Only the ended attempt's own file is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hostNotePath({ attempt, os: 'windows' });
/// ```
fn note_path_for_remove(attempt: &str) -> String {
    let root: String = crate::notes_on_a_host::host_root_folder(HostOs::Windows);
    let folder: String = crate::notes_on_a_host::notes_folder_path(root.as_str());
    return crate::notes_on_a_host::note_path(folder.as_str(), attempt);
}
