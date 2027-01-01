//! What:
//!     Runs one Windows Sandbox `wsb list --raw` task in the signed-in session of the Windows host,
//!     reads its streams and exit status back,
//!     and stops a failed task's process.
//! Why:
//!     The listing asks the host once which sandboxes are open through the same temporary scheduled task today's program makes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/sandbox-task.ts, sandbox-operation.ts, sandbox-task-answer-script.ts, sandbox-task-stopping.ts and power-shell.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims a failed task's standard error the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = answer.stderr.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the note JSON builder for the stand-in request payload.
/// What:
///     `Value` and `Map` build one JSON object without a struct.
///     Their sibling is a typed struct deriving `Serialize`.
/// Why:
///     The marker line carries today's request payload as base64 JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const payload = Buffer.from(JSON.stringify({ folder, operation, paths, scriptPath, taskName, winapp })).toString('base64');
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import the shared host file and PowerShell helpers.
/// What:
///     `host_folder_child_path` joins a child path with the host's separator,
///     `power_shell_quote` quotes one PowerShell literal,
/// `remove_host_file` removes one file and `HostCommandAnswer` holds a call's streams and status.
///     Their sibling is today's `power-shell.ts` and `host-files.ts`.
/// Why:
///     The task's files and scripts keep today's paths,
/// quotes and failure sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostPathJoin, powerShellSingleQuoted } from './power-shell.ts';
/// ```
use crate::notes_on_a_host::{
    host_folder_child_path,
    power_shell_quote,
    remove_host_file,
};

/// Import the host caller and its PowerShell call builder.
/// What:
///     `HostSsh` holds settings and warnings and `run_on_host_power_shell` sends a script over standard input.
///     Their sibling is today's `runHostPowerShell`.
/// Why:
///     Every sandbox host call runs a PowerShell script with today's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostPowerShell } from '../hosts/host-powershell.ts';
/// ```
use crate::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    base64_decode_lenient,
    base64_encode,
    run_on_host_power_shell,
    unique_token,
};

/// Marker line carrying the base64 JSON payload of a sandbox host script,
/// copied from `SANDBOX_REQUEST_MARKER` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:36`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_REQUEST_MARKER = '# mvm-sandbox-request ';
/// ```
const SANDBOX_REQUEST_MARKER: &str = "# mvm-sandbox-request ";

/// Marker line carrying a sandbox task stop request,
/// copied from `SANDBOX_STOP_TASK_MARKER` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:41`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_STOP_TASK_MARKER = '# mvm-sandbox-stop-task';
/// ```
const SANDBOX_STOP_TASK_MARKER: &str = "# mvm-sandbox-stop-task";

/// File inside an attempt folder naming the sandbox this create chose,
/// copied from `SANDBOX_ID_FILE` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_ID_FILE = 'sandbox-id';
/// ```
const SANDBOX_ID_FILE: &str = "sandbox-id";

/// Prefix every temporary scheduled task mvm makes for a sandbox carries,
/// copied from `SANDBOX_TASK_NAME_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_TASK_NAME_PREFIX = 'mvm-sbx-';
/// ```
const SANDBOX_TASK_NAME_PREFIX: &str = "mvm-sbx-";

/// Longest one sandbox task waits for its program,
/// copied from `SANDBOX_TASK_WAIT_MS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task.ts:44`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_TASK_WAIT_MS = 120_000;
/// ```
const SANDBOX_TASK_WAIT_MS: u64 = 120_000;

/// Extra time the host call gets for registration and reading files back,
/// copied from `TASK_CALL_EXTRA_MS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-stopping.ts:24`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_CALL_EXTRA_MS = 30_000;
/// ```
const TASK_CALL_EXTRA_MS: u64 = 30_000;

/// Prefix of the host answer line carrying a finished task's exit status,
/// copied from `TASK_STATUS_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:22`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_STATUS_PREFIX = 'MVM_SBX_STATUS ';
/// ```
const TASK_STATUS_PREFIX: &str = "MVM_SBX_STATUS ";

/// Prefix of the host answer line carrying a finished task's standard output as base64,
/// copied from `TASK_STDOUT_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_STDOUT_PREFIX = 'MVM_SBX_STDOUT ';
/// ```
const TASK_STDOUT_PREFIX: &str = "MVM_SBX_STDOUT ";

