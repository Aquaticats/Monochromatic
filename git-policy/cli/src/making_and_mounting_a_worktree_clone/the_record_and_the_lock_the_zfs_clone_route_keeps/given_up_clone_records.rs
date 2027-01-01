//! What:
//!  Where the records of a clone that `git worktree add` gave up are kept,
//!  and whether a dataset is one of those clones.
//! Why:
//!  A clone the frozen proof refused is not looked through while the person waits (issue 7310):
//!  the add sets it aside and goes on,
//!  and the commit service examines and removes it later.
//!  The add writes the records,
//!  the service reads them,
//!  and the notices and a later add at the same name ask about them,
//!  so their place is named once,
//!  here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = givenUpClones(commonDir); // [{ key, folder, record }]
//! ```

/// Import the record of one add.
/// What:
///     `BindingRecord` is the parsed form of one `<slot>.binding` file.
/// Why:
///     A clone given up keeps the binding as it stood,
///     which names the clone and its origin snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BindingRecord } from './binding_record';
/// ```
use super::binding_record::BindingRecord;
/// Import the reading of one binding.
/// What:
///     `read_binding` reads `<slot>.binding` of one folder.
/// Why:
///     Each given-up folder holds its binding under its own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBinding } from './record_publication';
/// ```
use super::record_publication::read_binding;
/// Import the folder the records of every slot live in.
/// What:
///     `home_folder` answers `<common git folder>/.../worktree-clones/v1`.
/// Why:
///     The given-up folder is a folder of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homeFolder } from './registration_home';
/// ```
use super::registration_home::{
    binding_name,
    home_folder,
};
/// Import the number ZFS gives one dataset.
/// What:
///     `DatasetGuid` wraps that number so it is not mixed with other numbers.
/// Why:
///     It is what makes the name of one given-up clone unlike every other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatasetGuid } from '../receipts/dataset_guid';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// Import the standard path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one,
///     both from Rust's standard library.
/// Why:
///     The folders named here are built from the common Git directory's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The folder of the record folder that holds one folder for each clone given up.
pub(crate) const GIVEN_UP_FOLDER: &str = "given-up-clones";

/// What:
///     One clone an add gave up and the service has not removed yet.
///     `String` (an owned text,
///     not the borrowed `&str`) is the name its records are filed under,
///     `PathBuf` the folder that holds them.
/// Why:
///     The service takes one of these at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GivenUpClone = { key: string; folder: string; record: BindingRecord };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GivenUpClone {
    /// The name the clone's records are filed under,
    /// which is also the slot name the clone is mounted at while it is examined.
    pub(crate) key: String,
    /// The folder that holds those records.
    pub(crate) folder: PathBuf,
    /// The add's binding as it stood when the clone was given up.
    pub(crate) record: BindingRecord,
}

/// The folder that holds every given-up clone's folder.
pub(crate) fn given_up_folder(common_dir: &Path) -> PathBuf {
    // `join` answers a new owned path one name below the record folder.
    return home_folder(common_dir).join(GIVEN_UP_FOLDER);
}

/// What:
///     `format!` builds a new owned `String` from a pattern,
///     like a TypeScript template string.
///     `file_name` is the dataset's number written in decimal digits.
/// Why:
///     The name is a slot name the root handler accepts,
///     lowercase letters,
///     digits and hyphens,
///     and no worktree of a person is named after a dataset's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const givenUpKey = (guid: DatasetGuid) => `given-up-${guid}`;
/// ```
pub(crate) fn given_up_key(guid: DatasetGuid) -> String {
    return format!("given-up-{}", guid.file_name());
}

/// What:
///     The name one given-up clone's records are filed under.
/// Why:
///     A listing is sorted by that name so two passes take the clones alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyOfAGivenUpClone = (one: GivenUpClone) => one.key;
/// ```
fn key_of_a_given_up_clone(one: &GivenUpClone) -> String {
    return one.key.clone();
}

