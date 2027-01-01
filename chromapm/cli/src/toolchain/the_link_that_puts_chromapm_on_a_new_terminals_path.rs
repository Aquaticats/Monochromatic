//! What:
//! The link `~/.local/bin/chromapm` makes to the newest installed copy,
//! the folders a new terminal begins with,
//! and the question whether `chromapm` is found there.
//! Why:
//! A checkout's `chromapm` stands in `.cache/chromapm-bin`,
//! which only the hook itself puts on `PATH`,
//! so a start-file line that checks `command -v chromapm` finds nothing in a new terminal
//! unless the installed copy is linked into the person's own bin folder.
//! On Windows nothing of this is built:
//! a link and the folders a new terminal begins with follow Windows' own rules,
//! and that work belongs where Windows support for these commands is added.

/// What:
/// The shell expression of the person's bin folder that a start-file line puts on `PATH`.
/// Why:
/// The line and the doctor's reading of a start file name the same expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PERSONS_BIN_FOLDER_IN_A_START_FILE = '$HOME/.local/bin';
/// ```
pub(crate) const THE_PERSONS_BIN_FOLDER_IN_A_START_FILE: &str = "$HOME/.local/bin";

/// What:
/// The person's bin folder relative to home.
/// Why:
/// The link and the start-file line name the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PERSONS_BIN_FOLDER_RELATIVE = '.local/bin';
/// ```
const THE_PERSONS_BIN_FOLDER_RELATIVE: &str = ".local/bin";

/// What:
/// The file name of the link in the person's bin folder.
/// Why:
/// A new terminal starts the program by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM_NAME = 'chromapm';
/// ```
const THE_PROGRAM_NAME: &str = "chromapm";

/// What:
/// The folder inside a toolchain root that holds the installed copies of this program.
/// Why:
/// The link targets the tool's `current` entry under the checkout's toolchain root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TOOL_FOLDER_RELATIVE = 'chromapm/current/chromapm';
/// ```
const THE_TOOL_FOLDER_RELATIVE: &str = "chromapm/current/chromapm";

/// What:
/// The path of the checkout's folder list relative to the checkout.
/// Why:
/// A folder below a checkout that holds this list is a folder of that checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CHECKOUT_LIST_RELATIVE = '.chromapm/environment.list';
/// ```
const THE_CHECKOUT_LIST_RELATIVE: &str = ".chromapm/environment.list";

/// What:
/// The folder name of this program's own links inside a checkout.
/// Why:
/// A checkout's folders do not count as folders a new terminal begins with,
/// even before its folder list is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_OWN_COMMAND_FOLDER_RELATIVE = '.cache/chromapm-bin';
/// ```
const THE_OWN_COMMAND_FOLDER_RELATIVE: &str = ".cache/chromapm-bin";

/// What:
/// Imports `OsStr` and `OsString` from `std::ffi`.
/// Why:
/// `PATH` is operating-system text and a path component is read as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
/// Imports the file-system operations.
/// Why:
/// The link and the newest copy are checked and made here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync, readlinkSync, realpathSync, symlinkSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Imports the standard library's error kind.
/// Why:
/// A missing link is a state,
/// while another error is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io::ErrorKind;

/// What:
/// Imports who may start a file on Unix.
/// Why:
/// A program on `PATH` counts only when it may be executed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `(statSync(path).mode & 0o111) !== 0`.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
/// Imports the path component and path types.
/// Why:
/// The checkout-folder check reads each component and every folder is a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
/// Imports the chain error type.
/// Why:
/// A link that cannot be inspected or made fails with the command's own error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolchainError } from '../error.ts';
/// ```
use super::error::ToolchainError;

/// What:
/// Imports the atomic link write.
/// Why:
/// The link is written under a temporary name and renamed into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { atomicSymlink } from '../install_support.ts';
/// ```
use super::install_support::atomic_symlink;

/// What:
/// Imports the environment map and the plan file name.
/// Why:
/// The data home comes from the environment and a checkout is known by its plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EnvMap, PLAN_FILE_NAME } from '../scope.ts';
/// ```
use super::scope::{
    EnvMap,
    PLAN_FILE_NAME,
};

