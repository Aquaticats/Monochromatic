//! What:
//!     Runs one Windows Sandbox list or stop task in the signed-in session of the Windows host
//!     and reads its streams and exit status back.
//! Why:
//!     The listing asks which sandboxes are open and the destroy stops and lists them through the same temporary scheduled task today's program makes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/sandbox-task.ts and end-sandbox.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims a failed task's standard error and a status word the way JavaScript does.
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
///     `power_shell_quote` quotes one PowerShell literal and `remove_host_file` removes one file.
///     Their sibling is today's `power-shell.ts` and `host-files.ts`.
/// Why:
///     The task's files and host script keep today's paths,
/// quotes and failure sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostPathJoin, powerShellSingleQuoted } from './power-shell.ts';
/// ```
use crate::notes_on_a_host::{
    HostOs,
    host_folder_child_path,
    power_shell_quote,
    remove_host_file,
};

/// Import the host caller and its PowerShell call builder.
/// What:
///     `HostSsh` holds settings and warnings,
/// `HostCommandAnswer` holds a call's streams and status and `run_on_host_power_shell` sends a script over standard input.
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

/// Import the task's scripts and their words.
/// What:
///     `TaskOutputPaths` holds the task's files,
///     `register_and_wait_script`,
/// `task_answer_script`,
/// `sandbox_task_script` and `stop_task_script` build the PowerShell,
///     and the constants are today's markers,
/// prefixes and bounds.
///     Their sibling is today's `sandbox-operation.ts` and `sandbox-task.ts`.
/// Why:
///     One task run writes those scripts and parses their answer lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sandboxTaskScript, registerAndWaitScript, taskAnswerScript } from './sandbox-task.ts';
/// ```
use super::sandbox_task_scripts::{
    SANDBOX_ID_FILE,
    SandboxOperation,
    SANDBOX_REQUEST_MARKER,
    SANDBOX_TASK_NAME_PREFIX,
    SANDBOX_TASK_WAIT_MS,
    TASK_CALL_EXTRA_MS,
    TASK_STATUS_PREFIX,
    TASK_STDERR_PREFIX,
    TASK_STDOUT_PREFIX,
    TaskOutputPaths,
    register_and_wait_script,
    sandbox_task_script,
    stop_task_script,
    task_answer_script,
};

