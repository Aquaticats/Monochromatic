//! What:
//!     Writes the PowerShell scripts one Windows Sandbox task runs and answers with:
//!     its task script,
//!     registration and wait,
//!     answer lines and stop request.
//! Why:
//!     List and stop tasks share the temporary scheduled task,
//!     its answer lines and today's wording,
//!     and the task module stays small.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/sandbox-operation.ts, sandbox-task.ts, sandbox-task-answer-script.ts and sandbox-task-stopping.ts
//! ```

/// Import the PowerShell string quoting helper.
/// What:
///     `power_shell_quote` doubles single quotes inside outer quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     Every script embeds host paths,
///     status words and task names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellSingleQuoted = (text) => `'${text.replaceAll("'", "''")}'`;
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::power_shell_quote;

/// Marker line carrying the base64 JSON payload of a sandbox host script,
/// copied from `SANDBOX_REQUEST_MARKER` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:36`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_REQUEST_MARKER = '# mvm-sandbox-request ';
/// ```
pub(super) const SANDBOX_REQUEST_MARKER: &str = "# mvm-sandbox-request ";

/// Marker line carrying a sandbox task stop request,
/// copied from `SANDBOX_STOP_TASK_MARKER` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:41`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_STOP_TASK_MARKER = '# mvm-sandbox-stop-task';
/// ```
pub(super) const SANDBOX_STOP_TASK_MARKER: &str = "# mvm-sandbox-stop-task";

/// File inside an attempt folder naming the sandbox this create chose,
/// copied from `SANDBOX_ID_FILE` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_ID_FILE = 'sandbox-id';
/// ```
pub(super) const SANDBOX_ID_FILE: &str = "sandbox-id";

/// Prefix every temporary scheduled task mvm makes for a sandbox carries,
/// copied from `SANDBOX_TASK_NAME_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/power-shell.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_TASK_NAME_PREFIX = 'mvm-sbx-';
/// ```
pub(super) const SANDBOX_TASK_NAME_PREFIX: &str = "mvm-sbx-";

/// Longest one sandbox task waits for its program,
/// copied from `SANDBOX_TASK_WAIT_MS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task.ts:44`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_TASK_WAIT_MS = 120_000;
/// ```
pub(super) const SANDBOX_TASK_WAIT_MS: u64 = 120_000;

/// Extra time the host call gets for registration and reading files back,
/// copied from `TASK_CALL_EXTRA_MS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-stopping.ts:24`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_CALL_EXTRA_MS = 30_000;
/// ```
pub(crate) const TASK_CALL_EXTRA_MS: u64 = 30_000;

/// Prefix of the host answer line carrying a finished task's exit status,
/// copied from `TASK_STATUS_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:22`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_STATUS_PREFIX = 'MVM_SBX_STATUS ';
/// ```
pub(super) const TASK_STATUS_PREFIX: &str = "MVM_SBX_STATUS ";

/// Prefix of the host answer line carrying a finished task's standard output as base64,
/// copied from `TASK_STDOUT_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_STDOUT_PREFIX = 'MVM_SBX_STDOUT ';
/// ```
pub(super) const TASK_STDOUT_PREFIX: &str = "MVM_SBX_STDOUT ";

/// Prefix of the host answer line carrying a finished task's standard error as base64,
/// copied from `TASK_STDERR_PREFIX` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task-answer-script.ts:32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_STDERR_PREFIX = 'MVM_SBX_STDERR ';
/// ```
pub(super) const TASK_STDERR_PREFIX: &str = "MVM_SBX_STDERR ";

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