/// What:
///     `Vec<GivenUpClone>` is a growable array of them,
///     like `GivenUpClone[]`.
///     A folder whose binding cannot be read is left out.
/// Why:
///     The add writes the binding last,
///     so a folder without one is still being written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function givenUpClones(commonDir: string): GivenUpClone[]
/// ```
pub(crate) fn given_up_clones(common_dir: &Path) -> Vec<GivenUpClone> {
    // `&` lends the path.
    // `read_dir` answers `Err` when the folder does not stand,
    // and `let ... else` takes the early return then.
    let Ok(listing) = std::fs::read_dir(given_up_folder(common_dir)) else {
        // `Vec::new()` is an empty array.
        return Vec::new();
    };
    // `mut` lets the array grow.
    let mut found: Vec<GivenUpClone> = Vec::new();
    // `flatten` skips the entries that could not be read.
    for entry in listing.flatten() {
        // `into_string` turns the file name into text and answers `Err` for one that is not UTF-8.
        let Ok(key) = entry.file_name().into_string() else {
            continue;
        };
        // `path` is the entry's whole path,
        // an owned value.
        let folder: PathBuf = entry.path();
        // `&folder` and `&key` lend both to the reader.
        let Ok(record) = read_binding(&folder, &key) else {
            continue;
        };
        // `push` appends one element.
        found.push(GivenUpClone {
            key,
            folder,
            record,
        });
    }
    // `key_of_a_given_up_clone` copies the text the sort compares by.
    // The order is by name so two passes take them alike.
    found.sort_by_key(key_of_a_given_up_clone);
    // Hand back the array.
    return found;
}

/// What:
///     A folder of the set-aside copies whose binding cannot be read,
///     with the sentence saying why.
/// Why:
///     `doctor` must name such a folder,
///     or its clone stays on the pool for ever with nobody saying so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWithoutReadableRecord = { folder: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FolderWithoutReadableRecord {
    /// The folder that holds the copy's records.
    pub(crate) folder: PathBuf,
    /// The refusal of the binding file,
    /// which also names that file.
    pub(crate) reason: String,
}

/// What:
///     The folder that holds one copy's records,
///     which the listing sorts by.
/// Why:
///     Two passes over the unreadable folders take them in the same order a person can compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderOfAnUnreadableClone = (one: FolderWithoutReadableRecord) => one.folder;
/// ```
fn folder_of_an_unreadable_clone(one: &FolderWithoutReadableRecord) -> PathBuf {
    return one.folder.clone();
}

/// What:
///     Every folder of the set-aside copies that `given_up_clones` passes over
///     because its binding cannot be read.
/// Why:
///     The add writes the binding last,
///     and a folder left with no readable binding keeps its clone on the pool;
///     `doctor` names each so a person can look or remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function givenUpFoldersWithoutAReadableRecord(commonDir: string): FolderWithoutReadableRecord[]
/// ```
pub(crate) fn given_up_folders_without_a_readable_record(
    common_dir: &Path
) -> Vec<FolderWithoutReadableRecord> {
    let Ok(listing) = std::fs::read_dir(given_up_folder(common_dir)) else {
        return Vec::new();
    };
    // `mut` lets the array grow.
    let mut found: Vec<FolderWithoutReadableRecord> = Vec::new();
    for entry in listing.flatten() {
        let Ok(key) = entry.file_name().into_string() else {
            continue;
        };
        let folder: PathBuf = entry.path();
        if !folder.is_dir() {
            continue;
        }
        if let Err(refusal) = read_binding(&folder, &key) {
            // `message` names the file and the ways forward.
            let reason: String = refusal.message(folder.join(binding_name(&key)).as_path());
            found.push(FolderWithoutReadableRecord {
                folder,
                reason,
            });
        }
    }
    found.sort_by_key(folder_of_an_unreadable_clone);
    return found;
}

/// Whether `dataset` is a clone an add gave up and the service has not removed yet.
pub(crate) fn is_a_given_up_clone(
    common_dir: &Path,
    dataset: &str,
) -> bool {
    // `iter` walks the array and `if` answers whether one element names the dataset.
    for one in given_up_clones(common_dir).iter() {
        if one.record.clone_dataset == dataset {
            return true;
        }
    }
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "given_up_clone_records_tests.rs"]
mod tests;