/// Prefix of the host answer line carrying a finished task's standard error as base64,
/// copied from `TASK_STDERR_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_STDERR_PREFIX = 'MVM_SBX_STDERR ';
/// ```
const TASK_STDERR_PREFIX: &str = "MVM_SBX_STDERR ";

/// Looks at a status file that stands and says nothing yet,
/// copied from `STATUS_LOOKS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:39`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_LOOKS = 50;
/// ```
const STATUS_LOOKS: u64 = 50;

/// Milliseconds between two of those looks,
/// copied from `STATUS_LOOK_PAUSE_MS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:44`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_LOOK_PAUSE_MS = 100;
/// ```
const STATUS_LOOK_PAUSE_MS: u64 = 100;

/// Files one list task writes inside its folder.
/// What:
///     `TaskOutputPaths` holds the paths of the task's identity,
/// status,
/// standard error and standard output files.
///     Its sibling is today's `TaskOutputPaths` type.
/// Why:
///     The task script writes its streams there and the answer script reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TaskOutputPaths = { identityPath: string; stderrPath: string; statusPath: string; stdoutPath: string };
/// ```
struct TaskOutputPaths {
    /// File the task writes its process number and start time into.
    identity_path: String,
    /// File the task writes its program's exit status into.
    status_path: String,
    /// File the task writes its standard error into.
    stderr_path: String,
    /// File the task writes its standard output into.
    stdout_path: String,
}

/// What one list task answered.
/// What:
///     `ListTaskAnswer` holds the exit status and both streams of `wsb list --raw`.
///     Its sibling is today's `SandboxTaskResult`.
/// Why:
///     The listing reads the identifiers from standard output and words a failed status from both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SandboxTaskResult = { status?: number; stderr: string; stdout: string };
/// ```
pub(super) struct ListTaskAnswer {
    /// Exit status of the sandbox program.
    pub(super) status: i32,
    /// Standard error text.
    pub(super) stderr: String,
    /// Standard output text.
    pub(super) stdout: String,
}

/// Short random identifier from a unique token,
/// copied from `shortRandomId` in `package/mvm/cli/src/backend/windows-sandbox/short-random-id.ts:39`.
/// What:
///     `pub(super) fn short_random_id() -> String` keeps eight characters of `unique_token`.
/// Why:
///     Temporary task names and staging files keep two calls apart in one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortRandomId = () => randomUUID().slice(0, 8);
/// ```
pub(super) fn short_random_id() -> String {
    let token: String = unique_token();
    // What: the first eight characters of the token, as `String.slice(0, 8)` takes them.
    // Why:  both programs keep short identifiers in task names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return token.slice(0, 8);
    // ```
    return token.chars().take(8).collect();
}

/// Path of the winapp program mvm keeps inside its own folder on the Windows host.
/// What:
///     `pub(super) fn winapp_path(root: &str) -> String` joins `winapp.exe` under `winapp` under the root.
///     Its sibling is today's `winappPath`.
/// Why:
///     The list task names winapp's path in the host request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const winappPath = (root) => hostPathJoin({ child: 'winapp.exe', folder: hostPathJoin({ child: 'winapp', folder: root }) });
/// ```
pub(super) fn winapp_path(root: &str) -> String {
    let winapp_folder: String = host_folder_child_path("winapp", root);
    return host_folder_child_path("winapp.exe", winapp_folder.as_str());
}

/// Path of the sandbox identity file inside one attempt folder.
/// What:
///     `pub(super) fn sandbox_id_path(folder: &str) -> String` joins `sandbox-id` onto the folder.
///     Its sibling is today's `sandboxIdPath`.
/// Why:
///     A making note's identity stands in its attempt folder alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sandboxIdPath = (folder) => hostPathJoin({ child: 'sandbox-id', folder });
/// ```
pub(super) fn sandbox_id_path(folder: &str) -> String {
    return host_folder_child_path(SANDBOX_ID_FILE, folder);
}

