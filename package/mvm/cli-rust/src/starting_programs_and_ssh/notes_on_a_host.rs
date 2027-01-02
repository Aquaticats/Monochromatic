//! What:
//!     Reads the notes every host backend keeps for its machines,
//!     moves an old single notes file into files of their own,
//!     and holds the host paths and PowerShell helpers both backends use.
//! Why:
//!     Hyper-V and Windows Sandbox note their machines on the same Windows computer in the same folder,
//!     so one module reads them and one keeps the paths and quoting they share.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-files.ts, host-note-files.ts and host-note.ts
//! ```

/// Declare the host file paths and PowerShell helpers.
#[path = "host_files.rs"]
mod host_files;
/// Declare the note JSON checks and warnings.
#[path = "note_json.rs"]
mod note_json;
/// Declare the note read and legacy move.
#[path = "notes.rs"]
mod notes;

/// Export the host file paths and PowerShell helpers.
/// What:
///     `host_root_folder`,
/// `host_folder_child_path`,
/// `note_file_path` and `power_shell_quote` name and quote paths on the host,
///     `host_file_read_failure_detail` words a failed file read,
///     and `remove_host_file` and `read_host_text` read and change one file.
///     Their sibling is today's `host-files.ts`.
/// Why:
///     Both host backends build the same paths,
///     quotes and failure sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { hostRootFolder, hostFolderChildPath, powerShellQuote, ... } from './backend/hosts/host-files.ts';
/// ```
pub(crate) use host_files::{
    HostOs,
    folder_of,
    host_folder_child_path,
    host_root_folder,
    host_root_folder_for,
    note_file_path,
    note_file_path_for,
    posix_quote,
    power_shell_quote,
    read_host_text,
    remove_host_file,
};
/// Export the note types and its states.
/// What:
///     `HostNote` holds one whole note and `NoteState` tells ready from making.
///     Their sibling is today's `host-note-json.ts`.
/// Why:
///     A backend lists the notes this reader parses and names damaged ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { HostNote } from './backend/hosts/host-note-json.ts';
/// ```
pub(crate) use note_json::{
    HostNote,
    NoteState,
};
/// Export the note read and legacy move.
/// What:
///     `read_host_notes` reads every note file and moves the old single notes file in one command.
///     Its sibling is today's `readHostNotes`.
/// Why:
///     Every host backend lists the notes this reader answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { readHostNotes } from './backend/hosts/host-note.ts';
/// ```
pub(crate) use notes::read_host_notes;

/// One machine's state answer matched to its note's attempt.
/// What:
///     `StateAnswer` holds the attempt identifier and one state word.
///     Its sibling is today's `HostMachineStateAnswer`.
/// Why:
///     The listing prints the answer for a note by its attempt,
/// and Hyper-V's clean-up clears ended ready notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostMachineStateAnswer = { attempt: string; state: 'running' | 'stopped' | 'ended' };
/// ```
pub(crate) struct StateAnswer {
    /// Attempt identifier the answer belongs to.
    pub(crate) attempt: String,
    /// State word today's backend reports.
    pub(crate) state: String,
}

/// Find the note a machine name names among the notes of one host.
/// What:
///     `pub(crate) fn noted_machine_by_name` answers the first note whose name matches,
///     or today's refusal saying no note matches.
///     Its sibling is today's `findNotedMachine` with `by: 'name'`.
/// Why:
///     A command names a machine by its note's name and must refuse an unknown name before acting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = notes.find((note) => note.name === word); if (found === undefined) throw new Error(`no machine recorded in mvm's notes on this host matches name ${word}; nothing is ended, and a machine UTM lists under that name without a note is somebody else's`); return found;
/// ```
pub(crate) fn noted_machine_by_name<'notes>(
    notes: &'notes [HostNote],
    word: &str,
) -> Result<&'notes HostNote, String> {
    let mut found: Option<&HostNote> = Option::None;
    for note in notes {
        if note.name == word {
            found = Some(note);
            break;
        }
    }
    let Some(note) = found else {
        return Err(format!(
            "no machine recorded in mvm's notes on this host matches name {word}; nothing is ended, and a machine UTM lists under that name without a note is somebody else's"
        ));
    };
    return Ok(note);
}