/// The operation one Windows Sandbox task runs.
/// What:
///     `SandboxOperation` is either `List`,
/// asking for every open sandbox identifier,
///     or `Stop` with the identifier to stop.
///     Its sibling is today's `SandboxOperation` union in `sandbox-operation.ts`.
/// Why:
///     List and stop tasks share one host call and differ only in the program arguments and payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SandboxOperation = { readonly kind: 'list' } | { readonly kind: 'stop'; readonly sandboxId: string };
/// ```
pub(crate) enum SandboxOperation {
    /// Ask the host for the identifiers of every open sandbox.
    List,
    /// Ask the host to stop the one sandbox of this identifier.
    Stop {
        /// Identifier of the sandbox to stop.
        sandbox_id: String,
    },
}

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
pub(super) struct TaskOutputPaths {
    /// File the task writes its process number and start time into.
    pub(super) identity_path: String,
    /// File the task writes its program's exit status into.
    pub(super) status_path: String,
    /// File the task writes its standard error into.
    pub(super) stderr_path: String,
    /// File the task writes its standard output into.
    pub(super) stdout_path: String,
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
pub(super) fn register_and_wait_script(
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
pub(super) fn task_answer_script(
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
    .map(power_shell_quote)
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

/// Text PowerShell passes as one program's argument list,
/// quoting a word that holds whitespace or a quote.
/// What:
///     `fn argument_string` joins each word as it stands or inside quotes with its own quotes escaped.
///     Its sibling is today's `argumentString` in `sandbox-operation.ts:81`.
/// Why:
///     The inner `cmd.exe` command line receives the task program's arguments in today's spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function argumentString(words) { return words.map((word) => (!word.includes(' ') && !word.includes('"') && !word.includes('\t')) ? word : `"${word.replaceAll('"', '\\"')}"`).join(' '); }
/// ```
fn argument_string(words: &[&str]) -> String {
    let mut quoted: Vec<String> = Vec::with_capacity(words.len());
    for word in words {
        let needs_quotes: bool = word.contains(' ') || word.contains('"') || word.contains('\t');
        if !needs_quotes {
            quoted.push((*word).to_owned());
            continue;
        }
        let escaped: String = word.replace('"', "\\\"");
        quoted.push(format!("\"{escaped}\""));
    }
    return quoted.join(" ");
}

/// PowerShell that runs one `wsb` program through `cmd.exe` minimized and writes its streams and status.
/// What:
///     `fn run_minimized_script` writes today's minimized window loop and stream redirection around one argument list.
///     Its sibling is today's `runMinimizedScript` for the list and stop operations.
/// Why:
///     The sandbox window is minimized while the program runs and both streams reach the task's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMinimizedScript({ paths, programArguments, programToken: wsbProgramToken() }) { ... }
/// ```
fn run_minimized_script(
    paths: &TaskOutputPaths,
    program_arguments: &[&str],
) -> String {
    let inner: String = format!(
        "\"%LOCALAPPDATA%\\Microsoft\\WindowsApps\\wsb.exe\" {} > \"{}\" 2> \"{}\"",
        argument_string(program_arguments),
        paths.stdout_path,
        paths.stderr_path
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

/// PowerShell the task runs in the signed-in session.
/// What:
///     `fn sandbox_task_script` writes the task's identity and the minimized `wsb` program call with these arguments.
///     Its sibling is today's `sandboxTaskScript` for the list and stop operations.
/// Why:
///     The task script runs minimized and reports its status into the status file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sandboxTaskScript({ operation, paths, winapp }) { ... }
/// ```
pub(super) fn sandbox_task_script(
    paths: &TaskOutputPaths,
    program_arguments: &[&str],
) -> String {
    let identity: String = power_shell_quote(paths.identity_path.as_str());
    return [
        String::from("$ProgressPreference = 'SilentlyContinue'"),
        format!(
            "$mvmTask = [ordered]@{{ pid = $PID; startTime = (Get-Process -Id $PID).StartTime.ToUniversalTime().ToString('o') }}; [System.IO.File]::WriteAllText({identity}, ($mvmTask | ConvertTo-Json -Compress))"
        ),
        run_minimized_script(paths, program_arguments),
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
pub(super) fn stop_task_script(identity_path: &str) -> String {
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