/// Temporary task name for the open-sandbox state question.
/// What:
///     `pub(super) fn state_task_name() -> String` joins `mvm-sbx-` and `state-` with a short random identifier.
/// Why:
///     Today's state question names its temporary task this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taskName = `mvm-sbx-state-${shortRandomId()}`;
/// ```
pub(super) fn state_task_name() -> String {
    return format!("{SANDBOX_TASK_NAME_PREFIX}state-{}", short_random_id());
}

/// PowerShell the SSH connection runs to register,
/// start,
/// wait for and unregister one list task.
/// What:
///     `fn register_and_wait_script` writes today's bounded wait loop around the task.
///     Its sibling is today's `registerAndWaitScript`.
/// Why:
///     The task is temporary and leaves no scheduled task behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerAndWaitScript({ identityPath, scriptPath, statusPath, taskName, waitMilliseconds }) { ... }
/// ```
fn register_and_wait_script(
    script_path: &str,
    status_path: &str,
    task_name: &str,
) -> String {
    let name: String = power_shell_quote(task_name);
    let status: String = power_shell_quote(status_path);
    let script_argument: String = format!(
        "-NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{script_path}\""
    );
    let wait_ms: u64 = SANDBOX_TASK_WAIT_MS;
    return [
        String::from("$ProgressPreference = 'SilentlyContinue'"),
        format!(
            "$mvmAction = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument {}",
            power_shell_quote(script_argument.as_str())
        ),
        String::from(
            "$mvmPrincipal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Limited",
        ),
        String::from("try {"),
        format!(
            "  Register-ScheduledTask -TaskName {name} -Action $mvmAction -Principal $mvmPrincipal -Force | Out-Null"
        ),
        format!("  Start-ScheduledTask -TaskName {name}"),
        format!("  $mvmDeadline = (Get-Date).AddMilliseconds({wait_ms})"),
        String::from("  while ((Get-Date) -lt $mvmDeadline) {"),
        format!("    if (Test-Path -LiteralPath {status}) {{ break }}"),
        format!(
            "    $mvmTask = Get-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue"
        ),
        String::from("    if ($null -eq $mvmTask) { break }"),
        String::from("    Start-Sleep -Milliseconds 100"),
        String::from("  }"),
        String::from("} finally {"),
        format!(
            "  Unregister-ScheduledTask -TaskName {name} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null"
        ),
        String::from("}"),
    ]
    .join("\n");
}

/// PowerShell that prints one finished list task's exit status and both streams as base64 answer lines and then removes its files.
/// What:
///     `fn task_answer_script` writes today's status look loop,
/// three answer lines and the guarded file removals.
///     Its sibling is today's `taskAnswerScript` with `keepsIdentity` false.
/// Why:
///     One host call answers the task's whole result and takes its files away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taskAnswerScript({ keepsIdentity: false, paths, scriptPath }) { ... }
/// ```
fn task_answer_script(
    paths: &TaskOutputPaths,
    script_path: &str,
) -> String {
    let status: String = power_shell_quote(paths.status_path.as_str());
    let stdout: String = power_shell_quote(paths.stdout_path.as_str());
    let stderr: String = power_shell_quote(paths.stderr_path.as_str());
    let removed: Vec<String> = vec![
        paths.status_path.as_str(),
        paths.stderr_path.as_str(),
        paths.stdout_path.as_str(),
        paths.identity_path.as_str(),
        script_path,
    ]
    .into_iter()
    .map(|path| return power_shell_quote(path))
    .collect();
    let looks: u64 = STATUS_LOOKS;
    let pause: u64 = STATUS_LOOK_PAUSE_MS;
    return [
        String::from("$mvmStatus = ''"),
        String::from(
            "# The task makes the file and then writes into it, so for a moment it stands empty or is held by the writer.",
        ),
        format!(
            "for ($mvmLook = 0; ($mvmLook -lt {looks}) -and ($mvmStatus -eq '') -and (Test-Path -LiteralPath {status}); $mvmLook++) {{"
        ),
        format!(
            "  if ($mvmLook -gt 0) {{ Start-Sleep -Milliseconds {pause} }}"
        ),
        format!(
            "  try {{ $mvmStatus = ([System.IO.File]::ReadAllText({status})).Trim() }} catch {{ $mvmStatus = '' }}"
        ),
        String::from("}"),
        String::from("if ($mvmStatus -ne '') {"),
        String::from("  $mvmOut = ''"),
        format!(
            "  if (Test-Path -LiteralPath {stdout}) {{ $mvmOut = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes({stdout})) }}"
        ),
        String::from("  $mvmErr = ''"),
        format!(
            "  if (Test-Path -LiteralPath {stderr}) {{ $mvmErr = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes({stderr})) }}"
        ),
        format!(
            "  [Console]::Out.WriteLine('{TASK_STATUS_PREFIX}' + $mvmStatus)"
        ),
        format!(
            "  [Console]::Out.WriteLine('{TASK_STDOUT_PREFIX}' + $mvmOut)"
        ),
        format!(
            "  [Console]::Out.WriteLine('{TASK_STDERR_PREFIX}' + $mvmErr)"
        ),
        format!(
            "  foreach ($mvmFile in @({})) {{",
            removed.join(", ")
        ),
        String::from(
            "    if (Test-Path -LiteralPath $mvmFile) { Remove-Item -LiteralPath $mvmFile -Force -ErrorAction SilentlyContinue }",
        ),
        String::from("  }"),
        String::from("}"),
        String::from("# A file that could not be removed changes nothing about the answer."),
        String::from("exit 0"),
    ]
    .join("\n");
}

