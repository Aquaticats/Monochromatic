//! What:
//!     Writes the PowerShell that ends a cut-off create's maker task and process,
//!     lists the task identity files one machine folder holds and removes its attempt folder.
//! Why:
//!     These scripts keep today's marker payloads and words,
//!     and the destroy's end module reads only their answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/sandbox-maker-scripts.ts and sandbox-task-stopping.ts
//! ```

/// Import the JSON value builder for the stand-in request payloads.
/// What:
///     `Value` and `Map` build one JSON object without a struct.
///     Their sibling is a typed struct deriving `Serialize`.
/// Why:
///     The marker lines carry today's request payloads as base64 JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const payload = Buffer.from(JSON.stringify({ folder, taskName })).toString('base64');
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import the shared host path and quoting helpers.
/// What:
///     `host_folder_child_path` joins a child path with the host's separator
///     and `power_shell_quote` quotes one PowerShell literal.
///     Their sibling is today's `hostPathJoin` and `powerShellSingleQuoted`.
/// Why:
///     The scripts embed host paths with today's joins and quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostPathJoin, powerShellSingleQuoted } from './power-shell.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    host_folder_child_path,
    power_shell_quote,
};

/// Import the base64 encoder for the marker payloads.
/// What:
///     `base64_encode` encodes bytes as base64 text.
///     Its sibling is Node's `Buffer.toString('base64')`.
/// Why:
///     The stand-in connection models each script from its base64 payload line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(text, 'utf8').toString('base64').
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::base64_encode;

/// File inside an attempt folder holding the maker task's process number and start time,
/// copied from `MAKER_FILE` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAKER_FILE = 'maker.json';
/// ```
pub(super) const MAKER_FILE: &str = "maker.json";

/// Marker line carrying clean-up's maker-ending request payload,
/// copied from `SANDBOX_END_MAKER_MARKER` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:51`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_END_MAKER_MARKER = '# mvm-sandbox-end-maker ';
/// ```
const SANDBOX_END_MAKER_MARKER: &str = "# mvm-sandbox-end-maker ";

/// Marker line carrying clean-up's folder removal request payload,
/// copied from `SANDBOX_REMOVE_FOLDER_MARKER` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:56`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_REMOVE_FOLDER_MARKER = '# mvm-sandbox-remove-folder ';
/// ```
const SANDBOX_REMOVE_FOLDER_MARKER: &str = "# mvm-sandbox-remove-folder ";

/// Marker line carrying the list of task identity files in one machine folder,
/// copied from `SANDBOX_LIST_TASKS_MARKER` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:46`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_LIST_TASKS_MARKER = '# mvm-sandbox-list-tasks ';
/// ```
const SANDBOX_LIST_TASKS_MARKER: &str = "# mvm-sandbox-list-tasks ";

/// Longest clean-up waits for the maker task's process to end,
/// in milliseconds,
/// copied from `MAKER_WAIT_MS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-maker-scripts.ts:21`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAKER_WAIT_MS = 10_000;
/// ```
const MAKER_WAIT_MS: u64 = 10_000;

/// Build one base64 stand-in request payload from named folder and task words.
/// What:
///     `fn request_payload` serializes the fields in the order it is given them as today's base64 JSON line.
///     Its sibling is today's per-script `Buffer.from(JSON.stringify(...))` payloads.
/// Why:
///     Every marker line carries the same shape the stand-in connection reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const payload = Buffer.from(JSON.stringify({ folder, taskName })).toString('base64');
/// ```
fn request_payload(fields: &[(&str, &str)]) -> String {
    let mut object: Map<String, Value> = Map::new();
    for (name, value) in fields {
        object.insert((*name).to_owned(), Value::from(*value));
    }
    let text: String = serde_json::to_string(&Value::Object(object)).unwrap_or_default();
    return base64_encode(text.as_bytes());
}

