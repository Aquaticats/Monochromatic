//! What:
//!     Ends what one UTM note's identity names:
//!     the maker process,
//!     the UTM machine by UUID,
//!     the attempt folder and its launch agents,
//!     and proves folder and entry gone before removing the local key folder.
//! Why:
//!     A ready note whose machine UTM no longer lists is cleaned up before its note is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utm-end.ts
//! ```

/// Import the filesystem calls that remove one machine's local key folder.
/// What:
///     `std::fs::remove_dir_all` removes a folder and everything under it.
///     Its sibling `remove_file` removes one file only.
/// Why:
///     Ending a machine proven gone removes its own key folder on this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rm } from 'node:fs/promises';
/// ```
use std::fs;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's script answer check trims like JavaScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared Mac shell quoting helper,
/// host root folder reader and note type.
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    host_root_folder_for,
    note_file_path_for,
    posix_quote,
    remove_host_file,
};

/// Import the host caller.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostSsh,
    base64_encode,
};

/// Import the process record and folder checks.
use super::mac_process::{
    folder_stands,
    read_maker_process,
    run_mac_script,
};
/// Import the UTM list and the settings.
use super::utm_list::{
    UtmListRow,
    utm_list,
};
/// Import the UTM settings reader.
use crate::utm::utm_on_a_mac::UtmSettings;

/// Minutes a create may take between making a key folder and writing its note,
/// copied from `KEY_FOLDER_GRACE_MINUTES` in `package/mvm/cli/src/backend/utm/utm-ssh-keys.ts:40`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_FOLDER_GRACE_MINUTES = 15;
/// ```
const KEY_FOLDER_GRACE_MINUTES: u64 = 15;

/// Milliseconds in one minute,
/// copied from `MILLISECONDS_PER_MINUTE` in `package/mvm/cli/src/backend/utm/utm-ssh-keys.ts:34`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_MINUTE = 60_000;
/// ```
const MILLISECONDS_PER_MINUTE: u64 = 60_000;

/// Clear local key folders whose identifier no note names once each is older than any create can take.
/// What:
///     `pub(crate) fn clear_orphan_machine_key_folders` reads this computer's keys folder,
///     keeps unnamed folders younger than the grace period and removes older ones.
///     Its sibling is today's `clearOrphanMachineKeyFolders`.
/// Why:
///     Create makes a key before its note,
///     so a young folder can still belong to a create in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function clearOrphanMachineKeyFolders({ namedIds }) { ... }
/// ```
pub(crate) fn clear_orphan_machine_key_folders(
    settings: &UtmSettings,
    named_ids: &std::collections::HashSet<String>,
) -> Result<(), String> {
    let keys_root = settings.data_dir.join("keys");
    let entries = match fs::read_dir(keys_root.as_path()) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(());
            }
            return Err(error.to_string());
        }
    };
    let now_ms: u64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(span) => span.as_millis().try_into().unwrap_or(u64::MAX),
        Err(_error) => 0,
    };
    let grace_ms: u64 = KEY_FOLDER_GRACE_MINUTES * MILLISECONDS_PER_MINUTE;
    for item in entries {
        let entry = match item {
            Ok(found) => found,
            Err(error) => return Err(error.to_string()),
        };
        let file_type = match entry.file_type() {
            Ok(found) => found,
            Err(error) => return Err(error.to_string()),
        };
        if !file_type.is_dir() {
            continue;
        }
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if named_ids.contains(name.as_str()) {
            continue;
        }
        let folder = entry.path();
        let metadata = match fs::metadata(folder.as_path()) {
            Ok(found) => found,
            Err(error) => return Err(error.to_string()),
        };
        let modified_ms: u64 = match metadata
            .modified()
            .ok()
            .and_then(|when| return when.duration_since(std::time::UNIX_EPOCH).ok())
        {
            Some(span) => span.as_millis().try_into().unwrap_or(u64::MAX),
            None => 0,
        };
        if now_ms.saturating_sub(modified_ms) <= grace_ms {
            continue;
        }
        if let Err(error) = fs::remove_dir_all(folder.as_path())
            && error.kind() != std::io::ErrorKind::NotFound
        {
            return Err(error.to_string());
        }
    }
    return Ok(());
}