/// PowerShell that runs `wsb list --raw` through `cmd.exe` minimized and writes its streams and status.
/// What:
///     `fn run_minimized_list_script` writes today's minimized window loop and stream redirection.
///     Its sibling is today's `runMinimizedScript` for the list operation.
/// Why:
///     The sandbox window is minimized while the program runs and both streams reach the task's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMinimizedScript({ paths, programArguments: ['list', '--raw'], programToken: wsbProgramToken() }) { ... }
/// ```
fn run_minimized_list_script(paths: &TaskOutputPaths) -> String {
    let inner: String = format!(
        "\"%LOCALAPPDATA%\\Microsoft\\WindowsApps\\wsb.exe\" list --raw > \"{}\" 2> \"{}\"",
        paths.stdout_path, paths.stderr_path
    );
    let argument_list: String = power_shell_quote(format!("/d /s /c \"{inner}\"").as_str());
    let status: String = power_shell_quote(paths.status_path.as_str());
    return [
        String::from(
            "Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class MvmSandboxWindow { [DllImport(\"user32.dll\")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow); }' -ErrorAction SilentlyContinue",
        ),
        format!(
            "$mvmProcess = Start-Process -FilePath 'cmd.exe' -ArgumentList {argument_list} -PassThru -WindowStyle Hidden"
        ),
        String::from("$null = $mvmProcess.Handle"),
        String::from("while (-not $mvmProcess.HasExited) {"),
        String::from("  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -like 'Windows Sandbox*' -and $_.MainWindowHandle -ne 0 } | ForEach-Object { [MvmSandboxWindow]::ShowWindow($_.MainWindowHandle, 6) | Out-Null }"),
        String::from("  Start-Sleep -Milliseconds 50"),
        String::from("}"),
        String::from("$mvmProcess.WaitForExit()"),
        String::from(
            "if ($null -eq $mvmProcess.ExitCode) { throw 'Windows gave no exit code for the sandbox program' }",
        ),
        format!(
            "[System.IO.File]::WriteAllText({status}, [string]$mvmProcess.ExitCode)"
        ),
    ]
    .join("\n");
}

/// PowerShell the list task runs in the signed-in session.
/// What:
///     `fn sandbox_task_script` writes the task's identity and the minimized `wsb list --raw` call.
///     Its sibling is today's `sandboxTaskScript` for the list operation.
/// Why:
///     The task script runs minimized and reports its status into the status file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sandboxTaskScript({ operation: { kind: 'list' }, paths, winapp }) { ... }
/// ```
fn sandbox_task_script(paths: &TaskOutputPaths) -> String {
    let identity: String = power_shell_quote(paths.identity_path.as_str());
    return [
        String::from("$ProgressPreference = 'SilentlyContinue'"),
        format!(
            "$mvmTask = [ordered]@{{ pid = $PID; startTime = (Get-Process -Id $PID).StartTime.ToUniversalTime().ToString('o') }}; [System.IO.File]::WriteAllText({identity}, ($mvmTask | ConvertTo-Json -Compress))"
        ),
        run_minimized_list_script(paths),
    ]
    .join("\n");
}

