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

/// Import the shared Mac shell quoting helper and note type.
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    posix_quote,
};

/// Import the host caller.
use crate::starting_programs_and_ssh::ssh_to_a_host::HostSsh;
/// Import the UTM settings reader.
use crate::utm::utm_on_a_mac::UtmSettings;
/// Import the attempt folder and key folder removal helpers.
use crate::utm::utm_on_a_mac::{
    assert_attempt_folder,
    remove_machine_key_folder,
};
/// Import the process record and folder checks.
use crate::utm::utm_on_a_mac::{
    folder_stands,
    read_mac_starter_process,
    read_maker_process,
    recorded_process_alive,
};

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
    let folder: String = assert_attempt_folder(&host.who, note.folder.as_str())?;
    let starter: Option<crate::utm::utm_on_a_mac::MakerProcess> =
        read_mac_starter_process(host, alias, folder.as_str())?;
    if let Some(record) = starter.as_ref() {
        let alive: bool =
            recorded_process_alive(host, alias, record.pid, record.started_at.as_str())?;
        if alive {
            return Ok(false);
        }
    }
    let maker: Option<crate::utm::utm_on_a_mac::MakerProcess> =
        read_maker_process(host, alias, folder.as_str())?;
    if let Some(record) = maker {
        let gone: bool = crate::utm::utm_on_a_mac::end_recorded_process(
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
    if folder_stands(host, alias, folder.as_str())? {
        let script: String = format!("rm -rf -- {}", posix_quote(folder.as_str()));
        let words: Vec<String> = vec![
            String::from("sh"),
            String::from("-c"),
            posix_quote(script.as_str()),
        ];
        let deadline_ms: u64 = host.settings.command_timeout_ms;
        if let Err(error) = crate::starting_programs_and_ssh::ssh_to_a_host::run_on_host(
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