/// What:
/// Imports the path rule of printed sentences.
/// Why:
/// A path in a failure sentence shows characters nobody can see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shownInASentence } from '../../a_path_in_a_printed_line.ts';
/// ```
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What the link step did.
/// Why:
/// `init` prints one sentence for each outcome,
/// and a foreign file is named rather than replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkOutcome =
///   | { kind: 'chromapm-already-on-path' }
///   | { kind: 'linked'; changed: boolean; target: PathBuf }
///   | { kind: 'foreign-entry'; path: PathBuf }
///   | { kind: 'no-newest-copy'; path: PathBuf }
///   | { kind: 'nothing-built-on-windows' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum LinkOutcome {
    /// The program was already found among the folders a new terminal begins with.
    ChromapmAlreadyOnPath,
    /// The link names the newest copy,
    /// or was just made.
    Linked {
        /// Whether this call made the link.
        changed: bool,
        /// The newest copy the link targets.
        target: PathBuf,
    },
    /// An entry that is not this program's link stayed where the link would go.
    ForeignEntry {
        /// The entry that stayed.
        path: PathBuf,
    },
    /// There was no installed copy to link to.
    NoNewestCopy {
        /// The path where the newest copy would stand.
        path: PathBuf,
    },
    /// On Windows this is not built.
    #[cfg(not(unix))]
    NothingIsBuiltOnWindows,
}

/// What:
/// The person's bin folder under `home`.
/// Why:
/// The link and the folder a start-file line puts on `PATH` are built from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personBinDir(home: string): string { return join(home, '.local/bin'); }
/// ```
pub(crate) fn person_bin_dir(home: &Path) -> PathBuf {
    return home.join(THE_PERSONS_BIN_FOLDER_RELATIVE);
}

/// What:
/// The path an install keeps its newest `chromapm` copy at under `home` and `env`.
/// Why:
/// The link targets this stable entry,
/// which follows the newest installed version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newestCopyPath(home: string, env: EnvMap): string {
///   const dataHome = env.get('XDG_DATA_HOME') ?? join(home, '.local/share');
///   return join(dataHome, 'monochromatic-dev/toolchain/chromapm/current/chromapm');
/// }
/// ```
pub(crate) fn newest_copy_path(
    home: &Path,
    env: &EnvMap,
) -> PathBuf {
    let data_home: PathBuf = match env.get("XDG_DATA_HOME") {
        Some(folder) => PathBuf::from(folder),
        None => home.join(".local").join("share"),
    };
    return data_home
        .join("monochromatic-dev")
        .join("toolchain")
        .join(THE_TOOL_FOLDER_RELATIVE);
}

/// What:
/// Whether `folder` is a folder of a checkout.
/// Why:
/// The process that runs `init` may already have the checkout's folders on `PATH`,
/// and a new terminal does not begin with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isACheckoutFolder(folder: string): boolean {
///   if (folder.endsWith('.cache/chromapm-bin')) return true;
///   for (const ancestor of ancestors(folder)) {
///     if (existsSync(join(ancestor, 'chromapm.plan.jsonc'))) return true;
///     if (existsSync(join(ancestor, '.chromapm/environment.list'))) return true;
///   }
///   return false;
/// }
/// ```
fn is_a_checkout_folder(folder: &Path) -> bool {
    // What: whether this folder is this program's own command folder.
    // Why: a checkout holds that folder before its list or plan is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folder.endsWith(THE_OWN_COMMAND_FOLDER_RELATIVE)) return true;
    // ```
    if folder.ends_with(Path::new(THE_OWN_COMMAND_FOLDER_RELATIVE)) {
        return true;
    }
    // What: whether a component follows `.cache` with a checkout link folder's name.
    // Why: an older checkout's shadow and launcher folders are also its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let previous: string | undefined;
    // for (const component of folder.split('/')) { if (previous === '.cache' && /^(chromapm-bin|chromapm-launchers|.*-shadow-bin)$/.test(component)) return true; previous = component; }
    // ```
    let mut previous: Option<&OsStr> = None;
    for component in folder.components() {
        let name: &OsStr = match component {
            Component::Normal(name) => name,
            _ => {
                previous = None;
                continue;
            }
        };
        if previous == Some(OsStr::new(".cache")) {
            let text: Option<&str> = name.to_str();
            if let Some(name_text) = text
                && (name_text == "chromapm-bin"
                    || name_text == "chromapm-launchers"
                    || name_text.ends_with("-shadow-bin"))
            {
                return true;
            }
        }
        previous = Some(name);
    }
    // What: whether a folder at or above this one holds a checkout's plan or folder list.
    // Why: every folder under a checkout is one the checkout's hook puts on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ancestor of ancestors(folder)) { if (existsSync(join(ancestor, PLAN_FILE_NAME)) || existsSync(join(ancestor, THE_CHECKOUT_LIST_RELATIVE))) return true; }
    // ```
    for ancestor in folder.ancestors() {
        if ancestor.join(PLAN_FILE_NAME).is_file()
            || ancestor.join(THE_CHECKOUT_LIST_RELATIVE).is_file()
        {
            return true;
        }
    }
    return false;
}

