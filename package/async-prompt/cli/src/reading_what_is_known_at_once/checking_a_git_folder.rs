//! What:
//! Checks whether a folder has the files Git requires of a Git folder.
//! Why:
//! Git 2.56.1 `setup.c:413-440` checks `HEAD`,
//! the common folder,
//! its `objects` folder and its `refs` folder,
//! and `setup.c:982-987` applies that check to a `.git` file's target.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function isGitFolder(gitFolder: string): boolean;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files,
/// links and metadata.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// The check looks at `HEAD`,
/// `commondir`,
/// `objects` and `refs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync, readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The check receives a borrowed Git folder and looks below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function isGitFolder(gitFolder: string): boolean;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is only lent.
/// Why:
/// The common folder path is resolved from a relative `commondir` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// The file that names the folder holding shared repository files.
const COMMON_DIRECTORY_FILE: &str = "commondir";

/// The file every Git folder has for the current branch or commit.
const HEAD_FILE: &str = "HEAD";

/// The folder that holds the object database.
const OBJECTS_DIRECTORY: &str = "objects";

/// The folder that holds references.
const REFS_DIRECTORY: &str = "refs";

/// What:
/// Resolves the folder that holds this Git folder's shared files.
/// Why:
/// A linked worktree's Git folder has a `commondir` file pointing at the main repository's Git folder,
/// where `objects` and `refs` live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commonDirectory(gitFolder: string): string {
///   const pointer = join(gitFolder, 'commondir');
///   if (!isFile(pointer)) return gitFolder;
///   const text = tryReadFile(pointer);
///   if (text === undefined) return gitFolder;
///   const trimmed = text.trim();
///   if (trimmed === '') return gitFolder;
///   return isAbsolute(trimmed) ? trimmed : join(gitFolder, trimmed);
/// }
/// ```
fn common_directory(git_folder: &Path) -> PathBuf {
    // The `commondir` file exists only in a worktree's Git folder.
    let pointer: PathBuf = git_folder.join(COMMON_DIRECTORY_FILE);
    // What:
    // `.is_file()` tests for a readable regular file.
    // Why:
    // A missing `commondir` means this Git folder holds its own shared files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isFile(pointer)) return gitFolder;
    // ```
    if pointer.is_file() {
        // What:
        // `fs::read_to_string` reads the pointer's line as text.
        // `if let` runs only when the file can be read.
        // Why:
        // The line holds the path of the common folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = tryReadFile(pointer);
        // if (text !== undefined) {
        // ```
        let text_result: Result<String, std::io::Error> = fs::read_to_string(&pointer);
        if let Ok(text) = text_result {
            // What:
            // `.trim()` removes the line ending and surrounding spaces.
            // Why:
            // Git writes the path on one line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trimmed = text.trim();
            // ```
            let trimmed: &str = text.trim();
            // A blank pointer falls back to this folder.
            if !trimmed.is_empty() {
                // What:
                // `PathBuf::from` builds an owned path from the line's text.
                // Why:
                // The target may be absolute or relative.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const given = trimmed;
                // ```
                let given: PathBuf = PathBuf::from(trimmed);
                // What:
                // `is_absolute` chooses whether to join the Git folder.
                // Why:
                // Git resolves a relative `commondir` path against the Git folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return isAbsolute(given) ? given : join(gitFolder, given);
                // ```
                if given.is_absolute() {
                    return given;
                }
                // `join` adds the separator when needed.
                return git_folder.join(&given);
            }
        }
    }
    // What:
    // `git_folder.to_path_buf()` owns a copy of the borrowed path.
    // Why:
    // Without a usable `commondir` the folder itself is the common folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return gitFolder;
    // ```
    return git_folder.to_path_buf();
}

/// What:
/// Says whether a folder has the files Git checks for a Git folder.
/// Why:
/// Discovery skips a `.git` folder that fails this check and rejects a `.git`
/// file whose target fails it (`setup.c:413-440` and `:982-987`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isGitFolder(gitFolder: string): boolean {
///   const head = lstatTry(join(gitFolder, 'HEAD'));
///   if (head === undefined || (!head.isFile() && !head.isSymbolicLink())) return false;
///   const common = commonDirectory(gitFolder);
///   return isDirectory(join(common, 'objects')) && isDirectory(join(common, 'refs'));
/// }
/// ```
pub fn is_git_folder(git_folder: &Path) -> bool {
    // What:
    // `fs::symlink_metadata` reads `HEAD` without following a legacy symlink.
    // `match` turns an unreadable `HEAD` into `false`.
    // Why:
    // Git's `validate_headref` accepts a regular `HEAD` file or a symlink to a ref.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = lstatTry(join(gitFolder, 'HEAD'));
    // if (head === undefined) return false;
    // ```
    let head_metadata_result = fs::symlink_metadata(git_folder.join(HEAD_FILE));
    let head_metadata: fs::Metadata = match head_metadata_result {
        // What: `Ok(metadata)` carries the metadata of `HEAD` without following links.
        // Why: Its kind decides whether `HEAD` is a file or symlink.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // metadata;
        // ```
        Ok(metadata) => metadata,
        // What: `Err(_)` means there is no `HEAD`.
        // Why: A folder without `HEAD` is not a Git folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        Err(_) => return false,
    };
    // What:
    // `.file_type()` gives the kind of `HEAD`; `.is_file()` and `.is_symlink()` test it.
    // Why:
    // Git rejects a `HEAD` that is a directory or other special file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!head.isFile() && !head.isSymbolicLink()) return false;
    // ```
    let kind = head_metadata.file_type();
    if !kind.is_file() && !kind.is_symlink() {
        return false;
    }
    // The common folder holds `objects` and `refs` for a linked worktree too.
    let common: PathBuf = common_directory(git_folder);
    // What:
    // `.is_dir()` tests whether `objects` is a folder.
    // Why:
    // Git requires an object database folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isDirectory(join(common, 'objects'))) return false;
    // ```
    if !common.join(OBJECTS_DIRECTORY).is_dir() {
        return false;
    }
    // What:
    // `.is_dir()` tests whether `refs` is a folder.
    // Why:
    // Git requires a references folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isDirectory(join(common, 'refs'))) return false;
    // ```
    if !common.join(REFS_DIRECTORY).is_dir() {
        return false;
    }
    // What: `true` means every required file and folder is present.
    // Why: Discovery accepts this folder as a Git folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}
