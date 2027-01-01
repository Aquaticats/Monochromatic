//! What:
//!     Answers the state of every noted machine on one Mac and clears ready starter notes
//!     whose attempt folder is gone or whose starter process no longer runs.
//! Why:
//!     Starter machines are read from their process record while Linux machines are read from UTM's list,
//!     and a gone starter's note is removed once clean-up proves nothing remains.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utm-mac-listing-states.ts
//! ```

/// Import the set of starter attempts.
/// What:
///     `HashSet` answers membership in constant expected time.
///     Its sibling `Vec` would scan each note.
/// Why:
///     Each note asks whether mvm's own starter runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = new Set();
/// ```
use std::collections::HashSet;

/// Import the shared host file operations and paths.
use crate::host_notes_and_files::host_files::{
    HostOs,
    host_root_folder,
    note_path,
    notes_folder_path,
    remove_host_file,
};
/// Import the shared note type and state.
use crate::host_notes_and_files::note_json::{
    HostNote,
    NoteState,
};
/// Import the shared state answer type.
use crate::host_notes_and_files::state_answer::StateAnswer;
/// Import the host caller.
use crate::ssh_to_a_host::HostSsh;

/// Import the starter ending and state checks.
use super::mac_end::end_mac_machine;
/// Import the folder and process checks.
use super::mac_process::{
    folder_stands,
    is_mac_starter_note,
    read_mac_starter_process,
    recorded_process_alive,
};
/// Import the UTM list and its row type.
use super::utm_list::{
    UtmListRow,
    utm_list,
};
/// Import the UTM settings reader.
use super::utm_settings::UtmSettings;

/// Map one UTM status word to mvm's state word.
/// What:
///     `fn state_of_utm_status` answers `running` for `started`,
/// `stopped` for `stopped` and `ended` otherwise.
///     Its sibling is today's `stateOfUtmStatus`.
/// Why:
///     Only these three words matter to the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateOfUtmStatus(status) { if (status === 'started') return 'running'; if (status === 'stopped') return 'stopped'; return 'ended'; }
/// ```
fn state_of_utm_status(status: &str) -> &'static str {
    if status == "started" {
        return "running";
    }
    if status == "stopped" {
        return "stopped";
    }
    return "ended";
}

/// Ask UTM once and read every note's state.
/// What:
///     `pub(super) fn ask_utm_and_mac_machine_states` reads starter states from their process and folder,
///     and Linux notes from UTM's list asked only when a note is not the starter's.
///     Its sibling is today's `askUtmAndMacMachineStates`.
/// Why:
///     One list call answers every Linux note,
///     and a starter machine UTM never lists still reads truthfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askUtmAndMacMachineStates({ alias, notes }) { ... }
/// ```
pub(super) fn ask_utm_and_mac_machine_states(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    notes: &[HostNote],
) -> Result<Vec<StateAnswer>, String> {
    let mut started: HashSet<String> = HashSet::new();
    for note in notes {
        if is_mac_starter_note(note.folder.as_str()) {
            started.insert(note.attempt.clone());
        }
    }
    let rows: Vec<UtmListRow> = if notes
        .iter()
        .any(|note| return !started.contains(note.attempt.as_str()))
    {
        utm_list(host, alias, settings)?
    } else {
        Vec::new()
    };
    let mut by_uuid: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (index, row) in rows.iter().enumerate() {
        by_uuid.insert(row.uuid.clone(), index);
    }
    let mut answers: Vec<StateAnswer> = Vec::new();
    for note in notes {
        if note.state == NoteState::Making {
            continue;
        }
        if started.contains(note.attempt.as_str()) {
            if !folder_stands(host, alias, note.folder.as_str())? {
                answers.push(StateAnswer {
                    attempt: note.attempt.clone(),
                    state: String::from("ended"),
                });
                continue;
            }
            let starter: Option<super::mac_process::MakerProcess> =
                read_mac_starter_process(host, alias, note.folder.as_str())?;
            let Some(record) = starter else {
                answers.push(StateAnswer {
                    attempt: note.attempt.clone(),
                    state: String::from("stopped"),
                });
                continue;
            };
            let alive: bool =
                recorded_process_alive(host, alias, record.pid, record.started_at.as_str())?;
            answers.push(StateAnswer {
                attempt: note.attempt.clone(),
                state: if alive {
                    String::from("running")
                } else {
                    String::from("stopped")
                },
            });
            continue;
        }
        let state: String = match note.machine_id.as_deref() {
            Some(id) => match by_uuid.get(id) {
                Some(index) => String::from(state_of_utm_status(rows[*index].status.as_str())),
                None => String::from("ended"),
            },
            None => String::from("ended"),
        };
        answers.push(StateAnswer {
            attempt: note.attempt.clone(),
            state,
        });
    }
    return Ok(answers);
}

/// Remove one note file from the Mac.
/// What:
///     `pub(super) fn remove_note_file` deletes `<root>/notes/<attempt>.json`.
///     Its sibling is today's `removeHostNote`.
/// Why:
///     A note whose machine clean-up proved gone is removed from the notes folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeHostNote({ alias, attempt, os }) { await removeHostFile({ alias, os, path: hostNotePath({ attempt, os }) }); }
/// ```
pub(super) fn remove_note_file(
    host: &mut HostSsh,
    alias: &str,
    attempt: &str,
) -> Result<(), String> {
    let root: String = host_root_folder(HostOs::Macos);
    let folder: String = notes_folder_path(root.as_str());
    let path: String = note_path(folder.as_str(), attempt);
    return remove_host_file(host, alias, HostOs::Macos, path.as_str());
}

/// Clear ready starter notes whose folder is gone or whose starter process no longer runs.
/// What:
///     `pub(super) fn clear_gone_mac_notes` ends each such machine and removes its note only when clean-up proves it gone.
///     Its sibling is today's `clearGoneMacNotes`.
/// Why:
///     A starter gone before its delete-after time leaves its note behind until the next listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function clearGoneMacNotes({ alias, notes }) { ... }
/// ```
pub(super) fn clear_gone_mac_notes(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    notes: &[HostNote],
) -> Result<(), String> {
    for note in notes {
        if note.state != NoteState::Ready || note.machine_id.is_none() {
            continue;
        }
        if !is_mac_starter_note(note.folder.as_str()) {
            continue;
        }
        let there: bool = folder_stands(host, alias, note.folder.as_str())?;
        let mut starter_alive: bool = false;
        if there {
            let starter: Option<super::mac_process::MakerProcess> =
                read_mac_starter_process(host, alias, note.folder.as_str())?;
            if let Some(record) = starter {
                starter_alive =
                    recorded_process_alive(host, alias, record.pid, record.started_at.as_str())?;
            }
        }
        if there && starter_alive {
            continue;
        }
        let gone: bool = end_mac_machine(host, alias, settings, note)?;
        if gone {
            remove_note_file(host, alias, note.attempt.as_str())?;
        }
    }
    return Ok(());
}
