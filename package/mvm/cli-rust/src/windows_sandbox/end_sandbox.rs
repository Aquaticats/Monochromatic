//! What:
//!     Ends exactly the sandbox one note names:
//!     its maker task and process,
//!     every task in its attempt folder,
//!     the sandbox its identity names when it is open,
//!     and then its attempt folder.
//! Why:
//!     The destroy removes a note only after this module proves the sandbox and its folder gone,
//!     and leaves the note with today's sentence when anything stays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/end-sandbox.ts: endSandbox and endSandboxTasks
//! ```

/// Declare the cleanup scripts the host runs.
#[path = "cleanup_scripts.rs"]
mod cleanup_scripts;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims each task identity line the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = line.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared note type.
/// What:
///     `HostNote` holds the note whose sandbox and folder this module ends.
///     Its sibling is today's `HostNote`.
/// Why:
///     Every refusal names the note's machine and its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostNote } from '../hosts/host-note-json.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::HostNote;

/// Import the shared SSH host caller and its PowerShell call.
/// What:
///     `HostSsh` holds settings and warnings,
///     `run_on_host_power_shell` sends one script over standard input,
///     and `HostCommandAnswer` holds its streams and status.
///     Their sibling is today's host SSH layer.
/// Why:
///     Every clean-up step is one PowerShell script with today's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostPowerShell } from '../hosts/host-powershell.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    run_on_host_power_shell,
};

/// Import the shared sandbox task and identifier helpers.
/// What:
///     `SandboxOperation` names a stop task,
///     `run_sandbox_task` runs one task,
///     `stop_task` ends one task's programs,
///     `sandbox_task_name` names the attempt's task,
///     `list_open_sandboxes` answers the open identifiers,
///     `sandbox_id_of_note` reads the note's sandbox identity and then `TASK_CALL_EXTRA_MS` bounds the task listing call.
///     Their sibling is today's sandbox task and end-sandbox modules.
/// Why:
///     Stopping a sandbox and listing open ones reuse the listing's task code without a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listOpenSandboxes, sandboxIdOfNote } from './end-sandbox.ts';
/// ```
use crate::windows_sandbox::windows_sandbox_list_answer::sandbox_identifiers::list_open_sandboxes;
/// Import more names from the shared module.
use crate::windows_sandbox::windows_sandbox_list_answer::sandbox_task::{
    run_sandbox_task,
    sandbox_task_name,
    stop_task,
};
/// Import more names from the shared module.
use crate::windows_sandbox::windows_sandbox_list_answer::sandbox_task_scripts::{
    SandboxOperation,
    TASK_CALL_EXTRA_MS,
};
/// Import more names from the shared module.
use crate::windows_sandbox::windows_sandbox_list_answer::states::sandbox_id_of_note;

/// Import the host scripts this module runs.
/// What:
///     `end_maker_script` ends the attempt's maker task and process,
///     `list_task_identities_script` lists the folder's task identity files and
///     `remove_folder_script` removes the attempt folder.
///     Their sibling is today's `sandbox-maker-scripts.ts` and `sandbox-task-stopping.ts`.
/// Why:
///     Each clean-up step keeps today's marker payload and answer words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endMakerScript, removeFolderScript } from './sandbox-maker-scripts.ts';
/// ```
use cleanup_scripts::{
    end_maker_script,
    list_task_identities_script,
    remove_folder_script,
};

/// Milliseconds ending the maker task may take,
/// from `deadlineMs: 30_000` in `package/mvm/cli/src/backend/windows-sandbox/end-sandbox.ts:270`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMs = 30_000;
/// ```
const MAKER_END_DEADLINE_MS: u64 = 30_000;

/// Milliseconds removing the attempt folder may take,
/// from `deadlineMs: 15_000` in `package/mvm/cli/src/backend/windows-sandbox/end-sandbox.ts:339`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMs = 15_000;
/// ```
const REMOVE_FOLDER_DEADLINE_MS: u64 = 15_000;

