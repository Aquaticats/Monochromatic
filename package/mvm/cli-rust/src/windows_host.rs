//! What:
//!     The files and notes one Hyper-V host keeps under mvm's folder,
//!     with the PowerShell calls that read and write them.
//! Why:
//!     `list` reads notes and the command runner reads a machine's note and marker from the same place,
//!     so both share one reader and one writer instead of a copy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-files.ts, host-note-json.ts and host-note.ts
//! ```

/// Declare the host folder paths,
/// quoting and file operations.
/// What:
///     `host_files` holds the root folder,
///     quoting,
///     PowerShell script encodings and the create and remove file commands.
///     Its sibling is the note reader in `notes`.
/// Why:
///     Notes and the command runner's marker file live in the same host folder.
pub(crate) mod host_files;
/// Declare one note's fields,
/// parse checks and JSON text.
/// What:
///     `note_json` holds `HostNote`,
/// `NoteState` and the parsers of one note file and the old notes file.
///     Its sibling is the folder's reader and writer commands.
/// Why:
///     Both reading notes and finding a machine's ready note judge a note whole the same way.
pub(crate) mod note_json;
/// Declare the one host command that reads every note and moves old notes.
/// What:
///     `notes` holds `read_host_notes`,
/// which reads all note text in one PowerShell call.
///     Its sibling is this module's note shape and host file helpers.
/// Why:
///     The listing and the command runner both read the notes before asking a machine anything.
pub(crate) mod notes;
