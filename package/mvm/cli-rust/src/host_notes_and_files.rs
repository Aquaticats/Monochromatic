//! What:
//!     Holds the host note shape and the file operations and command words that
//!     Hyper-V and UTM both read over SSH.
//! Why:
//!     Both host backends read and clear the same note files,
//!     so one module words their paths,
//!     parses their JSON and moves an old notes file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/{host-files,host-note-files,host-note,host-note-json,host-note-damaged}.ts
//! ```

/// Declare the words that select a host and print a refusal.
pub(crate) mod host_backend_words;
/// Declare the host file paths,
/// quoting and file operations for Windows and the Mac.
pub(crate) mod host_files;
/// Declare the note JSON shape and its damaged-file warnings.
pub(crate) mod note_json;
/// Declare the note reading and legacy note move.
pub(crate) mod notes;
/// Declare one machine's state answer matched to its note's attempt.
pub(crate) mod state_answer;
