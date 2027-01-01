//! What:
//!     The paths a command's need calculation asks about when it reads the package folders it names.
//! Why:
//!     The caller probes exactly these paths and hands their answers in,
//!     so this folder only calculates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The file probes of lockRootOf, packageKindOf and packageNeedsAndroidSdk collected into one list.
//! ```

/// What:
///     Bring in the handed-in disk answers and the shared path joiner.
///     Its siblings would be direct filesystem calls,
///     which this folder must not make.
/// Why:
///     The probe list names the same paths the answers are later looked up by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use super::what_the_disk_answered::joined_path;

/// What:
///     Bring in the lock file name and the list of ancestor folders.
///     Its sibling would be repeating the lock walk here,
///     which could drift from the lock search.
/// Why:
///     Every ancestor that could hold the lock is probed for its lock file,
///     and the package paths are joined against any ancestor that could be the lock root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for (let folder = root; ; folder = dirname(folder)) join(folder, 'chromapm.lock.json');
/// ```
use super::lock_root::{
    TOOLCHAIN_LOCK_FILE_NAME,
    folders_at_and_above,
};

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
///     Every path the need calculation may ask about for one command:
///     the lock file at each ancestor,
///     and each named package folder with its manifests,
///     its `gradlew` and its Android marker files.
/// Why:
///     The caller probes these paths and reads the files among them once,
///     then hands all answers to the need calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = pathsTheNeedsAskAbout({ root, words, addedNeeds });
/// ```
pub fn paths_the_needs_ask_about(
    root: &str,
    words: &[String],
    added_needs: &[String],
) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    // What: the package folders the words name, in command order.
    // Why: every folder named in `//package/<path>` is read for its manifests and Android files.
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
    // What: the root folder and each ancestor above it.
    // Why: the lock root is one of these folders, and the package paths are joined against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ancestors = foldersAtAndAbove(root);
    // ```
    let ancestors = folders_at_and_above(root);
    for ancestor in &ancestors {
        push_once(
            &mut paths,
            joined_path(&[ancestor.as_str(), TOOLCHAIN_LOCK_FILE_NAME]),
        );
    }
    // What: each named package folder with every file the checks ask about,
    // under each ancestor that could be the lock root.
    // Why: the lock root is not known before the caller probes it,
    // and the package paths are joined against the lock root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const root of candidates) for (const p of packagePaths) probe(join(root, p, ...));
    // ```
    for ancestor in &ancestors {
        for package_path in &package_paths {
            let package_folder = joined_path(&[ancestor.as_str(), package_path.as_str()]);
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
    }
    return paths;
}