/// What:
/// The folders a new terminal begins with from `variable`'s `PATH`,
/// with every folder of a checkout left out.
/// Why:
/// The process running `init` may already have a checkout's folders,
/// and none of those stands on a new terminal's `PATH` before the hook runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathFoldersANewTerminalBeginsWith(variable): string[] {
///   const raw = variable('PATH');
///   if (raw === undefined) return [];
///   return raw.split(':').filter((folder) => folder !== '' && !isACheckoutFolder(folder));
/// }
/// ```
pub(crate) fn path_folders_a_new_terminal_begins_with(
    variable: &impl Fn(&str) -> Option<OsString>
) -> Vec<PathBuf> {
    let Some(raw): Option<OsString> = variable("PATH") else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = Vec::new();
    for folder in std::env::split_paths(&raw) {
        if folder.as_os_str().is_empty() || is_a_checkout_folder(&folder) {
            continue;
        }
        folders.push(folder);
    }
    return folders;
}

/// What:
/// Whether a program of this name stands as an executable file in `folder`.
/// Why:
/// A folder on `PATH` finds the program only when the file there may be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean {
///   const stat = statSync(path, { throwIfNoEntry: false });
///   return stat?.isFile() === true && (process.platform === 'win32' || (stat.mode & 0o111) !== 0);
/// }
/// ```
#[cfg(unix)]
fn is_an_executable_file(path: &Path) -> bool {
    let Ok(details): Result<fs::Metadata, std::io::Error> = fs::metadata(path) else {
        return false;
    };
    if !details.is_file() {
        return false;
    }
    return details.permissions().mode() & 0o111 != 0;
}

/// What:
/// The answer on a system without Unix mode bits.
/// Why:
/// On Windows nothing of this is built;
/// the link and the folders a new terminal begins with need Windows' own rules there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean { return false; }
/// ```
#[cfg(not(unix))]
fn is_an_executable_file(_path: &Path) -> bool {
    // On Windows nothing of this is built: the link and the PATH of a new terminal follow Windows' own rules.
    return false;
}

