//! What:
//! Finds the Git folder of the working folder the way Git discovers it.
//! Why:
//! The branch and the operation in progress are read from Git's own files,
//! so the search must honor `GIT_DIR`,
//! walk `.git` upwards,
//! stop at `GIT_CEILING_DIRECTORIES` and file-system boundaries,
//! and follow a `.git` file's `gitdir:` line
//! (Git 2.56.1 `setup.c:1560-1730`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function findGitsFolder(workingFolder: string, machine: MachineThePromptRunsOn): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads file metadata.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// Discovery checks whether `.git` is a folder or a file and compares file-system devices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix metadata methods.
/// What:
/// `MetadataExt` adds `.dev()` to file metadata on Unix.
/// Why:
/// Git stops at a different file-system device unless the discovery flag is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// // Node exposes `dev` on Stats directly.
/// ```
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// Discovery walks parent folders without owning them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function findGitsFolder(workingFolder: string, machine: MachineThePromptRunsOn): string | undefined;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is only lent.
/// Why:
/// The walked folder and the found Git folder are owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment variables Git's discovery reads.
/// Why:
/// Tests set `GIT_DIR` and the other discovery variables on this view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the ceiling helper.
/// What:
/// `ceiling_ancestor_of` picks the longest `GIT_CEILING_DIRECTORIES` ancestor.
/// Why:
/// Discovery stops before entering that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ceilingAncestorOf } from './reading_the_ceiling_directories.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_ceiling_directories::ceiling_ancestor_of;

/// Import the `.git` file reader.
/// What:
/// `git_folder_from_gitfile` resolves the folder named on a `gitdir:` line.
/// Why:
/// A linked worktree's `.git` is a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitFolderFromGitfile } from './reading_a_gitfile.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_a_gitfile::git_folder_from_gitfile;

/// Import the Git-folder check.
/// What:
/// `is_git_folder` checks that a folder has `HEAD`,
/// `objects` and `refs`.
/// Why:
/// Git skips a `.git` folder that fails the check and rejects an explicit `GIT_DIR`
/// that fails it (`setup.c:413-440` and `:1650-1700`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isGitFolder } from './checking_a_git_folder.ts';
/// ```
use crate::reading_what_is_known_at_once::checking_a_git_folder::is_git_folder;

/// The variable that names the Git folder explicitly.
const GIT_DIRECTORY_ENV_VAR: &str = "GIT_DIR";

/// The variable that lists ancestor folders the search must not enter.
const GIT_CEILING_DIRECTORIES_ENV_VAR: &str = "GIT_CEILING_DIRECTORIES";

/// The variable that lets the search cross file-system boundaries.
const GIT_DISCOVERY_ACROSS_FILESYSTEM_ENV_VAR: &str = "GIT_DISCOVERY_ACROSS_FILESYSTEM";

/// The name Git looks for in each folder.
const GIT_DIRECTORY_NAME: &str = ".git";

/// The integer Git reads as false in a Boolean environment variable.
const GIT_FALSE_NUMBER: i64 = 0;

