//! What:
//! The question a lockfile check asks before it points cargo at a build folder of its own:
//! does any Cargo configuration file that applies to this workspace root already choose its build or target folder,
//! or leave the answer unknown?
//! `uses_default_build_folders` answers yes only when every applicable file was read and none of them chose a folder;
//! every other state is answered no.
//! Why:
//! Forcing `CARGO_BUILD_BUILD_DIR` or `CARGO_TARGET_DIR` turns a configuration Cargo rejects into a success:
//! `build-dir = "{misprint}"` in a package's `.cargo/config.toml` exited 101,
//! and forcing the variable made the same input pass
//! (`package/cargo-shadow/cli/doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md`,
//! "Configuration controls at 2026-12-13T15:25:51+00:00").
//! A blanket override would therefore change what a frozen check accepts,
//! so a folder is forced only where the configuration provably chose none,
//! and every other state stays on the existing path.
//! Reading these files costs a few small reads,
//! where a cargo call or a probe of the toolchain costs a process and a wait.
//! What this check does not see,
//! because its caller looks at it separately:
//! the environment (`CARGO_BUILD_BUILD_DIR`,
//! `CARGO_TARGET_DIR`),
//! a `--config` or `--target-dir` argument,
//! and any folder a caller's own disposable cache fixes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function usesDefaultBuildFolders(root: string, cargoHome: string): boolean
//! ```

/// What:
/// `use std::io::ErrorKind;` imports `ErrorKind`,
/// the named categories of input and output failures (sibling:
/// `io::Error`,
/// the failure itself,
/// which carries no category the caller can compare without this type).
/// Why:
/// The one failure this check tolerates is a configuration file that is not there,
/// which is `ErrorKind::NotFound`;
/// every other failure is a file it could not read for certain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no error categories; the caller compares `error.code === 'ENOENT'`.
/// ```
use std::io::ErrorKind;

/// What:
/// `use std::path::Path;` imports `Path`,
/// the borrowed view of a file path (sibling:
/// `PathBuf`,
/// the owned path a caller builds and stores).
/// Why:
/// Every directory this check reads is lent to it by the caller,
/// so none of them is copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

/// What:
/// `use crate::lean_text::read_regular_text;` imports this crate's own reader of a whole regular file at a path,
/// opened so that nothing at the path can hold the caller.
/// Why:
/// A Cargo configuration is a file a person writes and a tool may have left a pipe or a device at,
/// and every reader of such a name in this crate already follows one rule;
/// this check reuses it instead of keeping a second rule for the same names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRegularText } from './lean_text.ts'
/// ```
use crate::lean_text::read_regular_text;

/// What:
/// `use toml_edit::DocumentMut;` imports `DocumentMut` from the external crate `toml_edit` so this file can name it unqualified,
/// which is the same reader this crate parses every manifest and lockfile with.
/// Why:
/// The answer has to agree with the parser Cargo's own configuration files are written for,
/// and this crate already ships that parser,
/// so no second syntax reader is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml';
/// ```
use toml_edit::DocumentMut;

/// What:
/// `const CONFIG_DIRECTORY: &str = ".cargo";` is the folder name Cargo looks for in the directory it runs in and in every
/// directory above it.
/// Why:
/// Cargo's reference names one spelling of that folder inside each directory it probes
/// (<https://doc.rust-lang.org/cargo/reference/config.html>,
/// read 2026-12-13),
/// and the walk below joins this name onto each ancestor instead of spelling it in the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG_DIRECTORY = '.cargo';
/// ```
const CONFIG_DIRECTORY: &str = ".cargo";

/// What:
/// `const CONFIG_FILE_NAMES: [&str; 2] = ["config.toml", "config"];` is both names a Cargo configuration file is read under:
/// the current one with the extension first,
/// and the legacy one without it second.
/// Why:
/// Cargo reads a file under either name,
/// and where both exist in one folder it reads the one without the extension
/// (<https://doc.rust-lang.org/cargo/reference/config.html>,
/// read 2026-12-13),
/// so a check that read only `config.toml` would miss a folder the legacy file chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG_FILE_NAMES = ['config.toml', 'config'];
/// ```
const CONFIG_FILE_NAMES: [&str; 2] = ["config.toml", "config"];

