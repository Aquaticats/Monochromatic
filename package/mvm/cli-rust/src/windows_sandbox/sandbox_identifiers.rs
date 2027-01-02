//! What:
//!     Parses the identifiers `wsb list --raw` answers and asks the host for the open ones.
//! Why:
//!     The state question compares open sandbox identifiers to the identities notes name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/end-sandbox.ts: parseWindowsSandboxIds and listOpenSandboxes
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims a failed list's streams the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = result.stderr.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON value type the list output parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every unknown shape with its own error.
/// Why:
///     Today's reader checks the `WindowsSandboxEnvironments` array by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(stdout).
/// ```
use serde_json::Value;

/// Import the host caller type.
/// What:
///     `HostSsh` holds settings and warnings for this listing.
///     Its sibling is today's module-level SSH settings.
/// Why:
///     Listing open sandboxes runs one host call through this caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runHostPowerShell } from '../hosts/host-powershell.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::HostSsh;

/// Import the list task and its answer type.
/// What:
///     `run_sandbox_task` runs today's task and `SandboxTaskAnswer` holds its status and streams.
///     Their sibling is today's `runSandboxTask`.
/// Why:
///     The identifiers come from one list task's standard output and a failed status words its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runSandboxTask } from './sandbox-task.ts';
/// ```
use super::sandbox_task::{
    SandboxTaskAnswer,
    run_sandbox_task,
};

/// Import the operation word the list task runs.
/// What:
///     `SandboxOperation` names the list or stop operation a task runs.
///     Its sibling is today's `SandboxOperation` union.
/// Why:
///     The listing runs the list operation word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SandboxOperation } from './sandbox-operation.ts';
/// ```
use super::sandbox_task_scripts::SandboxOperation;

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
///     `pub(crate) fn list_open_sandboxes` runs one list task,
/// refuses a nonzero status with today's sentence and parses the identifiers.
///     Its sibling is today's `listOpenSandboxes`.
/// Why:
///     The state question and the destroy compare open sandboxes to the identities notes name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listOpenSandboxes({ alias, folder, taskName, winapp }) { const result = await runSandboxTask({ alias, folder, operation: { kind: 'list' }, taskName, winapp }); if (result.status !== 0) throw new Error(`listing the Windows Sandbox sandboxes on host ${alias} failed with status ${String(result.status)}: ${result.stderr.trim() || result.stdout.trim()}`); return parseWindowsSandboxIds(result.stdout); }
/// ```
pub(crate) fn list_open_sandboxes(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    task_name: &str,
    winapp: &str,
) -> Result<Vec<String>, String> {
    let result: SandboxTaskAnswer = run_sandbox_task(
        host,
        alias,
        folder,
        &SandboxOperation::List,
        task_name,
        winapp,
    )?;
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