/// What:
/// Reads one Git Boolean environment variable the way Git's `git_env_bool` does.
/// Why:
/// Git treats `true`,
/// `yes`,
/// `on` and positive numbers as true,
/// and `false`,
/// `no`,
/// `off`,
/// `0` and the empty text as false
/// (Git 2.56.1 `parse.c:175-216`).
/// An unreadable value counts as false here,
/// where Git would report an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flagIsOn(machine: MachineThePromptRunsOn, name: string): boolean {
///   const text = machine.variableText(name);
///   if (text === undefined) return false;
///   const lower = text.toLowerCase();
///   if (['true', 'yes', 'on'].includes(lower)) return true;
///   if (['false', 'no', 'off', ''].includes(lower)) return false;
///   const number = Number(lower);
///   return Number.isInteger(number) ? number !== 0 : false;
/// }
/// ```
fn flag_is_on(
    machine: &MachineThePromptRunsOn,
    name: &str,
) -> bool {
    // What:
    // `.variable_text` answers UTF-8 text only.
    // `let ... else` returns false when the variable is absent or not UTF-8.
    // Why:
    // An absent flag uses Git's default, which is false for this flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = machine.variableText(name);
    // if (text === undefined) return false;
    // ```
    let Some(text) = machine.variable_text(name) else {
        return false;
    };
    // What:
    // `.to_ascii_lowercase()` allocates a lowercase copy of the text.
    // Why:
    // Git's Boolean words are compared without case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lower = text.toLowerCase();
    // ```
    let lower: String = text.to_ascii_lowercase();
    // What:
    // `match` selects the Boolean spelling.
    // Why:
    // Git accepts the named words and integers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (lower) { ... }
    // ```
    return match lower.as_str() {
        // What: These words mean true in Git's Boolean parser.
        // Why: The flag turns discovery across file systems on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'true': case 'yes': case 'on': return true;
        // ```
        "true" | "yes" | "on" => true,
        // What: These words and the empty text mean false.
        // Why: The flag leaves the file-system boundary check on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'false': case 'no': case 'off': case '': return false;
        // ```
        "false" | "no" | "off" | "" => false,
        // What: Any other text is tried as an integer.
        // Why: Git takes a positive number as true and zero as false.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default:
        //   const parsed = Number(lower);
        //   return Number.isInteger(parsed) ? parsed !== 0 : false;
        // ```
        other => {
            // `.parse::<i64>()` reads a signed 64-bit integer.
            let parsed: Result<i64, std::num::ParseIntError> = other.parse::<i64>();
            // `match` handles the parsed number and the error.
            match parsed {
                // What: `Ok(number)` carries the parsed integer.
                // Why: A nonzero integer is true.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // number !== 0;
                // ```
                Ok(number) => number != GIT_FALSE_NUMBER,
                // What: `Err(_)` means the text is not an integer.
                // Why: This reader treats an invalid value as false rather than failing the prompt.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // false;
                // ```
                Err(_) => false,
            }
        }
    };
}

/// What:
/// Reads the file-system device number of one path.
/// Why:
/// Git compares the working folder's device with its parent's to detect a file-system boundary (`setup.c:1623-1720`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOf(path: string): number | undefined {
///   const st = tryStat(path);
///   return st?.dev;
/// }
/// ```
fn device_of(path: &Path) -> Option<u64> {
    // What:
    // `fs::metadata` follows symlinks and returns metadata or an error.
    // `match` turns the error into `None`.
    // Why:
    // A path whose device cannot be read cannot be crossed safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const st = tryStat(path);
    // if (st === undefined) return undefined;
    // ```
    let metadata: fs::Metadata = match fs::metadata(path) {
        // What: `Ok(metadata)` carries the path metadata.
        // Why: Its `.dev()` is the device number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // metadata;
        // ```
        Ok(metadata) => metadata,
        // What: `Err(_)` means the path could not be inspected.
        // Why: There is no device number to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        Err(_) => return None,
    };
    // What:
    // On Unix `.dev()` reads the device number from the metadata;
    // on Windows every readable folder counts as one device so the walk keeps going.
    // Why:
    // Git stops at a different device unless the flag is set,
    // and Windows has no Unix device number on `Metadata`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const device = process.platform === 'win32' ? 0 : metadata.dev;
    // ```
    #[cfg(unix)]
    let device: u64 = metadata.dev();
    #[cfg(not(unix))]
    let device: u64 = {
        // `metadata` already proved the path exists; Windows treats every folder as one device.
        let _present = metadata;
        0
    };
    // What: `Some(device)` is the present answer.
    // Why: The search compares it with the parent's device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return device;
    // ```
    return Some(device);
}