/// What:
/// `const BUILD_TABLE: &str = "build";` is the name of the configuration table that holds Cargo's two build folder settings,
/// `build-dir` and `target-dir`.
/// Why:
/// The check asks for this one table,
/// and the two settings that choose where build output goes live in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_TABLE = 'build';
/// ```
const BUILD_TABLE: &str = "build";

/// What:
/// `const INCLUDE_KEY: &str = "include";` is the name of the top level key that loads further configuration files.
/// Why:
/// Cargo follows an included file relative to the file that names it,
/// in order and recursively,
/// so a document that holds this key is one whose real settings this check has not seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INCLUDE_KEY = 'include';
/// ```
const INCLUDE_KEY: &str = "include";

/// What:
/// `pub(crate) fn uses_default_build_folders(root: &Path, cargo_home: &Path) -> bool` says whether every Cargo
/// configuration file that applies to a workspace root leaves the build and target folders at Cargo's defaults.
/// Why:
/// A caller may point cargo at a disposable build folder only in that state,
/// because a forced folder would otherwise hide the setting,
/// or the mistake in the setting,
/// that chooses the real one.
/// `root` is the directory cargo is run in and `cargo_home` is the `CARGO_HOME` that run uses,
/// both absolute,
/// and the caller checks its own environment separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const usesDefaultBuildFolders = (root: string, cargoHome: string): boolean =>
///   [...ancestorsOf(root), cargoHome].every((folder) => leavesTheBuildFolderAtTheDefault(folder));
/// ```
pub(crate) fn uses_default_build_folders(
    root: &Path,
    cargo_home: &Path,
) -> bool {
    // What: `root.ancestors()` yields the root itself and then every directory above it, the last of which is `/`.
    // Why: Cargo probes `.cargo/config.toml` in the directory it runs in and in each parent directory, and this root is
    // the directory the lockfile check runs cargo in.
    for directory in root.ancestors() {
        // What: `directory.join(CONFIG_DIRECTORY)` is the `.cargo` folder beside one directory of the chain, and the
        // `!` of the `if` asks whether that folder chose a build folder or could not be read for certain.
        // Why: one such folder anywhere above the root decides where cargo puts its output, so the walk stops at the
        // first one instead of reading the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!folderLeavesTheBuildFolderAtTheDefault(join(directory, CONFIG_DIRECTORY))) return false;
        // ```
        if !folder_leaves_the_build_folder_at_the_default(&directory.join(CONFIG_DIRECTORY)) {
            return false;
        }
    }
    // What: `folder_leaves_the_build_folder_at_the_default(cargo_home)` asks the same question of the cargo home, whose
    // two configuration names sit directly in it rather than in a `.cargo` folder.
    // Why: Cargo reads the home configuration after every file above the root and at the lowest precedence,
    // and on a host that keeps a build folder template there it is the file that chooses the folder for every project.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folderLeavesTheBuildFolderAtTheDefault(cargoHome);
    // ```
    return folder_leaves_the_build_folder_at_the_default(cargo_home);
}

/// What:
/// `fn folder_leaves_the_build_folder_at_the_default(config_folder: &Path) -> bool` says whether both configuration
/// files of one folder leave the build and target folders at Cargo's defaults.
/// Why:
/// A folder is only clean when neither name makes a choice,
/// and which of the two names Cargo reads depends on which of them exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderLeavesTheBuildFolderAtTheDefault = (configFolder: string): boolean =>
///   CONFIG_FILE_NAMES.every((name) => fileLeavesTheBuildFolderAtTheDefault(join(configFolder, name)));
/// ```
fn folder_leaves_the_build_folder_at_the_default(config_folder: &Path) -> bool {
    // What: `CONFIG_FILE_NAMES` is looped over so that both names are read in every folder, whether or not the first of
    // them exists.
    // Why: the legacy name is the one Cargo reads where both exist, so a folder that read only the current name could
    // call a folder clean whose legacy file chooses it.
    for name in CONFIG_FILE_NAMES {
        // What: `config_folder.join(name)` is one candidate configuration file of this folder, and the `!` of the `if`
        // fails the folder as soon as one candidate chose a folder or could not be read for certain.
        // Why: the caller needs one answer for the folder, so the first file that is not clean settles it.
        if !file_leaves_the_build_folder_at_the_default(&config_folder.join(name)) {
            return false;
        }
    }
    return true;
}

