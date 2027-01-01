//! What:
//!     Holds what Hyper-V commands share with a Windows host:
//!     its folders and files,
//!     PowerShell quoting and failure words,
//!     the notes read and migrated,
//!     and the script removing a machine's deadline task.
//! Why:
//!     The Hyper-V listing and destroy both read the same notes,
//!     remove the same files and quote the same PowerShell,
//!     so this code stands in one place for both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-files.ts, host-note-files.ts, host-note.ts, host-note-json.ts and backend/hyper-v/scheduled-task.ts
//! ```

/// Declare the host paths,
/// PowerShell quoting and file operations.
mod host_files;
/// Declare the note shape and its JSON checks.
mod note_json;
/// Declare the note read and legacy move.
mod notes;
/// Declare the deadline task removal script.
mod scheduled_task;

/// Import the PowerShell quoting helper for host commands.
/// What:
///     `power_shell_quote` doubles single quotes inside outer quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     Commands of the listing and the destroy embed identifiers and paths in PowerShell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { powerShellSingleQuoted } from './backend/hyper-v/maker-identity.ts';
/// ```
pub(crate) use host_files::power_shell_quote;
/// Import the note file path builder and guarded removal.
/// What:
///     `note_file_path` names one attempt's note file,
///     and `remove_host_file` removes a file on the host when it stands.
///     Their sibling is today's `hostNotePath` and `removeHostFile`.
/// Why:
///     The listing's clean-up and the destroy remove an ended attempt's note at the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeHostFile } from './backend/hosts/host-files.ts';
/// ```
pub(crate) use host_files::{
    note_file_path,
    remove_host_file,
};
/// Import the note type and its state.
/// What:
///     `HostNote` holds the fields listing,
///     clean-up and destroy read,
///     and `NoteState` tells ready from making.
///     Their sibling is today's `HostNote`.
/// Why:
///     Both commands decide from the note which machine to look up and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostNote } from './backend/hosts/host-note-json.ts';
/// ```
pub(crate) use note_json::{
    HostNote,
    NoteState,
};
/// Import the note read and legacy move.
/// What:
///     `read_host_notes` reads every note file and the old notes file from one host command,
///     parses each whole note,
///     warns on damaged ones and moves old notes.
///     Its sibling is today's `readHostNotes`.
/// Why:
///     A listing and a destroy start from the notes standing on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes } from './backend/hosts/host-note.ts';
/// ```
pub(crate) use notes::read_host_notes;
/// Import the deadline task removal script.
/// What:
///     `remove_deadline_task_script` unregisters `mvm-deadline-<id>` quietly.
///     Its sibling is today's `removeDeadlineTaskScript`.
/// Why:
///     Ending a machine on the host also removes its deadline task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeDeadlineTaskScript } from './backend/hyper-v/scheduled-task.ts';
/// ```
pub(crate) use scheduled_task::remove_deadline_task_script;

/// Provider word this backend's sweep belongs to,
/// the backend kind word `hyper-v` in `package/mvm/cli/src/backend/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_PROVIDER = 'hyper-v';
/// ```
pub(crate) const HYPER_V_PROVIDER: &str = "hyper-v";