/// What:
/// Resolves an explicit `GIT_DIR` value against the working folder.
/// Why:
/// Git interprets a relative `GIT_DIR` from the working folder,
/// and follows it when it names a gitfile (`setup.c:1150-1175`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderFromExplicitGitDir(value: string, workingFolder: string): string | undefined;
/// ```
fn folder_from_explicit_git_dir(
    value: &std::ffi::OsStr,
    working_folder: &Path,
) -> Option<PathBuf> {
    // What:
    // `value.is_empty()` checks for the empty path.
    // Why:
    // An empty `GIT_DIR` names no folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === '') return undefined;
    // ```
    if value.is_empty() {
        // An empty explicit path is no repository.
        return None;
    }
    // `PathBuf::from` builds an owned path from the variable's text.
    let given: PathBuf = PathBuf::from(value);
    // What:
    // `is_absolute` decides whether to join the working folder.
    // Why:
    // Git's relative `GIT_DIR` is relative to the working folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = isAbsolute(given) ? given : join(workingFolder, given);
    // ```
    let resolved: PathBuf = if given.is_absolute() {
        given
    } else {
        // `join` adds the separator when needed.
        working_folder.join(&given)
    };
    // What:
    // `match` checks whether the explicit path is a folder or a `.git` file.
    // Why:
    // Git accepts either a folder or a gitfile here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const st = tryStat(resolved);
    // if (st === undefined) return undefined;
    // if (st.isDirectory()) return resolved;
    // if (st.isFile()) return gitFolderFromGitfile(resolved);
    // return undefined;
    // ```
    let metadata: fs::Metadata = match fs::metadata(&resolved) {
        // What: `Ok(metadata)` carries the metadata of the explicit path.
        // Why: Its kind decides how to read the Git folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // metadata;
        // ```
        Ok(metadata) => metadata,
        // What: `Err(_)` means the explicit path does not exist.
        // Why: Git finds no repository.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        Err(_) => return None,
    };
    // A folder is a Git folder only when it passes Git's required-files check.
    if metadata.is_dir() {
        if is_git_folder(&resolved) {
            return Some(resolved);
        }
        return None;
    }
    // A regular file is a gitfile naming the Git folder.
    if metadata.is_file() {
        return git_folder_from_gitfile(&resolved);
    }
    // Any other file type is not a Git folder.
    return None;
}