/// What:
/// `fn file_leaves_the_build_folder_at_the_default(path: &Path) -> bool` says whether the configuration file at a path,
/// where there is one,
/// leaves the build and target folders at Cargo's defaults.
/// Why:
/// Most directories of a chain hold no configuration at all,
/// so an absent file is the ordinary answer and not a choice;
/// a file the check could not read is the one case it must not read as absent,
/// because Cargo may well read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileLeavesTheBuildFolderAtTheDefault(path: string): boolean {
///   let text: string;
///   try { text = readRegularText(path); } catch (error) { return error.code === 'ENOENT'; }
///   return textLeavesTheBuildFolderAtTheDefault(text);
/// }
/// ```
fn file_leaves_the_build_folder_at_the_default(path: &Path) -> bool {
    // What: `read_regular_text(path)` is the whole text of the regular file at the path, opened so that a pipe, a device
    // or a folder there cannot hold or answer this check; the result is either that text or a failure.
    // Why: this is the crate's one rule for reading a name someone else writes, and a configuration file is such a name.
    let text: String = match read_regular_text(path) {
        // What: `Ok(read) => read` hands the file's text on to the parser below.
        // Why: a file that was read is the one case this check can judge.
        Ok(read) => read,
        // What: `Err(error) => return error.kind() == ErrorKind::NotFound` ends the check with true only for a name at which no
        // file could be opened.
        // Why: forcing a build folder does not stop Cargo from opening and parsing the configuration files it finds,
        // so a file this check treats as no choice still fails a parse and a file this check cannot open is left to Cargo;
        // a name that exists and could not be opened for any other reason is answered as unknown, not as no choice.
        Err(error) => return error.kind() == ErrorKind::NotFound,
    };
    return text_leaves_the_build_folder_at_the_default(&text);
}

/// What:
/// `fn text_leaves_the_build_folder_at_the_default(text: &str) -> bool` says whether the text of one configuration file
/// leaves the build and target folders at Cargo's defaults.
/// Why:
/// This is the whole judgement about one file,
/// kept apart from reading it so the answer for every spelling of a setting can be tested without a file on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textLeavesTheBuildFolderAtTheDefault(text: string): boolean {
///   const document = parse(text);           // throws for text Cargo would reject
///   return !document.has('build') && !document.has('include');
/// }
/// ```
fn text_leaves_the_build_folder_at_the_default(text: &str) -> bool {
    // What: `text.parse::<DocumentMut>()` reads the text as a TOML document with its formatting kept, and the `let ... else`
    // ends the check with false when the parser refuses it.
    // Why: Cargo refuses a malformed configuration with its own error, and a forced build folder must not turn that error
    // into a success, so text this parser cannot read means the answer is unknown rather than "no folder chosen".
    let Ok(document) = text.parse::<DocumentMut>() else {
        return false;
    };
    // What: `document.contains_key(BUILD_TABLE)` asks whether the document defines a `[build]` table at all, by a table
    // header, a dotted key or an inline table alike.
    // Why: `build-dir` and `target-dir` live in that table, and one lookup settles the whole table; a `[build]` that sets
    // only `jobs` therefore keeps the caller on the existing path, which costs a fast path and never a wrong answer
    // (the owner allows this smaller check in place of reading the two keys).
    if document.contains_key(BUILD_TABLE) {
        return false;
    }
    // What: `!document.contains_key(INCLUDE_KEY)` is true when the document names no further configuration file.
    // Why: an included file is another file Cargo reads, in its own order and recursively, and following it is a second
    // walk this check does not make; the answer is unknown instead, which keeps the existing path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !document.has('include');
    // ```
    return !document.contains_key(INCLUDE_KEY);
}

/// What:
/// `mod lock_check_build_settings_tests;` declares the tests of this check.
/// Why:
/// A unit test's sidecar is declared by the module it tests (its name ends in `_tests.rs`),
/// so the crate root's list of modules stays a list of subjects and this round adds no line to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lock-check-build-settings.unit.test.ts, imported by this module in test builds only
/// ```
#[cfg(test)]
#[path = "lock_check_build_settings_tests.rs"]
mod lock_check_build_settings_tests;
