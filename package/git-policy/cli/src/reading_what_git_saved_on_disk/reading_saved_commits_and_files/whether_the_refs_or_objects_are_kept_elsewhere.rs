//! What:
//!  Whether a repository keeps its references or its objects in a place the in-process readers do not look into:
//!  in the tables of the reftable backend,
//!  in a store the configuration names,
//!  or in one a command's environment names.
//! Why:
//!  A reader that looks in the usual folders of such a repository answers from files Git does not read,
//!  or calls every object gone;
//!  its caller asks Git instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (refsOrObjectsAreElsewhere(commonDir)) return undefined; // the caller asks Git
//! ```

#![cfg(unix)]

use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::configuration_scopes_scan::read_following;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::{
    last_entry,
    parse_config_text,
};
use std::ffi::OsStr;
use std::path::Path;

/// The variables Git reads as the ref storage format of one command:
/// they override `extensions.refStorage` for every start
/// (`git(1)`,
/// and `setup.c` reads them before applying the format).
/// Git 2.98 reads `GIT_REF_STORAGE_FORMAT` first and keeps `GIT_REFERENCE_BACKEND` as its deprecated alias;
/// an older Git knows only the second.
const REFERENCE_BACKEND_ENVIRONMENTS: &[&str] =
    &["GIT_REF_STORAGE_FORMAT", "GIT_REFERENCE_BACKEND"];

/// The variable Git 2.98 reads as the object storage format and place of one command:
/// it overrides `extensions.objectStorage` for every start
/// (`git(1)`);
/// an older Git does not know it.
const OBJECT_STORAGE_ENVIRONMENT: &str = "GIT_OBJECT_STORAGE_FORMAT";

/// The variables that send a read of one command to an object store or a replacement base this reader does not look
/// at:
/// the object store itself (`GIT_OBJECT_DIRECTORY`),
/// the directories searched beside it (`GIT_ALTERNATE_OBJECT_DIRECTORIES`),
/// and the namespace replacement refs are read from (`GIT_REPLACE_REF_BASE`).
const MOVED_READ_ENVIRONMENTS: &[&str] = &[
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_REPLACE_REF_BASE",
];