/// What:
/// Whether `chromapm` is found as an executable in one of `folders`.
/// Why:
/// The start-file line runs `chromapm` only when a folder on the new terminal's `PATH` holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chromapmIsFoundIn(folders: string[]): boolean {
///   return folders.some((folder) => isExecutableFile(join(folder, 'chromapm')));
/// }
/// ```
pub(crate) fn chromapm_is_found_in(folders: &[PathBuf]) -> bool {
    for folder in folders {
        if is_an_executable_file(&folder.join(THE_PROGRAM_NAME)) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether two folders name the same folder,
/// following links when both exist.
/// Why:
/// `HOME` on this machine is a link,
/// and `/home` and `/var/home` name the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameFolder(left: string, right: string): boolean {
///   if (left === right) return true;
///   try { return realpathSync(left) === realpathSync(right); } catch { return false; }
/// }
/// ```
fn same_folder(
    left: &Path,
    right: &Path,
) -> bool {
    if left == right {
        return true;
    }
    let left_real: Result<PathBuf, std::io::Error> = fs::canonicalize(left);
    let right_real: Result<PathBuf, std::io::Error> = fs::canonicalize(right);
    return matches!((left_real, right_real), (Ok(left_path), Ok(right_path)) if left_path == right_path);
}

/// What:
/// Whether the person's bin folder is one of `folders`.
/// Why:
/// When it is not,
/// the answer says so and names what the start-file line adds it to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personBinIsOnPath(home: string, folders: string[]): boolean {
///   const bin = personBinDir(home);
///   return folders.some((folder) => sameFolder(folder, bin));
/// }
/// ```
pub(crate) fn person_bin_is_on_path(
    home: &Path,
    folders: &[PathBuf],
) -> bool {
    let bin: PathBuf = person_bin_dir(home);
    for folder in folders {
        if same_folder(folder, &bin) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether a new terminal finds `chromapm` only when its start-file line adds the person's bin folder.
/// Why:
/// The line names that folder in this case alone,
/// and the answer of `init` speaks of it in this case alone.
/// On Windows nothing of this is built,
/// so the line stays as it is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNewTerminalNeedsThePersonsBinFolder(home: string, variable): boolean {
///   const folders = pathFoldersANewTerminalBeginsWith(variable);
///   return process.platform !== 'win32' && !personBinIsOnPath(home, folders) && !chromapmIsFoundIn(folders);
/// }
/// ```
pub(crate) fn a_new_terminal_needs_the_persons_bin_folder(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> bool {
    let folders: Vec<PathBuf> = path_folders_a_new_terminal_begins_with(variable);
    // `cfg!(unix)` is known while the program is built: `true` on Linux and macOS.
    return cfg!(unix) && !person_bin_is_on_path(home, &folders) && !chromapm_is_found_in(&folders);
}

/// What:
/// Whether the entry at `link` is this program's link to `newest`.
/// Why:
/// A file or link that is not ours is never replaced;
/// a link to the same copy is ours and is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOurLink(link: string, newest: string): boolean {
///   const stats = lstatSync(link, { throwIfNoEntry: false });
///   if (!stats?.isSymbolicLink()) return false;
///   const target = readlinkSync(link);
///   if (target === newest) return true;
///   try { return realpathSync(link) === realpathSync(newest); } catch { return false; }
/// }
/// ```
fn is_our_link(
    link: &Path,
    newest: &Path,
) -> bool {
    let metadata: fs::Metadata = match fs::symlink_metadata(link) {
        Ok(found) => found,
        Err(_) => return false,
    };
    if !metadata.file_type().is_symlink() {
        return false;
    }
    let target: PathBuf = match fs::read_link(link) {
        Ok(found) => found,
        Err(_) => return false,
    };
    if target == newest {
        return true;
    }
    let link_real: Result<PathBuf, std::io::Error> = fs::canonicalize(link);
    let newest_real: Result<PathBuf, std::io::Error> = fs::canonicalize(newest);
    return matches!((link_real, newest_real), (Ok(left), Ok(right)) if left == right);
}

/// What:
/// Makes `~/.local/bin/chromapm` link to the newest installed copy when `chromapm` is not found on `PATH`.
/// Why:
/// A start-file line in a new terminal finds the program through that link,
/// and a foreign file where the link would go is named instead of replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkTheNewestCopyIntoThePersonsBinFolder(home, env, variable): LinkOutcome { ... }
/// ```
pub(crate) fn link_the_newest_copy_into_the_persons_bin_folder(
    home: &Path,
    env: &EnvMap,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<LinkOutcome, ToolchainError> {
    #[cfg(not(unix))]
    {
        // On Windows nothing of this is built: a link and the PATH of a new terminal follow Windows' own rules.
        let _ = (home, env, variable);
        return Ok(LinkOutcome::NothingIsBuiltOnWindows);
    }
    #[cfg(unix)]
    {
        // What: the path where the link goes.
        // Why: this is the name a start-file line looks for in a new terminal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const link = join(personBinDir(home), THE_PROGRAM_NAME);
        // ```
        let link: PathBuf = person_bin_dir(home).join(THE_PROGRAM_NAME);
        // What: the newest installed copy the link targets.
        // Why: it is the stable entry that follows the newest version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newest = newestCopyPath(home, env);
        // ```
        let newest: PathBuf = newest_copy_path(home, env);
        let entry_there: bool = match fs::symlink_metadata(&link) {
            Ok(_) => true,
            Err(problem) if problem.kind() == ErrorKind::NotFound => false,
            Err(problem) => {
                return Err(ToolchainError::failure(format!(
                    "cannot inspect {}: {problem}",
                    shown_in_a_sentence(&link)
                )));
            }
        };
        if entry_there {
            if is_our_link(&link, &newest) {
                return Ok(LinkOutcome::Linked {
                    changed: false,
                    target: newest,
                });
            }
            // What: a program that can be started stands there, such as the account-wide copy that
            // `chromapm install --global` links.
            // Why: a new terminal finds it by this name, so there is nothing to make and nothing to warn about.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isExecutableFile(link)) return { kind: 'already-on-path' };
            // ```
            if is_an_executable_file(&link) {
                return Ok(LinkOutcome::ChromapmAlreadyOnPath);
            }
            return Ok(LinkOutcome::ForeignEntry {
                path: link,
            });
        }
        let folders: Vec<PathBuf> = path_folders_a_new_terminal_begins_with(variable);
        if chromapm_is_found_in(&folders) {
            return Ok(LinkOutcome::ChromapmAlreadyOnPath);
        }
        if !newest.is_file() {
            return Ok(LinkOutcome::NoNewestCopy {
                path: newest,
            });
        }
        atomic_symlink(&link, &newest)?;
        return Ok(LinkOutcome::Linked {
            changed: true,
            target: newest,
        });
    }
}

/// What:
/// A path under `home` shown with `~/`,
/// or with its hidden characters escaped when it is elsewhere.
/// Why:
/// A message names the person's own files by the short spelling the rest of `init` uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownUnderHome(path: string, home: string): string {
///   const relative = relativeTo(home, path);
///   return relative.startsWith('..') ? shownInASentence(path) : `~/${relative}`;
/// }
/// ```
pub(crate) fn shown_under_home(
    path: &Path,
    home: &Path,
) -> String {
    return match path.strip_prefix(home) {
        Ok(relative) => format!("~/{}", shown_in_a_sentence(relative)),
        Err(_) => shown_in_a_sentence(path),
    };
}
