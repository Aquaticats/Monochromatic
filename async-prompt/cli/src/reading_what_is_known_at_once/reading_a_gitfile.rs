//! What:
//! Reads a `.git` file and answers the Git folder its `gitdir:` line names.
//! Why:
//! A linked worktree has a `.git` file instead of a folder,
//! and Git resolves its path from the line starting `gitdir: `
//! (Git 2.56.1 `setup.c:964-1000` and `:1005-1050`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function gitFolderFromGitfile(gitfile: string): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files and their metadata.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// A `.git` file is read and its target is checked as a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the operating system text type.
/// What:
/// `OsString` is an owned path or text the operating system allows.
/// Its sibling `String` requires UTF-8.
/// Why:
/// The path on the `gitdir:` line may hold bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a string in TS.
/// type OsString = string;
/// ```
use std::ffi::OsString;

/// Import the bytes-to-path conversion.
/// What:
/// `OsStringExt` adds `from_vec`,
/// which turns a byte list into an `OsString` on Unix.
/// Why:
/// The `gitdir:` line is read as bytes,
/// so its path keeps every byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = Buffer.from(bytes).toString('utf8');
/// // Node has no separate byte path type.
/// ```
#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The function borrows the `.git` file path and returns a new owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a string in TS.
/// function gitFolderFromGitfile(gitfile: string): string | undefined;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is only lent.
/// Why:
/// Resolving a relative `gitdir:` line creates a new path to return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the Git-folder check.
/// What:
/// `is_git_folder` checks that a folder has `HEAD`,
/// `objects` and `refs`.
/// Why:
/// Git's `read_gitfile_gently` accepts only a target that passes that check
/// (`setup.c:982-987`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isGitFolder } from './checking_a_git_folder.ts';
/// ```
use crate::reading_what_is_known_at_once::checking_a_git_folder::is_git_folder;

/// The exact text every `.git` file starts with.
/// Git rejects any other prefix (`setup.c:1040-1044`).
const GITDIR_LINE_PREFIX: &[u8] = b"gitdir: ";

/// The line-ending bytes Git removes from the end of the path.
const LINE_ENDING_BYTES: &[u8] = b"\n\r";