/// Ends every task whose identity file stands in one attempt folder.
/// What:
///     `fn end_sandbox_tasks` lists the folder's `task-*.json` files and runs the stop script for each,
///     answering whether listing and every stop succeeded.
///     Its sibling is today's `endSandboxTasks`.
/// Why:
///     A task may hold the folder's files,
/// so every task ends before the folder goes,
///     and a failed call answers false rather than throwing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endSandboxTasks({ alias, folder }) { ... }
/// ```
fn end_sandbox_tasks(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
) -> bool {
    let script: String = list_task_identities_script(folder);
    let answer: HostCommandAnswer = match run_on_host_power_shell(
        host,
        alias,
        script.as_str(),
        Option::None,
        TASK_CALL_EXTRA_MS,
    ) {
        Ok(found) => found,
        Err(_error) => return false,
    };
    if answer.status != 0 {
        return false;
    }
    // What: whether every listed task's stop answered success so far.
    // Why:  today's program stops every listed task and answers whether all ended.
    let mut all_ended: bool = true;
    for line in answer.stdout.split('\n') {
        let trimmed: &str = trim_javascript(line);
        if trimmed.is_empty() {
            continue;
        }
        // What: whether this task's own stop script answered success.
        // Why:  one task that could not end keeps the folder and the note.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!(await stopTask({ alias, identityPath: trimmed }))) allEnded = false;
        // ```
        let stopped: bool = stop_task(host, alias, trimmed);
        if !stopped {
            all_ended = false;
        }
    }
    return all_ended;
}

/// Ends exactly the sandbox one note names and answers what was left when anything stays.
/// What:
///     `pub(super) fn end_sandbox` reads the note's sandbox identity,
///     ends the maker task,
///     every task in the attempt folder,
///     stops the sandbox when it is open and lists it again,
///     and removes the attempt folder.
///     It answers `None` when everything is gone and the left sentence otherwise.
///     Its sibling is today's `endSandbox`.
/// Why:
///     The destroy removes the note only on `None` and keeps today's failure words otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endSandbox({ alias, note, winapp }) { ... }
/// ```
pub(super) fn end_sandbox(
    host: &mut HostSsh,
    alias: &str,
    note: &HostNote,
    winapp: &str,
) -> Result<Option<String>, String> {
    let task_name: String = sandbox_task_name(note.attempt.as_str());
    // What: the sandbox identity the note names, or nothing when a making note names none.
    // Why:  only a named identity can be looked up and stopped.
    let sandbox_id: Option<String> = sandbox_id_of_note(host, alias, note)?;
    let maker_script: String = end_maker_script(note.folder.as_str(), task_name.as_str());
    let maker: HostCommandAnswer = match run_on_host_power_shell(
        host,
        alias,
        maker_script.as_str(),
        Option::None,
        MAKER_END_DEADLINE_MS,
    ) {
        Ok(found) => found,
        Err(error) => return Err(error.message),
    };
    if maker.status != 0 || !maker.stdout.contains("MAKER_GONE") {
        return Ok(Some(format!(
            "the maker task of {} on host {alias} is still running or could not be ended",
            note.name
        )));
    }
    let tasks_ended: bool = end_sandbox_tasks(host, alias, note.folder.as_str());
    if !tasks_ended {
        return Ok(Some(format!(
            "the tasks in the attempt folder {} of {} on host {alias} could not be ended",
            note.folder, note.name
        )));
    }
    if let Some(id) = sandbox_id {
        // What: the open sandbox identifiers before this clean-up looks.
        // Why:  only a sandbox that is open needs stopping.
        let before: Vec<String> = list_open_sandboxes(
            host,
            alias,
            note.folder.as_str(),
            task_name.as_str(),
            winapp,
        )?;
        if before.contains(&id) {
            // What: the stop task of this sandbox identity, whose answer's payload nothing reads.
            // Why:  the listing after it proves whether the sandbox is gone.
            run_sandbox_task(
                host,
                alias,
                note.folder.as_str(),
                &SandboxOperation::Stop {
                    sandbox_id: id.clone(),
                },
                task_name.as_str(),
                winapp,
            )?;
            // What: the open sandbox identifiers after the stop.
            // Why:  a sandbox that still answers open keeps its folder and note.
            let after: Vec<String> = list_open_sandboxes(
                host,
                alias,
                note.folder.as_str(),
                task_name.as_str(),
                winapp,
            )?;
            if after.contains(&id) {
                return Ok(Some(format!(
                    "Windows Sandbox {id} of {} on host {alias} is still open",
                    note.name
                )));
            }
        }
    }
    let remove_script: String = remove_folder_script(note.folder.as_str());
    let removed: HostCommandAnswer = match run_on_host_power_shell(
        host,
        alias,
        remove_script.as_str(),
        Option::None,
        REMOVE_FOLDER_DEADLINE_MS,
    ) {
        Ok(found) => found,
        Err(error) => return Err(error.message),
    };
    if removed.status != 0 || !removed.stdout.contains("FOLDER_GONE") {
        return Ok(Some(format!(
            "the attempt folder {} of {} on host {alias} could not be removed",
            note.folder, note.name
        )));
    }
    return Ok(Option::None);
}