/// What:
///  Whether the environment names another store for references or objects:
///  `GIT_REF_STORAGE_FORMAT`,
///  its old name `GIT_REFERENCE_BACKEND`
///  or `GIT_OBJECT_STORAGE_FORMAT`,
///  set to anything but exactly `files`.
/// Why:
///  Each overrides the repository's configuration for every Git start,
///  so no file of the repository says where Git reads:
///  an in-process reader of a reference or an object asks this and leaves the question to Git.
///  `files` alone names the usual folders.
///  A payload (`files:///elsewhere`) moves the store,
///  and `files://` with an empty payload is declined with it,
///  at the price of Git starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesAnotherStore = () => NAMES.some((name) => (process.env[name] ?? 'files') !== 'files');
/// ```
pub(crate) fn environment_names_another_store() -> bool {
    // `.iter().chain(&[..])` walks the reference names and then the one object name, as `[...a, b]` would.
    for name in REFERENCE_BACKEND_ENVIRONMENTS
        .iter()
        .chain(&[OBJECT_STORAGE_ENVIRONMENT])
    {
        // `var_os` is `process.env[name]`; `Some` means it is set, whatever bytes it holds.
        if let Some(value) = std::env::var_os(name)
            && value.as_os_str() != OsStr::new("files")
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the environment sends an object read where this reader does not look.
/// Why:
///  The service's landing callers read objects in process and their Git children inherit the service's environment,
///  so a variable that moves the read makes the reader answer from the repository's own store where Git reads
///  another one:
///  `GIT_OBJECT_DIRECTORY` and `GIT_ALTERNATE_OBJECT_DIRECTORIES` name the store,
///  `GIT_REPLACE_REF_BASE` names where replacement refs are read,
///  and the variables of `environment_names_another_store` name the ref store or the object store:
///  a files payload is another directory,
///  and the reftable backend keeps its replace refs in tables,
///  while a value of `files` changes nothing and leaves the repository open.
///  The other three change what a read means whatever their value,
///  even a value that names the store this reader already scans,
///  so their presence declines:
/// Git answers there,
/// at the price of its starts.
fn environment_names_another_read() -> bool {
    if environment_names_another_store() {
        return true;
    }
    for name in MOVED_READ_ENVIRONMENTS {
        if std::env::var_os(name).is_some() {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the repository keeps its references in the reftable backend's tables:
/// a replace ref is then in `reftable/`,
/// not in `refs/replace`
///  or `packed-refs`,
/// so a replacement there would go unseen and the reader would answer the object Git replaces.
/// Why:
///  The folder is not the only place the backend is named:
/// Git 2.56 reads `extensions.refStorage` as `<format>://<payload>`,
///  and the tables of such a store stand outside the common directory,
/// so a store moved that way leaves no `reftable` folder behind.
///  The configuration is where Git reads the backend from,
/// so it is read here as well.
/// Gotcha:
///  That read is what an open of a files-backend repository pays for this:
/// 7.5 microseconds added to a 16.5 microsecond open on the host measured on 2026-11-22,
/// and the note `doc/object-database-and-a-reftable-ref-store.md` records the paired run.
pub(crate) fn refs_or_objects_are_elsewhere(common_dir: &Path) -> bool {
    if environment_names_another_read() {
        return true;
    }
    return the_repository_moved_its_refs_or_objects(common_dir);
}

/// What:
///  Whether the repository's own files keep its references in the reftable backend's tables,
///  or its configuration puts its references or its objects outside the common directory,
///  asking nothing of the environment.
/// Why:
///  A proof of *this worktree's own* files reads the repository's own store,
/// as `main`'s reader did,
///  and a command's environment moves what Git reads and not what this repository keeps:
///  `ObjectDatabase::open_of_the_repository_alone` asks this,
///  and `ObjectDatabase::open` asks the environment first and then this,
///  as does a removal's cleanliness proof,
///  whose question is about the repository's own files and never about what a command's environment names.
pub(crate) fn the_repository_moved_its_refs_or_objects(common_dir: &Path) -> bool {
    if common_dir.join("reftable").exists() {
        return true;
    }
    // Git reads an extension from the repository's own file alone and honors no include of it
    //  (`read_repository_format` in `setup.c`), so this read follows none either.
    return match read_following(common_dir.join("config").as_path()) {
        Some(Some(text)) => config_names_another_store(text.as_slice()),
        Some(None) => false,
        None => true,
    };
}

/// What:
///  Whether the repository's configuration names a store this reader does not look into:
/// `extensions.refStorage` or `extensions.objectStorage` with any value but exactly `files`.
/// Why:
///  Git 2.98 keeps the objects where `extensions.objectStorage` says (`files:///another/folder`),
///  and `objects` in the common directory stays empty,
///  so a reader that looked there called every object of the repository gone
///  and the commit service refused each commit.
///  Git honors the extension in a version 1 repository format and refuses a repository that carries one in any other
///  (`fatal: repo version is 0, but v1-only extension found`),
/// so a key that names another store is declined whatever version the configuration states.
/// Reading the version the way Git reads it is then not needed,
///  and its spellings (`1`,
///  `01`,
///  `+1`) cannot decide whether a store is declined.
/// A file that cannot be parsed is left to Git rather than guessed at.
fn config_names_another_store(text: &[u8]) -> bool {
    let Some(entries) = parse_config_text(text) else {
        return true;
    };
    for key in ["extensions.refstorage", "extensions.objectstorage"] {
        if let Some(entry) = last_entry(entries.as_slice(), key)
            && entry.value.as_deref() != Some(b"files")
        {
            return true;
        }
    }
    return false;
}

/// The controls every in-process reader runs under the variables that name another store.
#[cfg(test)]
#[path = "whether_the_refs_or_objects_are_kept_elsewhere_tests.rs"]
pub(crate) mod tests;
