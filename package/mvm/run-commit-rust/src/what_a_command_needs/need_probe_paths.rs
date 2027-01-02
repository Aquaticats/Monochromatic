//! What:
//!     The paths a command's need calculation asks about,
//!     in the two calls the caller makes:
//!     first the lock files the lock search asks about,
//!     then,
//!     under the lock root that search found,
//!     each named package folder with its manifests,
//!     its `gradlew` and its Android marker files.
//! Why:
//!     Today the program finds the lock root first
//!     and reads package folders only under it,
//!     so the caller asks the lock paths in order
//!     and stops at the first one that stands,
//!     then asks the package paths under that one root.
//!     Asking every package file under every ancestor would probe far more paths than today asks about.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lockRootOf walks up first; only then do packageKindOf and packageNeedsAndroidSdk read under that root.
//! ```

/// What:
///     Bring in the shared path joiner.
///     Its sibling would be a plain string join with `/`,
///     which would not be the machine's separator.
/// Why:
///     The probe list names the same paths the answers are later looked up by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use super::what_the_disk_answered::joined_path;

/// What:
///     Bring in the list of ancestor folders.
///     Its sibling would be repeating the lock walk here,
///     which could drift from the lock search.
/// Why:
///     The lock search asks for the lock file at the root folder
///     and at each ancestor above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for (let folder = root; ; folder = dirname(folder)) join(folder, 'chromapm.lock.json');
/// ```
use super::lock_root::folders_at_and_above;

/// What:
///     Bring in the lock file's name from the folder that reads it.
///     Its sibling would be the same text written here once more.
/// Why:
///     The lock search asks for that file at every folder it walks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TOOLCHAIN_LOCK_FILE_NAME } from './toolchain-lock-read.ts';
/// ```
use crate::tool_releases_from_the_lock::TOOLCHAIN_LOCK_FILE_NAME;

/// What:
///     Bring in the Android package file names.
///     Its sibling would be repeating the list here,
///     which could drift from the file reader.
/// Why:
///     The caller reads every root file whose text can mention an Android marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ANDROID_PACKAGE_FILE_NAMES } from './run-commit-package-needs.ts';
/// ```
use super::what_a_package_folder_holds::ANDROID_PACKAGE_FILE_NAMES;

/// What:
///     Bring in the word reader that cuts package paths out of a command line and the list helper.
///     Its sibling would be a caller-side parse,
///     which could drift from the need calculation's parse.
/// Why:
///     The package folders the words name are the folders whose files the caller must read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packagePathsOf } from './run-commit-work-needs.ts';
/// ```
use super::words_of_a_command::{
    package_paths_of,
    push_once,
};

/// What:
///     The lock file at the given folder and at each ancestor above it,
///     nearest first.
/// Why:
///     The caller probes these in order and stops at the first one that stands;
///     `lock_root_of` answers that same folder from the same answers,
///     so no more lock paths are asked about than today asks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lockRootFrom(current): probe join(current, TOOLCHAIN_LOCK_FILE_NAME), then the parent folder
/// ```
pub fn paths_of_the_lock_search(root: &str) -> Vec<String> {
    // What: the root folder and each ancestor above it, nearest first.
    // Why: the lock search walks up from the root folder in this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ancestors = foldersAtAndAbove(root);
    // ```
    let ancestors = folders_at_and_above(root);
    // The lock file paths asked about, nearest folder first.
    let mut paths: Vec<String> = Vec::new();
    for ancestor in &ancestors {
        push_once(
            &mut paths,
            joined_path(&[ancestor.as_str(), TOOLCHAIN_LOCK_FILE_NAME]),
        );
    }
    return paths;
}

/// What:
///     Each named package folder with every file the checks ask about,
///     under the one lock root the caller found.
/// Why:
///     The caller probes these after the lock search,
///     so a package file is asked about only under the root the lock stands in,
///     as today asks about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = pathsTheNeedsAskAbout({ lockRoot, words, addedNeeds });
/// ```
pub fn paths_the_needs_ask_about(
    lock_root: &str,
    words: &[String],
    added_needs: &[String],
) -> Vec<String> {
    // The probe paths under the lock root.
    let mut paths: Vec<String> = Vec::new();
    // What: the package folders the words name, in command order.
    // Why: every folder named in a `//package/` task is read for its manifests and Android files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packagePaths = packagePathsOf(words.join(' '));
    // ```
    let text = words.join(" ");
    let mut package_paths = package_paths_of(text.as_str());
    for value in added_needs {
        if value.starts_with("package/") {
            push_once(&mut package_paths, value.clone());
        }
    }
    for package_path in &package_paths {
        let package_folder = joined_path(&[lock_root, package_path.as_str()]);
        push_once(&mut paths, package_folder.clone());
        for file_name in ["package.json", "Cargo.toml", "gradlew"] {
            push_once(
                &mut paths,
                joined_path(&[package_folder.as_str(), file_name]),
            );
        }
        for file_name in ANDROID_PACKAGE_FILE_NAMES {
            push_once(
                &mut paths,
                joined_path(&[package_folder.as_str(), file_name]),
            );
        }
    }
    return paths;
}
