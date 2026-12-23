//! Choosing the next file number and deleting older files after a rewrite.

/// What:
/// imports `` so rewrite files can reach the shared types and helpers it names.
use crate::appended_records::{
    parse_file_name,
};
/// What:
/// imports `std::io` so rewrite files can reach the shared types and helpers it names.
use std::io;
/// What:
/// imports `super::traits::CacheFolder` so rewrite files can reach the shared types and helpers it names.
use super::traits::CacheFolder;
/// What:
/// imports `` so rewrite files can reach the shared types and helpers it names.
use super::opening::{
    OwnFileSlot,
    is_own_name,
};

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
    let mut highest: u64 = slot.next_file_number.saturating_sub(1).max(slot.file_number);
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
        if slot.protected_files.iter().any(|name| return name == &entry.name) {
            continue;
        }
        if let Err(error) = folder.delete(entry.name.as_os_str()) {
            tracing::warn!(?error, name = %entry.name.to_string_lossy(), "could not delete an older cache file");
        }
    }
}
