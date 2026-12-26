//! What:
//!     Lists the paths Git tracks and says which of them are Markdown.
//! Why:
//!     Only tracked files are read,
//!     so an untracked draft or build output never becomes a passage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repositoryRoot(): string; trackedPaths(root: string): string[]; isMarkdownPath(path: string): boolean
//! ```

/// Import the call that reads the folder the command started in.
/// What:
///     `std::env::current_dir` returns the current working folder as an owned `PathBuf`;
///     its sibling `set_current_dir` changes the folder instead of reading it.
/// Why:
///     The checkout root search starts at the folder the command was started in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.cwd().
/// ```
use std::env;
/// Import the text type the operating system uses for names.
/// What:
///     `std::ffi::OsStr` is a borrowed name exactly as the operating system stores it;
///     its sibling `OsString` owns one,
///     and a plain `str` must be valid UTF-8,
///     which a folder name need not be.
/// Why:
///     The last part of a path comes as an `OsStr`,
///     so `.git` has to be one too before the two can be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path'; // answers a plain string
/// ```
use std::ffi::OsStr;
/// Import the file system call that checks for a checkout's `.git` entry.
/// What:
///     `std::fs::symlink_metadata` reads a path's own entry without following a symbolic link;
///     its sibling `metadata` follows a link to its target.
/// Why:
///     Checking whether `.git` exists in each parent folder finds the checkout root without running Git from a subfolder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync } from 'node:fs';
/// ```
use std::fs;
/// Import the error kind that tells a missing `.git` entry from an unreadable one.
/// What:
///     `std::io::ErrorKind::NotFound` names the operating system's "no such file" answer;
///     its siblings such as `PermissionDenied` describe other failures.
/// Why:
///     A parent folder without `.git` is normal while walking upward,
///     while any other failure must stop the search with its real error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io;
/// Import path parsing for the repository root and the Markdown extension check.
/// What:
///     `Path` is a borrowed file system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The repository root is an owned `PathBuf` returned to the listing,
///     and splitting a tracked path into its extension avoids matching a dot earlier in the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extname } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the type that runs `git ls-files`.
/// What:
///     `std::process::Command` starts another program and captures its streams;
///     its sibling `Child` is a program still running.
/// Why:
///     Git is the one authority on which paths are tracked in this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     Walks upward from the current folder to the checkout root holding a `.git` entry.
/// Why:
///     The settings file,
///     `git ls-files` and `file-enforcer outputs` all address the checkout root,
///     whatever folder the command starts in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryRoot(): string // throws when no parent holds .git
/// ```
pub(crate) fn repository_root() -> Result<PathBuf, String> {
    // `current_dir` reads the folder the command was started in as the first candidate.
    let current: PathBuf = env::current_dir().map_err(|error| {
        return format!(
            "cannot read the current folder: {error}; run duplicate-prose from inside the repository's Git checkout, then run it again"
        );
    })?;
    return repository_root_above(current.as_path());
}

/// What:
///     Walks upward from one folder to the nearest folder holding a `.git` entry.
/// Why:
///     A main checkout holds a `.git` folder and a linked worktree holds a `.git` file,
///     and a test can check both from a made-up folder without changing the folder the process runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryRootAbove(start: string): string // throws when no parent holds .git
/// ```
pub(crate) fn repository_root_above(start: &Path) -> Result<PathBuf, String> {
    // `let mut` lets the loop replace each candidate with its parent folder.
    // `.to_path_buf()` makes a path of our own from the borrowed one, so the error message can still name `start`.
    let mut candidate: PathBuf = start.to_path_buf();
    loop {
        // `join` builds the path of the `.git` entry in this candidate folder.
        let git_entry: PathBuf = candidate.join(".git");
        // `symlink_metadata` checks the entry without following a link, so a worktree's `.git` file counts.
        match fs::symlink_metadata(&git_entry) {
            // Finding `.git` makes this candidate the checkout root.
            Ok(_metadata) => {
                return Ok(candidate);
            }
            // A missing `.git` entry means this candidate is not the root, so the search goes up.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            // Any other failure reading `.git` must stop the search and name the path.
            Err(error) => {
                return Err(format!(
                    "{}: cannot check for checkout metadata: {error}; check that the folder is readable, then run duplicate-prose again",
                    git_entry.display()
                ));
            }
        }
        // `parent` gives the next folder upward while one exists.
        match candidate.parent() {
            // A parent folder becomes the next candidate after owning a copy of its path.
            Some(parent) => {
                candidate = parent.to_path_buf();
            }
            // Reaching the filesystem root with no `.git` entry means the command is outside a checkout.
            None => {
                return Err(format!(
                    "not inside a Git checkout: no .git entry was found at or above {}; run duplicate-prose from inside the repository's Git checkout, then run it again",
                    start.display()
                ));
            }
        }
    }
}