/// What:
/// Finds the Git folder of one working folder.
/// Why:
/// The branch and operation readers need this folder,
/// and the design says to find it as Git does without starting `git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findGitsFolder(workingFolder: string, machine: MachineThePromptRunsOn): string | undefined;
/// ```
pub fn find_gits_folder(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
) -> Option<PathBuf> {
    // What:
    // `machine.variable` reads `GIT_DIR` without needing UTF-8.
    // `if let` handles the explicit-path branch before any walking.
    // Why:
    // An explicit `GIT_DIR` skips discovery entirely (`setup.c:1583-1590`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const explicit = machine.variable('GIT_DIR');
    // if (explicit !== undefined) return folderFromExplicitGitDir(explicit, workingFolder);
    // ```
    if let Some(explicit_value) = machine.variable(GIT_DIRECTORY_ENV_VAR) {
        // The explicit branch resolves the path and may follow a gitfile.
        return folder_from_explicit_git_dir(explicit_value, working_folder);
    }
    // What:
    // `ceiling_ancestor_of` returns the shallowest forbidden stop or `None`.
    // Why:
    // Walking must stop before entering that ancestor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopAt = ceilingAncestorOf(workingFolder, machine.variable('GIT_CEILING_DIRECTORIES'));
    // ```
    let stop_at: Option<PathBuf> = ceiling_ancestor_of(
        working_folder,
        machine.variable(GIT_CEILING_DIRECTORIES_ENV_VAR),
    );
    // What:
    // `!flag_is_on` makes the boundary check active when the flag is false or unset.
    // Why:
    // Git stops at a file-system boundary unless `GIT_DISCOVERY_ACROSS_FILESYSTEM` is true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneFilesystem = !flagIsOn(machine, 'GIT_DISCOVERY_ACROSS_FILESYSTEM');
    // ```
    let one_filesystem: bool =
        !flag_is_on(machine, GIT_DISCOVERY_ACROSS_FILESYSTEM_ENV_VAR);
    // What:
    // `to_path_buf` copies the borrowed starting folder into an owned path that can change.
    // Why:
    // The loop replaces it with each parent folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current = workingFolder;
    // ```
    let mut current: PathBuf = working_folder.to_path_buf();
    // What:
    // `loop` repeats until a branch returns.
    // Why:
    // Git checks each folder from the working folder up to the root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    // ```
    loop {
        // What:
        // `join` builds the `.git` candidate in this folder.
        // Why:
        // Git checks `.git` in each folder before moving up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(current, '.git');
        // ```
        let candidate: PathBuf = current.join(GIT_DIRECTORY_NAME);
        // What:
        // `fs::metadata` answers the candidate's kind when it exists.
        // `match` turns a missing candidate into `None`.
        // Why:
        // No `.git` here means the search moves to the parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = tryStat(candidate);
        // ```
        let metadata_option: Option<fs::Metadata> = match fs::metadata(&candidate) {
            // What: `Ok(metadata)` carries the candidate metadata.
            // Why: Its kind decides whether it is a folder, a gitfile or invalid.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // metadata;
            // ```
            Ok(metadata) => Some(metadata),
            // A missing `.git` lets the search move upward.
            Err(_) => None,
        };
        // `if let` handles a `.git` that exists.
        if let Some(metadata) = metadata_option {
            // What:
            // `is_dir` tells a `.git` folder from a file.
            // Why:
            // A valid folder is the Git folder; Git skips an invalid one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (metadata.isDirectory() && isGitFolder(candidate)) return candidate;
            // ```
            if metadata.is_dir() {
                if is_git_folder(&candidate) {
                    // The valid `.git` folder is the answer.
                    return Some(candidate);
                }
            } else if metadata.is_file() {
                // What:
                // `is_file` checks for the `gitdir:` form.
                // `else if` handles it only when `.git` is not a folder.
                // Why:
                // A linked worktree has a `.git` file instead of a folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return gitFolderFromGitfile(candidate);
                // ```
                return git_folder_from_gitfile(&candidate);
            } else {
                // What: `else` means `.git` exists but is neither a folder nor a regular file.
                // Why:
                // Git treats that as an invalid gitfile and stops here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
        }
        // What:
        // `parent()` lends the folder above this one, or `None` at the root.
        // Why:
        // The next branch checks the ceiling and the file-system boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(current);
        // ```
        let parent_option: Option<&Path> = current.parent();
        // `?` returns no repository when the walk reached the root.
        let parent: &Path = parent_option?;
        // What:
        // `stop_at.as_deref()` lends the optional ceiling as a path.
        // Why:
        // Equality with the next parent means Git must stop before entering it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stopAt !== undefined && parent === stopAt) return undefined;
        // ```
        if let Some(stop) = stop_at.as_deref() {
            // A parent that is the ceiling is not entered.
            if parent == stop {
                return None;
            }
        }
        // What:
        // `if one_filesystem` runs only when crossing is forbidden.
        // Why:
        // Git compares the two devices before entering the parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (oneFilesystem) {
        //   if (deviceOf(current) !== deviceOf(parent)) return undefined;
        // }
        // ```
        if one_filesystem {
            // `device_of` answers the devices; `?` leaves on a failed stat.
            let current_device: u64 = device_of(&current)?;
            let parent_device: u64 = device_of(parent)?;
            // Different devices mean a file-system boundary.
            if current_device != parent_device {
                return None;
            }
        }
        // What:
        // `parent.to_path_buf()` copies the borrowed parent into an owned path.
        // Why:
        // The next loop turn checks this parent's `.git`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current = parent;
        // ```
        current = parent.to_path_buf();
    }
}