/// PowerShell that ends one task's own process and its children when the process is the one its identity file names.
/// What:
///     `fn stop_task_script` writes today's stop script with its marker line.
///     Its sibling is today's `stopTaskScript`.
/// Why:
///     A failed task's programs must end before its files go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopTaskScript(identityPath) { ... }
/// ```
fn stop_task_script(identity_path: &str) -> String {
    let file: String = power_shell_quote(identity_path);
    return [
        String::from(SANDBOX_STOP_TASK_MARKER),
        format!("$mvmTaskFile = {file}"),
        format!("if (Test-Path -LiteralPath {file}) {{"),
        format!("  $mvmTask = Get-Content -LiteralPath {file} -Raw | ConvertFrom-Json"),
        String::from("  if ($null -ne $mvmTask.pid) {"),
        String::from(
            "    $mvmTaskProcess = Get-Process -Id $mvmTask.pid -ErrorAction SilentlyContinue",
        ),
        String::from("    if ($null -ne $mvmTaskProcess -and $mvmTaskProcess.StartTime.ToUniversalTime().ToString('o') -eq $mvmTask.startTime) { & taskkill.exe /PID $mvmTask.pid /T /F 2>$null | Out-Null }"),
        String::from("    else {"),
        String::from("      $mvmTaskStart = [DateTime]::Parse($mvmTask.startTime).ToUniversalTime()"),
        String::from("      if ($null -eq $mvmTaskProcess) { $mvmBefore = [DateTime]::MaxValue } else { $mvmBefore = $mvmTaskProcess.StartTime.ToUniversalTime() }"),
        String::from("      Get-CimInstance Win32_Process -Filter \"ParentProcessId = $($mvmTask.pid)\" | ForEach-Object {"),
        String::from("        if (($_.CreationDate.ToUniversalTime() -gt $mvmTaskStart) -and ($_.CreationDate.ToUniversalTime() -lt $mvmBefore)) { & taskkill.exe /PID $_.ProcessId /T /F 2>$null | Out-Null }"),
        String::from("      }"),
        String::from("    }"),
        String::from("  }"),
        String::from("}"),
    ]
    .join("\n");
}

/// Stop one task and its children when its process still matches its identity.
/// What:
///     `fn stop_task` runs the stop script and answers whether the host ended the task's programs.
///     Its sibling is today's `stopTask`.
/// Why:
///     A task that timed out or failed leaves no running process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function stopTask({ alias, identityPath }) { try { return (await runHostPowerShell({ alias, deadlineMs: 30_000, script: stopTaskScript(identityPath) })).status === 0; } catch { return false; } }
/// ```
fn stop_task(
    host: &mut HostSsh,
    alias: &str,
    identity_path: &str,
) -> bool {
    let script: String = stop_task_script(identity_path);
    return match run_on_host_power_shell(
        host,
        alias,
        script.as_str(),
        Option::None,
        TASK_CALL_EXTRA_MS,
    ) {
        Ok(answer) => answer.status == 0,
        Err(_error) => false,
    };
}

/// Remove this call's files after a failed list task kept none for its programs.
/// What:
///     `fn remove_task_files` removes the status,
/// error,
/// output,
/// identity and script files in today's order.
///     Its sibling is today's async dispose with `removedPaths`.
/// Why:
///     A task that ended cleanly leaves no staging files in mvm's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.allSettled(removedPaths.map(async (path) => { await removeHostFile({ alias, os: 'windows', path }); }));
/// ```
fn remove_task_files(
    host: &mut HostSsh,
    alias: &str,
    paths: &TaskOutputPaths,
    script_path: &str,
) {
    let removed: Vec<&str> = vec![
        paths.status_path.as_str(),
        paths.stderr_path.as_str(),
        paths.stdout_path.as_str(),
        paths.identity_path.as_str(),
        script_path,
    ];
    for path in removed {
        // What: the removal's result, ignored as today's `Promise.allSettled` ignores a failed removal.
        // Why:  the task's own failure is the one worth reporting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await Promise.allSettled([removeHostFile(alias, path)]);
        // ```
        let _ignored: Result<(), String> = remove_host_file(host, alias, path);
    }
}

