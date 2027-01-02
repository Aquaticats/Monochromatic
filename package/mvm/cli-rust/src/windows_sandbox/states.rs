//! What:
//!     Asks the Windows host once which sandboxes are open and maps each Windows Sandbox note to running or ended.
//! Why:
//!     A ready note's sandbox is running when its identity is open,
//!     and a making note's is running only when its attempt folder's identity file names an open sandbox.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/end-sandbox.ts: askSandboxStates and sandboxIdOfNote
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims the identity file's text the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const id = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared note types and state answer.
/// What:
///     `HostNote` holds one note,
/// `NoteState` tells ready from making and `StateAnswer` holds one state answer.
///     Their sibling is today's `HostNote` and `HostMachineStateAnswer`.
/// Why:
///     The state question maps each note of this backend to one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostNote } from '../hosts/host-note-json.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    NoteState,
    StateAnswer,
    host_root_folder_for,
    read_host_text,
};

/// Import the host caller.
/// What:
///     `HostSsh` holds settings and warnings for this listing.
///     Its sibling is today's module-level SSH settings.
/// Why:
///     The state question runs its host commands through this caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { } from '../hosts/ssh-command-run.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::HostSsh;

/// Import the open-sandbox identifier list.
/// What:
///     `list_open_sandboxes` asks the host for open identifiers.
///     Its sibling is today's `listOpenSandboxes`.
/// Why:
///     One host list call answers which sandbox identities are open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listOpenSandboxes } from './end-sandbox.ts';
/// ```
use super::sandbox_identifiers::list_open_sandboxes;

/// Import the sandbox task helpers.
/// What:
///     `sandbox_id_path` names a note's identity file,
/// `winapp_path` names winapp on the host and `state_task_name` builds the temporary task name.
///     Their sibling is today's `power-shell.ts`.
/// Why:
///     The state question needs those paths and that task name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sandboxIdPath, winappPath } from './power-shell.ts';
/// ```
use super::sandbox_task::{
    sandbox_id_path,
    state_task_name,
    winapp_path,
};

/// Backend word of the notes this state question answers,
/// copied from `backend: 'windows-sandbox'` in `package/mvm/cli/src/backend/windows-sandbox/index.ts:41`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_SANDBOX_BACKEND = 'windows-sandbox';
/// ```
const WINDOWS_SANDBOX_BACKEND: &str = "windows-sandbox";

/// Reads the sandbox identity a note names.
/// What:
///     `fn sandbox_id_of_note` answers a ready note's machine identifier or trims the attempt folder's identity file,
///     answering nothing when the file is absent or empty.
///     Its sibling is today's `sandboxIdOfNote`.
/// Why:
///     A making note has no machine identifier until its identity file is read,
///     and the destroy and the state question both need the identity it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sandboxIdOfNote({ alias, note }) { if (note.state === 'ready') return note.machineId; const id = (await readHostText({ alias, os: 'windows', path: sandboxIdPath(note.folder) })).trim(); return (id === '') ? NO_SANDBOX_ID : id; }
/// ```
pub(crate) fn sandbox_id_of_note(
    host: &mut HostSsh,
    alias: &str,
    note: &HostNote,
) -> Result<Option<String>, String> {
    if note.state == NoteState::Ready {
        return Ok(note.machine_id.clone());
    }
    let path: String = sandbox_id_path(note.folder.as_str());
    let text: String = read_host_text(host, alias, HostOs::Windows, path.as_str())?;
    let trimmed: String = trim_javascript(text.as_str()).to_owned();
    if trimmed.is_empty() {
        return Ok(Option::None);
    }
    return Ok(Some(trimmed));
}

/// Asks the host once for the open sandboxes and maps each Windows Sandbox note to running or ended.
/// What:
///     `pub(super) fn ask_sandbox_states` lists the open identifiers,
///     then answers one state per Windows Sandbox note in the caller's order.
///     Its sibling is today's `askSandboxStates`.
/// Why:
///     The listing prints these states and any note of another backend keeps today's fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askSandboxStates({ alias, notes, winapp }) { const open = await listOpenSandboxes({ alias, folder: hostRootFolder('windows'), taskName: `mvm-sbx-state-${shortRandomId()}`, winapp }); const sandboxNotes = notes.filter((note) => note.backend === 'windows-sandbox'); return await Promise.all(sandboxNotes.map(async (note) => { const id = await sandboxIdOfNote({ alias, note }); return { attempt: note.attempt, state: (typeof id === 'string' && open.includes(id)) ? 'running' : 'ended' }; })); }
/// ```
pub(super) fn ask_sandbox_states(
    host: &mut HostSsh,
    alias: &str,
    notes: &[HostNote],
) -> Result<Vec<StateAnswer>, String> {
    let root: String = host_root_folder_for(&host.who, HostOs::Windows);
    let winapp: String = winapp_path(root.as_str());
    let task_name: String = state_task_name();
    let open: Vec<String> = list_open_sandboxes(
        host,
        alias,
        root.as_str(),
        task_name.as_str(),
        winapp.as_str(),
    )?;
    let mut answers: Vec<StateAnswer> = Vec::new();
    for note in notes {
        if note.backend != WINDOWS_SANDBOX_BACKEND {
            continue;
        }
        let id: Option<String> = sandbox_id_of_note(host, alias, note)?;
        // What: whether an identity note names is one of the open sandboxes.
        // Why:  only an open identity is a running sandbox.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const running = (typeof id === 'string') && open.includes(id);
        // ```
        let mut running: bool = false;
        if let Some(found) = id.as_ref() {
            for held in open.iter() {
                if held == found {
                    running = true;
                    break;
                }
            }
        }
        let state: String = if running {
            String::from("running")
        } else {
            String::from("ended")
        };
        answers.push(StateAnswer {
            attempt: note.attempt.clone(),
            state,
        });
    }
    return Ok(answers);
}
