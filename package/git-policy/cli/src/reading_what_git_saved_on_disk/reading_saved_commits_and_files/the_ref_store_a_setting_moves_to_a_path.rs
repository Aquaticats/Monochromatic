//! What:
//!  Whether a variable of the environment or the repository's configuration keeps the references at a path of their
//!  own,
//!  and the sentence that refuses a command there.
//! Why:
//!  A commit is prepared in a hidden copy of the repository,
//!  and a Git there reads the same setting:
//!  with a path in it,
//!  the copy's Git writes to the real references (issue 7270).
//!  The command is refused before anything is written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const moved = movedRefStore(commonDir, env); if (moved) fail(refusalOf(moved, 'commit', realGit));
//! ```

#![cfg(unix)]

/// Import the reader of a Git settings file.
/// What:
///  A function of this package that reads a file,
///  following a symbolic link.
/// Why:
///  `extensions.refStorage` stands in the repository's own `config`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::configuration_scopes_scan::read_following;
/// Import the parser of a Git settings file and its "last value wins" lookup.
/// What:
///  Two functions of this package.
/// Why:
///  The value Git reads is the last one the file sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lastEntry, parseConfigText } from './repo-read-config-text';
/// ```
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::{
    last_entry,
    parse_config_text,
};
/// Import the owned text of the operating system.
/// What:
///  `OsString` is owned text of raw bytes,
///  beside the borrowed `&OsStr`.
/// Why:
///  An environment entry is a pair of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `[string, string]`.
/// ```
use std::ffi::OsString;
/// Import the borrowed filesystem path.
/// What:
///  `Path` is a borrowed path,
///  beside the owned `PathBuf`.
/// Why:
///  The caller keeps the common directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `string`.
/// ```
use std::path::Path;

/// The configuration key that names the ref store,
/// as a person writes it.
const CONFIGURATION_KEY: &str = "extensions.refStorage";

/// The variables Git reads as the ref store of one command,
/// the newer name first.
const VARIABLES: &[&str] = &["GIT_REF_STORAGE_FORMAT", "GIT_REFERENCE_BACKEND"];

/// The setting that moves the ref store,
/// and what it says.
pub(crate) struct MovedRefStore {
    /// The variable's name,
    /// or the configuration key.
    pub(crate) setting: &'static str,
    /// The value,
    /// with bytes that are not text replaced.
    pub(crate) value: String,
}

/// Whether `value` names a path beside a format:
/// `files://<path>` does,
/// while `files`,
/// `reftable` and a `://` with nothing after it leave the store where it is.
fn names_a_path(value: &str) -> bool {
    // `split_once` gives the two sides of the first `://`, or `None`; `let ... else` leaves with `false` there.
    let Some((_format, path)) = value.split_once("://") else {
        return false;
    };
    return !path.is_empty();
}

/// What:
///  The setting that keeps the references of the repository at a path,
///  or `None`.
///  `Option<T>` is `T | undefined`.
/// Why:
///  A variable overrides the configuration,
///  and is asked first.
///  A configuration that names a path is reported even beside a variable that says `files`:
///  a Git older than 2.98 does not know the newer variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movedRefStore(commonDir: string, env: [string, string][]): MovedRefStore | undefined;
/// ```
pub(crate) fn moved_ref_store(
    common_dir: &Path,
    environment: &[(OsString, OsString)],
) -> Option<MovedRefStore> {
    for &setting in VARIABLES {
        for (name, value) in environment {
            // `to_string_lossy` reads the raw bytes as text, replacing what is not text.
            if name.as_os_str() == setting && names_a_path(&value.to_string_lossy()) {
                // `Some(..)` is "here is one"; `into_owned` copies the text so it outlives the entry.
                return Some(MovedRefStore {
                    setting,
                    value: value.to_string_lossy().into_owned(),
                });
            }
        }
    }
    // A file that is absent, unreadable or not a settings file is left to Git, which says what is wrong with it; each
    //  `?` leaves with `None` there.
    let text: Vec<u8> = read_following(common_dir.join("config").as_path())??;
    let entries = parse_config_text(text.as_slice())?;
    // Keys are listed in lower case.
    let entry = last_entry(entries.as_slice(), "extensions.refstorage")?;
    let value: &[u8] = entry.value.as_deref()?;
    let shown: String = String::from_utf8_lossy(value).into_owned();
    // `.then_some(x)` is `condition ? x : undefined`.
    return names_a_path(&shown).then_some(MovedRefStore {
        setting: CONFIGURATION_KEY,
        value: shown,
    });
}

/// What:
///  The two sentences that refuse `git <command>` under a moved ref store:
///  the setting,
///  its value,
///  that this command changed nothing,
///  and both ways on.
/// Why:
///  Every route that refuses says the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movedRefStoreRefusal(moved: MovedRefStore, command: string, realGit: string): string;
/// ```
pub(crate) fn moved_ref_store_refusal(
    moved: &MovedRefStore,
    command: &str,
    real_git: &Path,
) -> String {
    // A configuration can only be unset once the references are back where Git then looks.
    let unset: String = if moved.setting == CONFIGURATION_KEY {
        format!(
            "move the references back into the repository's own folder and unset it (`git config --unset extensions.refStorage`)"
        )
    } else {
        format!("unset {}", moved.setting)
    };
    return format!(
        "monochromatic-git-policy-cli: git {command}: {} is `{}`, which keeps this repository's references at a path of their own. \
         The wrapper prepares a {command} aside from the repository, and Git would write to that store from there, so this {command} was not run \
         and changed nothing. Either {unset}, or run this {command} with the real Git, {}, which skips the wrapper's policies.\n",
        moved.setting,
        moved.value,
        real_git.display(),
    );
}

/// Controls of which settings move the store.
#[cfg(test)]
#[path = "the_ref_store_a_setting_moves_to_a_path_tests.rs"]
mod tests;