/// Name of the machine folder a task's files stand in,
/// for today's failure sentence.
/// What:
///     `fn machine_of(folder: &str) -> String` cuts after the last slash or backslash.
/// Why:
///     Today's wait failure names the Windows Sandbox the folder belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machine = folder.slice(Math.max(folder.lastIndexOf('/'), folder.lastIndexOf('\\')) + 1);
/// ```
fn machine_of(folder: &str) -> String {
    let slash: Option<usize> = folder.rfind('/');
    let backslash: Option<usize> = folder.rfind('\\');
    let cut: Option<usize> = match (slash, backslash) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(only), None) | (None, Some(only)) => Some(only),
        (None, None) => Option::None,
    };
    return match cut {
        Some(index) => folder[index + 1..].to_owned(),
        None => folder.to_owned(),
    };
}

/// Build the stand-in request payload line the host script carries.
/// What:
///     `fn list_request_payload` serializes today's `{ folder, operation, paths, scriptPath, taskName, winapp }` object as base64 JSON.
/// Why:
///     The stand-in connection models the task from the line,
/// as today's program sends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const payload = Buffer.from(JSON.stringify({ folder, operation, paths, scriptPath, taskName, winapp })).toString('base64');
/// ```
fn list_request_payload(
    folder: &str,
    paths: &TaskOutputPaths,
    script_path: &str,
    task_name: &str,
    winapp: &str,
) -> String {
    let mut operation: Map<String, Value> = Map::new();
    operation.insert(String::from("kind"), Value::from("list"));
    let mut paths_value: Map<String, Value> = Map::new();
    paths_value.insert(
        String::from("identityPath"),
        Value::from(paths.identity_path.as_str()),
    );
    paths_value.insert(
        String::from("statusPath"),
        Value::from(paths.status_path.as_str()),
    );
    paths_value.insert(
        String::from("stderrPath"),
        Value::from(paths.stderr_path.as_str()),
    );
    paths_value.insert(
        String::from("stdoutPath"),
        Value::from(paths.stdout_path.as_str()),
    );
    let mut payload: Map<String, Value> = Map::new();
    payload.insert(String::from("folder"), Value::from(folder));
    payload.insert(String::from("operation"), Value::Object(operation));
    payload.insert(String::from("paths"), Value::Object(paths_value));
    payload.insert(String::from("scriptPath"), Value::from(script_path));
    payload.insert(String::from("taskName"), Value::from(task_name));
    payload.insert(String::from("winapp"), Value::from(winapp));
    let text: String = serde_json::to_string(&Value::Object(payload)).unwrap_or_default();
    return base64_encode(text.as_bytes());
}

/// Find the answer line carrying one prefix.
/// What:
///     `fn answer_value(prefix, lines, machine, alias) -> Result<String, String>` cuts the prefix off the first matching line or words today's missing-line failure.
/// Why:
///     Every answer line keeps today's missing-line sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerValue(prefix) { const line = answerLines.find((entry) => entry.startsWith(prefix)); if (line === undefined) throw new Error(`the host answered no ${prefix.trim()} line for the list task of Windows Sandbox ${machine} on host ${alias}`); return line.slice(prefix.length); }
/// ```
fn answer_value(
    prefix: &str,
    lines: &[String],
    machine: &str,
    alias: &str,
) -> Result<String, String> {
    for line in lines {
        if let Some(rest) = line.strip_prefix(prefix) {
            return Ok(rest.to_owned());
        }
    }
    let label: &str = trim_javascript(prefix);
    return Err(format!(
        "the host answered no {label} line for the list task of Windows Sandbox {machine} on host {alias}"
    ));
}