/// What one sandbox task answered.
/// What:
///     `SandboxTaskAnswer` holds the exit status and both streams of one list or stop task.
///     Its sibling is today's `SandboxTaskResult`.
/// Why:
///     The listing reads the identifiers from standard output and words a failed status from both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SandboxTaskResult = { status?: number; stderr: string; stdout: string };
/// ```
pub(crate) struct SandboxTaskAnswer {
    /// Exit status of the sandbox program.
    pub(crate) status: i32,
    /// Standard error text.
    pub(crate) stderr: String,
    /// Standard output text.
    pub(crate) stdout: String,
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
///     The task names winapp's path in the host request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const winappPath = (root) => hostPathJoin({ child: 'winapp.exe', folder: hostPathJoin({ child: 'winapp', folder: root }) });
/// ```
pub(crate) fn winapp_path(root: &str) -> String {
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

/// Temporary task name for one create attempt's task.
/// What:
///     `pub(crate) fn sandbox_task_name(attempt: &str) -> String` joins `mvm-sbx-` and the attempt identifier.
///     Its sibling is today's `sandboxTaskName` in `power-shell.ts:223`.
/// Why:
///     Ending one note's sandbox stops the task of its own attempt by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sandboxTaskName = (attempt) => `${SANDBOX_TASK_NAME_PREFIX}${attempt}`;
/// ```
pub(crate) fn sandbox_task_name(attempt: &str) -> String {
    return format!("{SANDBOX_TASK_NAME_PREFIX}{attempt}");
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
pub(crate) fn stop_task(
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
        let _ignored: Result<(), String> = remove_host_file(host, alias, HostOs::Windows, path);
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
///     `fn request_payload` serializes today's `{ folder, operation, paths, scriptPath, taskName, winapp }` object as base64 JSON
///     with the operation's own kind.
/// Why:
///     The stand-in connection models the task from the line,
/// as today's program sends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const payload = Buffer.from(JSON.stringify({ folder, operation, paths, scriptPath, taskName, winapp })).toString('base64');
/// ```
fn request_payload(
    operation: &SandboxOperation,
    folder: &str,
    paths: &TaskOutputPaths,
    script_path: &str,
    task_name: &str,
    winapp: &str,
) -> String {
    let mut operation_value: Map<String, Value> = Map::new();
    match operation {
        SandboxOperation::List => {
            operation_value.insert(String::from("kind"), Value::from("list"));
        }
        SandboxOperation::Stop {
            sandbox_id,
        } => {
            operation_value.insert(String::from("kind"), Value::from("stop"));
            operation_value.insert(String::from("sandboxId"), Value::from(sandbox_id.as_str()));
        }
    }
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
    payload.insert(String::from("operation"), Value::Object(operation_value));
    payload.insert(String::from("paths"), Value::Object(paths_value));
    payload.insert(String::from("scriptPath"), Value::from(script_path));
    payload.insert(String::from("taskName"), Value::from(task_name));
    payload.insert(String::from("winapp"), Value::from(winapp));
    let text: String = serde_json::to_string(&Value::Object(payload)).unwrap_or_default();
    return base64_encode(text.as_bytes());
}

/// Strip one trailing carriage return from one host answer line.
/// What:
///     `fn without_carriage_return(line: &str) -> String` removes one trailing `\r` and keeps the rest.
/// Why:
///     Windows ends lines with `\r\n` and today's reader strips one `\r`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineWithoutCarriageReturn = (line) => line.endsWith('\r') ? line.slice(0, -1) : line;
/// ```
fn without_carriage_return(line: &str) -> String {
    return line.strip_suffix('\r').unwrap_or(line).to_owned();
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
    kind: &str,
) -> Result<String, String> {
    for line in lines {
        if let Some(rest) = line.strip_prefix(prefix) {
            return Ok(rest.to_owned());
        }
    }
    let label: &str = trim_javascript(prefix);
    return Err(format!(
        "the host answered no {label} line for the {kind} task of Windows Sandbox {machine} on host {alias}"
    ));
}

/// Run one Windows Sandbox list or stop task in the signed-in session.
/// What:
///     `pub(crate) fn run_sandbox_task` writes the task's script and request payload,
///     runs today's registration and wait,
///     stops a failed task's programs and removes its files,
/// and answers the status and both streams.
///     Its sibling is today's `runSandboxTask`.
/// Why:
///     The listing asks which sandboxes are open and the destroy stops one and lists them through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runSandboxTask({ alias, folder, operation, taskName, winapp }) { ... }
/// ```
pub(crate) fn run_sandbox_task(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    operation: &SandboxOperation,
    task_name: &str,
    winapp: &str,
) -> Result<SandboxTaskAnswer, String> {
    let kind: &str = match operation {
        SandboxOperation::List => "list",
        SandboxOperation::Stop {
            sandbox_id: _sandbox_id,
        } => "stop",
    };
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
    let program_arguments: Vec<&str> = match operation {
        SandboxOperation::List => vec!["list", "--raw"],
        SandboxOperation::Stop {
            sandbox_id,
        } => vec!["stop", "--id", sandbox_id.as_str(), "--raw"],
    };
    let task_script: String = sandbox_task_script(&paths, program_arguments.as_slice());
    let task_script_base64: String = base64_encode(task_script.as_bytes());
    let payload: String = request_payload(
        operation,
        folder,
        &paths,
        script_path.as_str(),
        task_name,
        winapp,
    );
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
            "running the {kind} task on host {alias} failed with status {}: {stderr_trimmed}",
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
        .map(without_carriage_return)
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
            "the wait for the {kind} task of Windows Sandbox {machine} on host {alias} ended without an exit status (timed out, or the sandbox is gone)"
        ));
    };
    let stderr_value: String =
        match answer_value(TASK_STDERR_PREFIX, &lines, machine.as_str(), alias, kind) {
            Ok(text) => text,
            Err(message) => {
                remove_task_files(host, alias, &paths, script_path.as_str());
                return Err(message);
            }
        };
    let stdout_value: String =
        match answer_value(TASK_STDOUT_PREFIX, &lines, machine.as_str(), alias, kind) {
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
    return Ok(SandboxTaskAnswer {
        status,
        stderr: String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned(),
        stdout: String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned(),
    });
}
