//! What:
//!     Ends a Mac starter machine a ready note names,
//!     removes its attempt folder and local key folder,
//!     and proves folder and starter process gone.
//! Why:
//!     A starter note whose folder is gone or whose starter is no longer alive is cleaned up while listing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utm-mac-end.ts
//! ```

/// Import the shared Mac shell quoting helper.
use crate::host_notes_and_files::host_files::posix_quote;

/// Import the shared note type.
use crate::host_notes_and_files::note_json::HostNote;

/// Import the process record and folder checks.
use super::mac_process::{
    folder_stands,
    read_mac_starter_process,
    read_maker_process,
    recorded_process_alive,
};
/// Import the attempt folder and key folder removal helpers.
use super::utm_end::{
    assert_attempt_folder,
    remove_machine_key_folder,
};
/// Import the UTM settings reader.
use super::utm_settings::UtmSettings;
/// Import the host caller.
use crate::ssh_to_a_host::HostSsh;

/// End one starter machine a note names and prove its folder and starter gone.
/// What:
///     `pub(super) fn end_mac_machine` ends any maker process,
///     removes a standing attempt folder,
///     checks the starter process and folder are gone,
///     and removes the local key folder only then.
///     Its sibling is today's `endMacMachine` for the cases listing reaches.
/// Why:
///     A ready starter note whose starter or folder is gone is removed only after clean-up proves nothing remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endMacMachine({ alias, note }) { ... }
/// ```
pub(super) fn end_mac_machine(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    note: &HostNote,
) -> Result<bool, String> {
    let folder: String = assert_attempt_folder(note.folder.as_str())?;
    let maker: Option<super::mac_process::MakerProcess> =
        read_maker_process(host, alias, folder.as_str())?;
    if let Some(record) = maker {
        let gone: bool = super::mac_process::end_recorded_process(
            host,
            alias,
            record.pid,
            record.started_at.as_str(),
            50,
        )?;
        if !gone {
            return Ok(false);
        }
    }
    let starter: Option<super::mac_process::MakerProcess> =
        read_mac_starter_process(host, alias, folder.as_str())?;
    if let Some(record) = starter.as_ref() {
        let alive: bool =
            recorded_process_alive(host, alias, record.pid, record.started_at.as_str())?;
        if alive {
            return Ok(false);
        }
    }
    if folder_stands(host, alias, folder.as_str())? {
        let script: String = format!("rm -rf -- {}", posix_quote(folder.as_str()));
        let words: Vec<String> = vec![
            String::from("sh"),
            String::from("-c"),
            posix_quote(script.as_str()),
        ];
        let deadline_ms: u64 = host.settings.command_timeout_ms;
        if let Err(error) = crate::ssh_to_a_host::run_on_host(
            host,
            alias,
            words.as_slice(),
            Option::None,
            deadline_ms,
        ) {
            return Err(error.message);
        }
    }
    let folder_left: bool = folder_stands(host, alias, folder.as_str())?;
    let starter_left: bool = match starter.as_ref() {
        Some(record) => {
            recorded_process_alive(host, alias, record.pid, record.started_at.as_str())?
        }
        None => false,
    };
    if folder_left || starter_left {
        return Ok(false);
    }
    if let Some(id) = note.machine_id.as_deref() {
        remove_machine_key_folder(settings, id)?;
    }
    return Ok(true);
}