/// PowerShell that stops and unregisters the attempt's task,
/// then ends the maker process.
/// What:
///     `pub(super) fn end_maker_script` writes today's stop,
/// unregister and maker wait loop.
///     Its sibling is today's `endMakerScript`.
/// Why:
///     A cut-off create's maker must be gone before its folder's tasks are ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endMakerScript({ folder, taskName }) { ... }
/// ```
pub(super) fn end_maker_script(
    folder: &str,
    task_name: &str,
) -> String {
    let name: String = power_shell_quote(task_name);
    let maker_file: String = power_shell_quote(host_folder_child_path(MAKER_FILE, folder).as_str());
    let payload: String = request_payload(&[("folder", folder), ("taskName", task_name)]);
    let wait_ms: u64 = MAKER_WAIT_MS;
    return [
        format!("{SANDBOX_END_MAKER_MARKER}{payload}"),
        String::from("$ProgressPreference = 'SilentlyContinue'"),
        format!("Stop-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue"),
        format!("Unregister-ScheduledTask -TaskName {name} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null"),
        format!("$mvmMakerFile = {maker_file}"),
        String::from("if (Test-Path -LiteralPath $mvmMakerFile) {"),
        String::from("  $mvmMaker = Get-Content -LiteralPath $mvmMakerFile -Raw | ConvertFrom-Json"),
        format!("  $mvmDeadline = (Get-Date).AddMilliseconds({wait_ms})"),
        String::from("  while ($true) {"),
        String::from("    $mvmProcess = Get-Process -Id $mvmMaker.pid -ErrorAction SilentlyContinue"),
        String::from("    if ($null -eq $mvmProcess) { break }"),
        String::from("    $mvmStart = $mvmProcess.StartTime.ToUniversalTime().ToString('o')"),
        String::from("    if ($mvmStart -ne $mvmMaker.startTime) { break }"),
        String::from("    Stop-Process -Id $mvmMaker.pid -Force -ErrorAction SilentlyContinue"),
        String::from("    if ((Get-Date) -ge $mvmDeadline) { Write-Output 'MAKER_LEFT'; exit 0 }"),
        String::from("    Start-Sleep -Milliseconds 200"),
        String::from("  }"),
        String::from("}"),
        String::from("Write-Output 'MAKER_GONE'"),
    ]
    .join("\n");
}

/// PowerShell that removes one attempt folder and reports whether it is gone.
/// What:
///     `pub(super) fn remove_folder_script` writes today's guarded removal and `FOLDER_GONE` or `FOLDER_LEFT` answer.
///     Its sibling is today's `removeFolderScript`.
/// Why:
///     The folder goes only after the sandbox it held is proved gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeFolderScript(folder) { ... }
/// ```
pub(super) fn remove_folder_script(folder: &str) -> String {
    let quoted: String = power_shell_quote(folder);
    let payload: String = request_payload(&[("folder", folder)]);
    return [
        format!("{SANDBOX_REMOVE_FOLDER_MARKER}{payload}"),
        String::from("$ProgressPreference = 'SilentlyContinue'"),
        format!("if (Test-Path -LiteralPath {quoted}) {{ Remove-Item -LiteralPath {quoted} -Recurse -Force -ErrorAction SilentlyContinue }}"),
        format!("if (Test-Path -LiteralPath {quoted}) {{ Write-Output 'FOLDER_LEFT' }} else {{ Write-Output 'FOLDER_GONE' }}"),
    ]
    .join("\n");
}

/// PowerShell that lists one folder's task identity files,
/// one path per line.
/// What:
///     `pub(super) fn list_task_identities_script` writes today's guarded `task-*.json` listing.
///     Its sibling is today's `listTaskIdentitiesScript`.
/// Why:
///     Every task in the attempt folder is ended before its files are removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listTaskIdentitiesScript(folder) { ... }
/// ```
pub(super) fn list_task_identities_script(folder: &str) -> String {
    let quoted: String = power_shell_quote(folder);
    let payload: String = request_payload(&[("folder", folder)]);
    return [
        format!("{SANDBOX_LIST_TASKS_MARKER}{payload}"),
        format!("if (Test-Path -LiteralPath {quoted}) {{ Get-ChildItem -LiteralPath {quoted} -Filter 'task-*.json' -File -ErrorAction SilentlyContinue | ForEach-Object {{ $_.FullName }} }}"),
    ]
    .join("\n");
}