/// What:
///     Finds the main checkout that a linked worktree belongs to,
///     and answers a main checkout with itself.
/// Why:
///     Vectors and scores are kept by the hash of a text and cost money,
///     so all worktrees of a repository share one database.
///     A new worktree starts with a copy of it,
///     and what one copy paid for afterwards would be missing in the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mainCheckoutOf(root: string): string // throws when Git's own files cannot be read
/// ```
pub(crate) fn main_checkout_of(root: &Path) -> Result<PathBuf, String> {
    let git_entry: PathBuf = root.join(".git");
    // A folder named `.git` is what only a main checkout has.
    if git_entry.is_dir() {
        return Ok(root.to_path_buf());
    }
    let pointer: String = fs::read_to_string(&git_entry).map_err(|error| {
        return format!(
            "{}: cannot read which repository this worktree belongs to: {error}; check that the file is readable, then run duplicate-prose again",
            git_entry.display()
        );
    })?;
    // `strip_prefix` answers the rest of the text, or `None` when the text does not start that way.
    let Some(named) = pointer.trim().strip_prefix("gitdir:") else {
        return Err(format!(
            "{}: the file does not name a Git folder; repair the worktree with git worktree repair, then run duplicate-prose again",
            git_entry.display()
        ));
    };
    // `join` keeps a full path as it is and puts a relative one behind `root`.
    let own_git_folder: PathBuf = root.join(named.trim());
    let common_file: PathBuf = own_git_folder.join("commondir");
    let common: String = match fs::read_to_string(&common_file) {
        Ok(text) => text,
        // A submodule has a `.git` file too but shares no Git folder, so it keeps a database of its own.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(root.to_path_buf());
        }
        Err(error) => {
            return Err(format!(
                "{}: cannot read which Git folder the worktrees share: {error}; check that the file is readable, then run duplicate-prose again",
                common_file.display()
            ));
        }
    };
    // `canonicalize` turns `<repository>/.git/worktrees/<name>/../..` into `<repository>/.git`.
    let common_folder: PathBuf = fs::canonicalize(own_git_folder.join(common.trim())).map_err(
        |error| {
            return format!(
                "{}: names a Git folder that cannot be found: {error}; repair the worktree with git worktree repair, then run duplicate-prose again",
                common_file.display()
            );
        },
    )?;
    // The Git folder of a bare repository has another name and no checkout around it.
    if common_folder.file_name() != Some(OsStr::new(".git")) {
        return Ok(root.to_path_buf());
    }
    return Ok(match common_folder.parent() {
        Some(main) => main.to_path_buf(),
        None => root.to_path_buf(),
    });
}

/// What:
///     Runs `git ls-files -z` at the checkout root and returns every tracked path in Git's order.
/// Why:
///     Running at the root gives root-relative paths from any starting folder,
///     NUL-separated output keeps names with spaces or line breaks as one path,
///     and a failed command stops the scan instead of silently reading nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackedPaths(root: string): string[] // throws with git's own error
/// ```
pub(crate) fn tracked_paths(root: &Path) -> Result<Vec<String>, String> {
    // `Command::new("git").args(["ls-files", "-z"])` lists every file in the index at the root folder.
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .map_err(|error| {
            return format!(
                "git ls-files: cannot run git: {error}; run duplicate-prose from inside the repository's Git checkout, then run it again"
            );
        })?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_string();
        return Err(format!(
            "git ls-files: exited with status {}: {stderr}; run duplicate-prose from inside the repository's Git checkout, then run it again",
            output.status
        ));
    }
    // `split(|byte| *byte == 0)` turns the NUL-terminated list into path byte slices.
    let mut paths: Vec<String> = Vec::new();
    for bytes in output.stdout.split(|byte| return *byte == 0) {
        if bytes.is_empty() {
            continue;
        }
        // `String::from_utf8` refuses a path that is not UTF-8 text.
        let path: String = String::from_utf8(bytes.to_vec()).map_err(|error| {
            return format!(
                "git ls-files: a tracked path is not UTF-8 text: {error}; rename the path to UTF-8 text or remove it from the repository, then run duplicate-prose again"
            );
        })?;
        paths.push(path);
    }
    return Ok(paths);
}

/// What:
///     Whether a repository-relative path names a Markdown file.
/// Why:
///     The scan reads `.md` and `.mdx` files,
///     and the never-compared pairs must name files the scan reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMarkdownPath(path: string): boolean {
///   const extension = extname(path).toLowerCase();
///   return extension === '.md' || extension === '.mdx';
/// }
/// ```
pub(crate) fn is_markdown_path(path: &str) -> bool {
    // `Path::new(path).extension()` gives the text after the final dot, when there is one.
    let Some(extension) = Path::new(path)
        .extension()
        .and_then(|value| return value.to_str())
    else {
        return false;
    };
    // `eq_ignore_ascii_case` accepts `.MD` and `.MDX` without allocating.
    return extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("mdx");
}

/// What:
///     The unit controls of tracked-file handling.
/// Why:
///     They check Markdown extension matching without starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tracked_files.test.ts
/// ```
#[cfg(test)]
#[path = "tracked_files_tests.rs"]
mod tests;
