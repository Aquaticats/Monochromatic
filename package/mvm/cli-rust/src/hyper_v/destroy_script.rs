//! What:
//!     Builds the PowerShell that ends the machines one note names on a Windows host
//!     and reads what it printed.
//! Why:
//!     The destroy script ends machines only by the note's identifier and attempt folder,
//!     never by a name,
//!     and prints `GONE` only after checking that neither a machine nor the folder remains.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/destroy.ts: destroyMachineScript and parseDestroyOutcome
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's parser trims every output line and the whole output the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = line.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the deadline task removal script.
/// What:
///     `remove_deadline_task_script` unregisters a machine's deadline task.
///     Its sibling is today's `removeDeadlineTaskScript`.
/// Why:
///     The destroy script removes a ready machine's task along with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeDeadlineTaskScript } from './scheduled-task.ts';
/// ```
use crate::hyper_v::hyper_v_deadline_task_script::remove_deadline_task_script;
/// Import the PowerShell quoting helper shared by host commands.
/// What:
///     `power_shell_quote` doubles single quotes inside outer quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     The script embeds the attempt folder and identifier in PowerShell strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellSingleQuoted = (text) => `'${text.replaceAll("'", "''")}'`;
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::power_shell_quote;

/// PowerShell that ends every Hyper-V machine standing under one note's identifier
/// or in its attempt folder,
/// unregisters its deadline task,
/// removes the folder,
/// and prints `GONE` only after checking that neither a machine nor the folder remains.
/// What:
///     `pub(super) fn destroy_machine_script` builds today's script statement by statement.
///     Its sibling is today's `destroyMachineScript` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:57`.
/// Why:
///     The host ends only the machines this note names and proves nothing left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const destroyMachineScript = ({ folder, machineId }) => { ... return lines.join('\n'); };
/// ```
pub(super) fn destroy_machine_script(
    folder: &str,
    machine_id: Option<&str>,
) -> String {
    let quoted_folder: String = power_shell_quote(folder);
    let mut lines: Vec<String> = vec![
        String::from("$ErrorActionPreference = 'SilentlyContinue'"),
        String::from("$mvmMachines = @()"),
    ];
    if let Some(id_text) = machine_id {
        let quoted_id: String = power_shell_quote(id_text);
        lines.push(format!(
            "$mvmById = Get-VM -Id {quoted_id} -ErrorAction SilentlyContinue"
        ));
        lines.push(String::from(
            "if ($null -ne $mvmById) { $mvmMachines += $mvmById }",
        ));
    }
    lines.push(format!("$mvmFolder = {quoted_folder}"));
    lines.push(format!(
        "$mvmByFolder = @(Get-VM | Where-Object {{ ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + \"\\\", [StringComparison]::OrdinalIgnoreCase) }})"
    ));
    lines.push(String::from("$mvmMachines += $mvmByFolder"));
    lines.push(String::from("$mvmSeen = @{}"));
    lines.push(String::from("foreach ($mvmMachine in $mvmMachines) {"));
    lines.push(String::from("  $mvmKey = $mvmMachine.Id.ToString()"));
    lines.push(String::from(
        "  if ($mvmSeen.ContainsKey($mvmKey)) { continue }",
    ));
    lines.push(String::from("  $mvmSeen[$mvmKey] = $true"));
    // The disk goes with the machine, so it is switched off: a shutdown in good order would be waited for,
    //  which took 53 s for a Windows machine still in its first start, as destroy.ts:86 notes.
    lines.push(String::from(
        "  Stop-VM -VM $mvmMachine -Force -TurnOff -ErrorAction SilentlyContinue",
    ));
    lines.push(String::from(
        "  Remove-VM -VM $mvmMachine -Force -ErrorAction SilentlyContinue",
    ));
    lines.push(String::from("}"));
    if let Some(id_text) = machine_id {
        lines.push(remove_deadline_task_script(id_text));
    }
    lines.push(format!(
        "if (Test-Path -LiteralPath $mvmFolder) {{ Remove-Item -LiteralPath $mvmFolder -Recurse -Force -ErrorAction SilentlyContinue }}"
    ));
    lines.push(String::from("$mvmLeft = @()"));
    lines.push(String::from("foreach ($mvmKey in $mvmSeen.Keys) {"));
    lines.push(String::from(
        "  if ($null -ne (Get-VM -Id $mvmKey -ErrorAction SilentlyContinue)) { $mvmLeft += (\"machine \" + $mvmKey) }",
    ));
    lines.push(String::from("}"));
    lines.push(String::from(
        "if (Test-Path -LiteralPath $mvmFolder) { $mvmLeft += (\"folder \" + $mvmFolder) }",
    ));
    lines.push(String::from(
        "if ($mvmLeft.Count -eq 0) { Write-Output 'GONE' } else { Write-Output (\"LEFT \" + ($mvmLeft -join \"; \")) }",
    ));
    return lines.join("\n");
}

/// Parse what the destroy script printed.
/// What:
///     `pub(super) fn parse_destroy_outcome` answers nothing for `GONE`,
///     the text after `LEFT ` when it printed that,
///     or today's no-result sentence.
///     Its sibling is today's `parseDestroyOutcome` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:126`.
/// Why:
///     Only an answer of `GONE` lets the caller remove the note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDestroyOutcome(stdout) { for (const line of stdout.split('\n')) { ... } return `the destroy script printed no result: ${stdout.trim()}`; }
/// ```
pub(super) fn parse_destroy_outcome(stdout: &str) -> Option<String> {
    for line in stdout.split('\n') {
        let trimmed: &str = trim_javascript(line);
        if trimmed == "GONE" {
            return Option::None;
        }
        if let Some(rest) = trimmed.strip_prefix("LEFT ") {
            return Some(trim_javascript(rest).to_owned());
        }
    }
    return Some(format!(
        "the destroy script printed no result: {}",
        trim_javascript(stdout)
    ));
}