/// Run one `wsb list --raw` task of the Windows Sandbox backend in the signed-in session.
/// What:
///     `pub(super) fn run_list_task` writes the task's script and request payload,
///     runs today's registration and wait,
///     stops a failed task's programs and removes its files,
/// and answers the status and both streams.
///     Its sibling is today's `runSandboxTask` for the list operation.
/// Why:
///     The listing asks the host which sandboxes are open through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runSandboxTask({ alias, folder, operation: { kind: 'list' }, taskName, winapp }) { ... }
/// ```
pub(super) fn run_list_task(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    task_name: &str,
    winapp: &str,
) -> Result<ListTaskAnswer, String> {
    let call_id: String = short_random_id();
    let identity_path: String =
        host_folder_child_path(format!("task-{call_id}.json").as_str(), folder);
    let paths: TaskOutputPaths = TaskOutputPaths {
        identity_path,
        status_path: host_folder_child_path(format!("status-{call_id}.txt").as_str(), folder),
        stderr_path: host_folder_child_path(format!("err-{call_id}.txt").as_str(), folder),
        stdout_path: host_folder_child_path(format!("out-{call_id}.txt").as_str(), folder),
    };
    let script_path: String =
        host_folder_child_path(format!("task-{call_id}.ps1").as_str(), folder);
    let task_script: String = sandbox_task_script(&paths);
    let task_script_base64: String = base64_encode(task_script.as_bytes());
    let payload: String =
        list_request_payload(folder, &paths, script_path.as_str(), task_name, winapp);
    let host_script: String = [
        format!("{SANDBOX_REQUEST_MARKER}{payload}"),
        format!(
            "New-Item -ItemType Directory -Force -Path {} | Out-Null",
            power_shell_quote(folder)
        ),
        format!(
            "[System.IO.File]::WriteAllBytes({}, [Convert]::FromBase64String({}))",
            power_shell_quote(script_path.as_str()),
            power_shell_quote(task_script_base64.as_str())
        ),
        register_and_wait_script(script_path.as_str(), paths.status_path.as_str(), task_name),
        task_answer_script(&paths, script_path.as_str()),
    ]
    .join("\n");
    let deadline_ms: u64 = SANDBOX_TASK_WAIT_MS + TASK_CALL_EXTRA_MS;
    let registered: HostCommandAnswer =
        match run_on_host_power_shell(host, alias, host_script.as_str(), Option::None, deadline_ms)
        {
            Ok(answer) => answer,
            Err(error) => {
                let stopped: bool = stop_task(host, alias, paths.identity_path.as_str());
                if stopped {
                    remove_task_files(host, alias, &paths, script_path.as_str());
                }
                return Err(error.message);
            }
        };
    let machine: String = machine_of(folder);
    if registered.status != 0 {
        let stopped: bool = stop_task(host, alias, paths.identity_path.as_str());
        if stopped {
            remove_task_files(host, alias, &paths, script_path.as_str());
        }
        let stderr_trimmed: String = trim_javascript(registered.stderr.as_str()).to_owned();
        return Err(format!(
            "running the list task on host {alias} failed with status {}: {stderr_trimmed}",
            registered.status
        ));
    }
    // What: the host answer's lines without their carriage returns.
    // Why:  Windows ends lines with `\r\n` and today's reader strips one `\r`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answerLines = registered.stdout.split('\n').map((line) => line.endsWith('\r') ? line.slice(0, -1) : line);
    // ```
    let lines: Vec<String> = registered
        .stdout
        .split('\n')
        .map(|raw| return raw.strip_suffix('\r').unwrap_or(raw).to_owned())
        .collect();
    let mut status_line: Option<&String> = Option::None;
    for line in lines.iter() {
        if line.starts_with(TASK_STATUS_PREFIX) {
            status_line = Some(line);
            break;
        }
    }
    let Some(found_status_line) = status_line else {
        let stopped: bool = stop_task(host, alias, paths.identity_path.as_str());
        if stopped {
            remove_task_files(host, alias, &paths, script_path.as_str());
        }
        return Err(format!(
            "the wait for the list task of Windows Sandbox {machine} on host {alias} ended without an exit status (timed out, or the sandbox is gone)"
        ));
    };
    let stderr_value: String =
        match answer_value(TASK_STDERR_PREFIX, &lines, machine.as_str(), alias) {
            Ok(text) => text,
            Err(message) => {
                remove_task_files(host, alias, &paths, script_path.as_str());
                return Err(message);
            }
        };
    let stdout_value: String =
        match answer_value(TASK_STDOUT_PREFIX, &lines, machine.as_str(), alias) {
            Ok(text) => text,
            Err(message) => {
                remove_task_files(host, alias, &paths, script_path.as_str());
                return Err(message);
            }
        };
    let stderr_bytes: Vec<u8> = base64_decode_lenient(stderr_value.as_str());
    let stdout_bytes: Vec<u8> = base64_decode_lenient(stdout_value.as_str());
    let status_text: String =
        trim_javascript(&found_status_line[TASK_STATUS_PREFIX.len()..]).to_owned();
    let status: i32 = if status_text.is_empty() {
        0
    } else {
        status_text.parse::<i32>().unwrap_or(0)
    };
    return Ok(ListTaskAnswer {
        status,
        stderr: String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned(),
        stdout: String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned(),
    });
}