/// Refuse an attempt folder that does not lie directly below mvm's folder on the Mac.
/// What:
///     `pub(crate) fn assert_attempt_folder` checks the prefix and rejects a parent step.
///     Its sibling is today's `assertAttemptFolder`.
/// Why:
///     Clean-up removes only what mvm made under its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertAttemptFolder(folder) { const root = utmBaseFolder(); if (!folder.startsWith(`${root}/`) || folder.includes('/../') || folder.endsWith('/..')) throw new Error(...); return folder; }
/// ```
pub(crate) fn assert_attempt_folder(
    who: &monochromatic_who_asked_for_a_command::WhoAsked,
    folder: &str,
) -> Result<String, String> {
    let root: String = host_root_folder_for(who, HostOs::Macos);
    let prefix: String = format!("{root}/");
    if !folder.starts_with(prefix.as_str()) || folder.contains("/../") || folder.ends_with("/..") {
        return Err(format!(
            "the attempt folder \"{folder}\" does not lie below mvm's folder {root} on the Mac, so clean-up refuses to touch it"
        ));
    }
    return Ok(folder.to_owned());
}

/// End the maker process a Mac attempt folder records,
/// or wait until it is gone.
/// What:
///     `fn end_maker_process` answers whether a recorded maker is gone.
///     Its sibling is today's `endMakerProcess`.
/// Why:
///     A cut-off create may still make a machine until its maker process is ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endMakerProcess({ alias, folder }) { const maker = await readMakerProcess({ alias, folder, os: 'macos' }); if (maker === NO_MAKER_PROCESS) return true; ... }
/// ```
pub(crate) fn end_maker_process(
    host: &mut HostSsh,
    alias: &str,
    maker: Option<super::mac_process::MakerProcess>,
) -> Result<bool, String> {
    let Some(record) = maker else {
        return Ok(true);
    };
    let encoded: String = base64_encode(record.started_at.as_bytes());
    let script: String = format!(
        "pid={pid};\nstarted=\"$(printf %s {encoded} | base64 -d)\";\ncurrent=\"$(ps -p \"$pid\" -o lstart= 2>/dev/null | sed \"s/^ *//;s/ *$//\")\";\nif [ \"$current\" != \"$started\" ]; then printf GONE; exit 0; fi;\nkill -TERM \"$pid\" 2>/dev/null || true;\ni=0;\nwhile kill -0 \"$pid\" 2>/dev/null && [ \"$i\" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done;\nif kill -0 \"$pid\" 2>/dev/null; then kill -KILL \"$pid\" 2>/dev/null || true; sleep 0.2; fi;\nif kill -0 \"$pid\" 2>/dev/null; then printf LEFT; else printf GONE; fi",
        pid = record.pid,
    );
    let printed: String = run_mac_script(host, alias, script.as_str())?;
    return Ok(trim_javascript(printed.as_str()) == "GONE");
}

/// Remove one machine's key folder on this computer.
/// What:
///     `pub(crate) fn remove_machine_key_folder` removes `<dataDir>/keys/<uuid>` when it stands.
///     Its sibling is today's `removeMachineKeyFolder`.
/// Why:
///     Only after a machine and its folder are proven gone is its key folder removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeMachineKeyFolder({ uuid }) { await rm(machineKeyDir({ uuid }), { force: true, recursive: true }); }
/// ```
pub(crate) fn remove_machine_key_folder(
    settings: &UtmSettings,
    uuid: &str,
) -> Result<(), String> {
    let folder = settings.data_dir.join("keys").join(uuid);
    return match fs::remove_dir_all(folder.as_path()) {
        Ok(()) => Ok(()),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(());
            }
            return Err(error.to_string());
        }
    };
}

/// Remove a standing attempt folder on the Mac.
/// What:
///     `pub(crate) fn remove_attempt_folder` asks whether the folder stands and removes it with `rm -rf --` when it does.
///     Its sibling is today's `folderStands` plus `runMacScript({ script: 'rm -rf -- ...' })` pair.
/// Why:
///     Listing clean-up and destroy both remove only an attempt folder their note names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeAttemptFolder({ alias, folder }) { if (await folderStands({ alias, folder })) await runMacScript({ alias, script: `rm -rf -- ${posixQuote(folder)}` }); }
/// ```
pub(crate) fn remove_attempt_folder(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
) -> Result<(), String> {
    if folder_stands(host, alias, folder)? {
        let script: String = format!("rm -rf -- {}", posix_quote(folder));
        run_mac_script(host, alias, script.as_str())?;
    }
    return Ok(());
}

