//! Choosing the next file number and deleting older files after a rewrite.

/// What:
/// imports `` so rewrite files can reach the shared types and helpers it names.
use super::opening::{
    OwnFileSlot,
    is_own_name,
};
/// What:
/// imports `super::traits::CacheFolder` so rewrite files can reach the shared types and helpers it names.
use super::traits::CacheFolder;
/// What:
/// imports `` so rewrite files can reach the shared types and helpers it names.
use crate::appended_records::parse_file_name;
/// Import the check of a file's start.
/// What:
///     `start_is_current` says whether this version wrote the file.
/// Why:
///     A rewrite deletes only such files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startIsCurrent } from "../appended_records";
/// ```
use crate::appended_records::start_is_current;
/// What:
/// imports `std::io` so rewrite files can reach the shared types and helpers it names.
use std::io;

/// What:
/// `pub(crate) fn next_unused_number(...)` lists the folder and picks a number above every own file of this kind.
/// Why:
/// the trait gives the new file its final name,
/// and that name must not exist yet on Android or desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextUnusedNumber(folder, slot, installation) { ... }
/// ```
pub(crate) fn next_unused_number(
    folder: &dyn CacheFolder,
    slot: &OwnFileSlot,
    installation: u64,
) -> io::Result<u64> {
    let mut highest: u64 = slot
        .next_file_number
        .saturating_sub(1)
        .max(slot.file_number);
    if let Ok(entries) = folder.list() {
        for entry in entries {
            let Some(parsed) = parse_file_name(entry.name.as_os_str()) else {
                continue;
            };
            if parsed.kind == slot.kind && parsed.installation_number == installation {
                highest = highest.max(parsed.file_number);
            }
        }
    }
    return Ok(highest + 1);
}

/// What:
/// `pub(crate) fn delete_older(...)` removes this installation's older readable files after a rewrite.
/// Why:
/// an older file goes only after the new one was written and read back,
/// while protected damaged or newer files stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteOlder(folder, slot, installation, newNumber) { ... }
/// ```
pub(crate) fn delete_older(
    folder: &dyn CacheFolder,
    slot: &OwnFileSlot,
    installation: u64,
    new_number: u64,
) {
    let entries = match folder.list() {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(?error, "could not list the cache folder after a rewrite");
            return;
        }
    };
    for entry in entries {
        if !is_own_name(entry.name.as_os_str(), installation, slot.kind) {
            continue;
        }
        let Some(parsed) = parse_file_name(entry.name.as_os_str()) else {
            continue;
        };
        if parsed.file_number >= new_number {
            continue;
        }
        if slot
            .protected_files
            .iter()
            .any(|name| return name == &entry.name)
        {
            continue;
        }
        // An earlier launch protected what it could not read, and this one may not have opened it:
        // only a file whose start says this version wrote it goes.
        let ours: io::Result<bool> = folder
            .open_for_read(entry.name.as_os_str())
            .and_then(|file| return start_is_current(file.as_ref()));
        if !matches!(ours, Ok(true)) {
            continue;
        }
        if let Err(error) = folder.delete(entry.name.as_os_str()) {
            tracing::warn!(?error, name = %entry.name.to_string_lossy(), "could not delete an older cache file");
        }
    }
}