/// Extracts sandbox identifiers from `wsb list --raw` output.
/// What:
///     `pub(super) fn parse_windows_sandbox_ids(stdout: &str) -> Result<Vec<String>, String>` reads the `WindowsSandboxEnvironments` array and every string or named identifier inside.
///     Its sibling is today's `parseWindowsSandboxIds`.
/// Why:
///     The listing compares open identifiers to the identities notes name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWindowsSandboxIds(stdout) { ... }
/// ```
pub(super) fn parse_windows_sandbox_ids(stdout: &str) -> Result<Vec<String>, String> {
    let parsed: Value = match serde_json::from_str(stdout) {
        Ok(value) => value,
        Err(error) => {
            return Err(format!(
                "wsb list answered something else than JSON: {error}"
            ));
        }
    };
    let Some(root) = parsed.as_object() else {
        return Err(String::from(
            "wsb list answered no WindowsSandboxEnvironments array",
        ));
    };
    let Some(environments) = root
        .get("WindowsSandboxEnvironments")
        .and_then(Value::as_array)
    else {
        return Err(String::from(
            "wsb list answered no WindowsSandboxEnvironments array",
        ));
    };
    let mut ids: Vec<String> = Vec::new();
    for entry in environments {
        if let Some(text) = entry.as_str() {
            if !text.is_empty() {
                ids.push(text.to_owned());
            }
            continue;
        }
        let Some(object) = entry.as_object() else {
            continue;
        };
        for key in ["Id", "id", "Guid", "guid", "SandboxId", "sandboxId"] {
            let Some(value) = object.get(key) else {
                continue;
            };
            let Some(text) = value.as_str() else {
                continue;
            };
            if !text.is_empty() {
                ids.push(text.to_owned());
                break;
            }
        }
    }
    return Ok(ids);
}

/// Asks the host for the identifiers of every Windows Sandbox that is open.
/// What:
///     `pub(super) fn list_open_sandboxes` runs one list task,
/// refuses a nonzero status with today's sentence and parses the identifiers.
///     Its sibling is today's `listOpenSandboxes`.
/// Why:
///     The state question compares open sandboxes to the identities notes name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listOpenSandboxes({ alias, folder, taskName, winapp }) { const result = await runSandboxTask({ alias, folder, operation: { kind: 'list' }, taskName, winapp }); if (result.status !== 0) throw new Error(`listing the Windows Sandbox sandboxes on host ${alias} failed with status ${String(result.status)}: ${result.stderr.trim() || result.stdout.trim()}`); return parseWindowsSandboxIds(result.stdout); }
/// ```
pub(super) fn list_open_sandboxes(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    task_name: &str,
    winapp: &str,
) -> Result<Vec<String>, String> {
    let result: ListTaskAnswer = run_list_task(host, alias, folder, task_name, winapp)?;
    if result.status != 0 {
        let stderr_trimmed: String = trim_javascript(result.stderr.as_str()).to_owned();
        let said: String = if stderr_trimmed.is_empty() {
            trim_javascript(result.stdout.as_str()).to_owned()
        } else {
            stderr_trimmed
        };
        return Err(format!(
            "listing the Windows Sandbox sandboxes on host {alias} failed with status {}: {said}",
            result.status
        ));
    }
    return parse_windows_sandbox_ids(result.stdout.as_str());
}