/// Remove the stop and delete launch agents of one UTM machine on the Mac.
/// What:
///     `pub(crate) fn remove_machine_launch_agents` boots out and deletes both `com.mvm.utm.*` agents for one identifier.
///     Its sibling is today's inline launch-agent script in `endUtmMachine`.
/// Why:
///     An ended machine leaves no launch agent that could stop or delete a later machine under the same identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeMachineLaunchAgents({ alias, uuid }) { await runMacScript({ alias, script: `uid="$(id -u)"\nfor kind in stop delete; do\n  label="com.mvm.utm.$kind.${uuid}"\n  ...\ndone` }); }
/// ```
pub(crate) fn remove_machine_launch_agents(
    host: &mut HostSsh,
    alias: &str,
    uuid: &str,
) -> Result<(), String> {
    let script: String = format!(
        "uid=\"$(id -u)\"\nfor kind in stop delete; do\n  label=\"com.mvm.utm.$kind.{uuid}\"\n  plist=\"$HOME/Library/LaunchAgents/$label.plist\"\n  launchctl bootout \"gui/$uid/$label\" 2>/dev/null || true\n  rm -f -- \"$plist\"\ndone"
    );
    run_mac_script(host, alias, script.as_str())?;
    return Ok(());
}

/// Remove one note file from the Mac.
/// What:
///     `pub(crate) fn remove_note_file` deletes `<root>/notes/<attempt>.json`.
///     Its sibling is today's `removeHostNote`.
/// Why:
///     A note whose machine clean-up proved gone is removed from the notes folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeHostNote({ alias, attempt, os }) { await removeHostFile({ alias, os, path: hostNotePath({ attempt, os }) }); }
/// ```
pub(crate) fn remove_note_file(
    host: &mut HostSsh,
    alias: &str,
    attempt: &str,
) -> Result<(), String> {
    let path: String = note_file_path_for(&host.who, HostOs::Macos, attempt);
    return remove_host_file(host, alias, HostOs::Macos, path.as_str());
}

/// End one UTM machine a note names and prove nothing remains.
/// What:
///     `pub(crate) fn end_utm_machine` ends the maker,
///     asks UTM's list and keeps a listed machine,
///     removes the attempt folder and launch agents,
///     asks UTM's list and the folder again,
///     and removes the local key folder only when both are gone.
///     Its sibling is today's `endUtmMachine` with `tidy: true`.
/// Why:
///     A note is removed only after clean-up proves its machine gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endUtmMachine({ alias, note, tidy: true }) { ... }
/// ```
pub(crate) fn end_utm_machine(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    note: &HostNote,
) -> Result<bool, String> {
    let folder: String = assert_attempt_folder(&host.who, note.folder.as_str())?;
    let uuid: Option<&str> = note.machine_id.as_deref();
    let maker: Option<super::mac_process::MakerProcess> =
        read_maker_process(host, alias, folder.as_str())?;
    if let Some(id) = uuid {
        let rows: Vec<UtmListRow> = utm_list(host, alias, settings)?;
        if rows.iter().any(|row| return row.uuid == id) {
            return Ok(false);
        }
    }
    if !end_maker_process(host, alias, maker)? {
        return Ok(false);
    }
    remove_attempt_folder(host, alias, folder.as_str())?;
    if let Some(id) = uuid {
        remove_machine_launch_agents(host, alias, id)?;
    }
    let after: Vec<UtmListRow> = utm_list(host, alias, settings)?;
    let still_listed: bool = match uuid {
        Some(id) => after.iter().any(|row| return row.uuid == id),
        None => false,
    };
    let folder_left: bool = folder_stands(host, alias, folder.as_str())?;
    if still_listed || folder_left {
        return Ok(false);
    }
    if let Some(id) = uuid {
        remove_machine_key_folder(settings, id)?;
    }
    return Ok(true);
}