/// What:
/// Reads a `.git` file and resolves the Git folder named on its first line.
/// Why:
/// Git accepts an absolute path or a path relative to the folder holding the `.git` file
/// (`setup.c:976-981`),
/// and only accepts a target that is a Git folder
/// (`setup.c:982-987`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitFolderFromGitfile(gitfile: string): string | undefined {
///   const bytes = tryReadFile(gitfile);
///   if (bytes === undefined || !bytes.startsWith('gitdir: ')) return undefined;
///   const raw = bytes.slice(8).replace(/[\r\n]+$/, '');
///   if (raw.length === 0) return undefined;
///   const target = raw.startsWith('/') ? raw : join(dirname(gitfile), raw);
///   if (!isDirectory(target)) return undefined;
///   return target;
/// }
/// ```
pub fn git_folder_from_gitfile(gitfile: &Path) -> Option<PathBuf> {
    // What:
    // `fs::read` reads the whole file as bytes.
    // `.ok()?` turns a read failure into an early `None`.
    // Why:
    // A missing or unreadable `.git` file names no Git folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = tryReadFile(gitfile);
    // if (bytes === undefined) return undefined;
    // ```
    let bytes: Vec<u8> = fs::read(gitfile).ok()?;
    // What:
    // `.strip_prefix(...)` answers the bytes after the prefix when it matches.
    // `?` returns `None` from this function when the result is absent.
    // Why:
    // Git refuses a `.git` file whose text does not start with `gitdir: `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!bytes.startsWith('gitdir: ')) return undefined;
    // const afterPrefix = bytes.slice(8);
    // ```
    let after_prefix: &[u8] = bytes.strip_prefix(GITDIR_LINE_PREFIX)?;
    // What:
    // `trimmed` is a borrowed slice that starts as the whole path bytes.
    // Why:
    // Trailing line endings are removed without copying the bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let trimmed = afterPrefix;
    // ```
    let mut trimmed: &[u8] = after_prefix;
    // What:
    // `.last()` answers the last byte, and the `while let` loop runs while one is there.
    // Why:
    // Git removes every trailing line ending character before using the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (trimmed.length > 0 && (last(trimmed) === '\n' || last(trimmed) === '\r')) {
    //   trimmed = trimmed.slice(0, -1);
    // }
    // ```
    while let Some(last_byte) = trimmed.last().copied() {
        // `LINE_ENDING_BYTES.contains` checks the two line-ending bytes.
        if LINE_ENDING_BYTES.contains(&last_byte) {
            // What:
            // `trimmed[..trimmed.len() - 1]` lends all bytes but the last one.
            // Why:
            // One trailing line ending is removed per loop turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // trimmed = trimmed.slice(0, trimmed.length - 1);
            // ```
            trimmed = &trimmed[..trimmed.len() - 1];
        } else {
            // A non-line-ending byte ends the trimming loop.
            break;
        }
    }
    // What: `is_empty()` tests whether the path bytes are all gone.
    // Why:
    // Git refuses a `gitdir:` line with no path (`setup.c:1046-1049`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trimmed.length === 0) return undefined;
    // ```
    if trimmed.is_empty() {
        // An empty path names no folder.
        return None;
    }
    // What:
    // `OsString::from_vec` builds the operating system path text from the bytes.
    // Why:
    // The bytes may not be UTF-8, and `PathBuf` works with any bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = trimmed;
    // ```
    // What:
    // On Unix `OsString::from_vec` keeps the raw bytes of the `gitdir:` line,
    // while on Windows the same bytes are decoded as UTF-8 text into an `OsString`.
    // Why:
    // The Unix path must keep bytes that are not UTF-8, and Windows paths are Unicode text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const targetText = decodedText;
    // ```
    #[cfg(unix)]
    let target_text: OsString = OsString::from_vec(trimmed.to_vec());
    #[cfg(not(unix))]
    let target_text: OsString = {
        // What:
        // `String::from_utf8_lossy` turns the bytes into text, replacing invalid sequences with `\u{FFFD}`,
        // and `.into_owned()` takes the owned `String` out of the borrowed `Cow`.
        // Why:
        // A Windows `OsString` is built from Unicode text rather than raw bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoded = Buffer.from(trimmed).toString('utf8');
        // ```
        let decoded_text: String = String::from_utf8_lossy(trimmed).into_owned();
        // `OsString::from` wraps the owned text as a Windows path string.
        OsString::from(decoded_text)
    };
    // `PathBuf::from` turns the owned text into an owned path.
    let target_path: PathBuf = PathBuf::from(target_text);
    // What:
    // `is_absolute` chooses whether to resolve the path against the `.git` file's folder.
    // Why:
    // Git treats a relative `gitdir:` path as relative to that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = isAbsolute(target) ? target : join(dirname(gitfile), target);
    // ```
    let resolved: PathBuf = if target_path.is_absolute() {
        target_path
    } else {
        // What:
        // `gitfile.parent()` answers the folder holding the `.git` file.
        // Why:
        // A relative path is joined below that folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(gitfile) ?? '.';
        // ```
        let parent: &Path = match gitfile.parent() {
            // What: `Some(folder)` lends the parent folder.
            // Why: The relative target is joined below it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // folder;
            // ```
            Some(folder) => folder,
            // What: `None` means the path has no parent, as a relative file name could.
            // Why: Git resolves the relative path against the current folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // '.';
            // ```
            None => Path::new("."),
        };
        // `Path::join` adds the separator when needed.
        parent.join(&target_path)
    };
    // What:
    // `is_git_folder` checks `HEAD`, `objects` and `refs` below the target.
    // Why:
    // Git accepts only a path that is a Git folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isGitFolder(resolved)) return undefined;
    // ```
    if !is_git_folder(&resolved) {
        // A target that is not a Git folder answers no Git folder.
        return None;
    }
    // What: `Some(resolved)` hands the owned folder path back.
    // Why: The caller reads HEAD and marker files below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolved;
    // ```
    return Some(resolved);
}
