//! What:
//! Reads a list of folders that is there already,
//! finds the checkout that holds one,
//! and says why a text cannot be a line of it.
//! Why:
//! `chromapm allow` and `chromapm forbid` also meet a list that a downloaded project brought,
//! which the writer never saw,
//! so every line is checked before a person is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading-a-list-that-is-there.ts
//! export function readList(scope: Scope): CheckoutFolderList
//! export function findCheckoutHoldingAList(start: string): string
//! export function whyAFolderCannotBeListed(folder: string): string | undefined
//! ```

/// Imports the file-system module the list is read through.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError`,
/// with which a list that cannot be used is answered.
use super::super::error::ToolchainError;
/// Imports the name of the plan,
/// which marks a checkout that has no list yet,
/// and the scope whose list is read.
use super::super::scope::{
    PLAN_FILE_NAME,
    Scope,
};
/// Imports the builder of the `install` command a person is told to run when there is no list.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports where the list stands in a checkout.
use super::{
    CHECKOUT_LIST_DIRECTORY_NAME,
    CHECKOUT_LIST_FILE_NAME,
    CHECKOUT_LIST_RELATIVE_PATH,
    list_file,
};
/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What one checked read of the list answered:
/// the file's path,
/// its folders in written order,
/// and its exact bytes.
/// Why:
/// `chromapm allow` needs the folder lines to show and the exact bytes to copy,
/// and the allowed copy must hold the bytes a person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutFolderList = { file: string; folders: string[]; bytes: Uint8Array }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckoutFolderList {
    /// The list file's path under the checkout.
    pub file: PathBuf,
    /// The folder lines in the order the file writes them.
    pub folders: Vec<String>,
    /// The exact bytes read.
    pub bytes: Vec<u8>,
}

/// What:
/// Answers why a text cannot be a line of the list,
/// or nothing when it can.
/// Why:
/// The writer asks it about folders it found on the disk,
/// and the reader about lines somebody else wrote,
/// so both hold to one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function whyAFolderCannotBeListed(folder: string): string | undefined {
///   if (folder === '') return 'is empty'
///   if (folder.includes(':')) return 'holds a colon'
///   if (/[\n\r]/.test(folder)) return 'holds a line break'
///   if (folder.includes('\0')) return 'holds a NUL character'
///   const climbs = folder.split('/').some((segment) => segment === '' || segment === '.' || segment === '..')
///   return climbs ? 'is not a relative path inside the checkout' : undefined
/// }
/// ```
pub(super) fn why_a_folder_cannot_be_listed(folder: &str) -> Option<&'static str> {
    if folder.is_empty() {
        return Some("is empty");
    }
    if folder.contains(':') {
        return Some("holds a colon");
    }
    if folder.contains('\n') || folder.contains('\r') {
        return Some("holds a line break");
    }
    if folder.contains('\0') {
        return Some("holds a NUL character");
    }
    for segment in folder.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Some("is not a relative path inside the checkout");
        }
    }
    return None;
}

/// What:
/// Reads the list file and checks every line is a relative folder inside the checkout with no colon or line break.
/// Why:
/// `chromapm allow` may meet a list that came with a downloaded project and did not come through the writer,
/// so the same rule is checked before a person is asked to allow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readList(scope: Scope): CheckoutFolderList {
///   const file = listFile(scope)
///   const bytes = readFileSync(file)
///   const text = bytes.toString('utf8')
///   if (text.includes('\r')) throw new Error(...)
///   const lines = text === '' ? [] : text.replace(/\n$/, '').split('\n')
///   const folders: string[] = []
///   for (const line of lines) { checkListFolder(file, line); folders.push(line) }
///   return { file, folders, bytes }
/// }
/// ```
pub fn read_list(scope: &Scope) -> Result<CheckoutFolderList, ToolchainError> {
    let file: PathBuf = list_file(scope);
    let bytes: Vec<u8> = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let install: String = the_command(scope.kind, "install", "");
            return Err(ToolchainError::failure(format!(
                "the checkout {} has no folders list {}; run `{install}` in it first",
                shown_in_a_sentence(&scope.root),
                shown_in_a_sentence(&file)
            )));
        }
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the folders list {}: {error}",
                shown_in_a_sentence(&file)
            )));
        }
    };
    let text: String = match String::from_utf8(bytes.clone()) {
        Ok(text) => text,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "the folders list {} is not valid UTF-8: {error}",
                shown_in_a_sentence(&file)
            )));
        }
    };
    if text.contains('\r') {
        return Err(ToolchainError::failure(format!(
            "the folders list {} holds a carriage return, which may not appear in a folder line",
            shown_in_a_sentence(&file)
        )));
    }
    let mut folders: Vec<String> = Vec::new();
    if !text.is_empty() {
        let mut lines: Vec<&str> = text.split('\n').collect();
        if lines.last() == Some(&"") {
            lines.pop();
        }
        for line in lines {
            let line_refusal: Option<&str> = if line.is_empty() {
                Some("is an empty line")
            } else if line.starts_with('/') {
                Some("is an absolute path")
            } else {
                why_a_folder_cannot_be_listed(line)
            };
            if let Some(reason_text) = line_refusal {
                return Err(ToolchainError::failure(format!(
                    "the folders list {} holds {line:?}, which {reason_text}",
                    shown_in_a_sentence(&file)
                )));
            }
            folders.push(line.to_string());
        }
    }
    return Ok(CheckoutFolderList {
        file,
        folders,
        bytes,
    });
}

/// What:
/// Finds the checkout whose folders list a shell hook reads,
/// moving from `start` to each parent until a folder holds `.chromapm/environment.list`,
/// and falling back to the nearest folder holding `chromapm.plan.jsonc` when no folder holds a list.
/// Why:
/// `chromapm allow` and `chromapm forbid` work in a downloaded project that carries only
/// `.chromapm/environment.list` and no plan,
/// and the hook finds the list from the current folder upwards the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findCheckoutHoldingAList(start: string): string {
///   const listRelative = '.chromapm/environment.list'
///   for (const directory of ancestors(start)) if (isFile(join(directory, listRelative))) return directory
///   for (const directory of ancestors(start)) if (isFile(join(directory, PLAN_FILE_NAME))) return directory
///   throw new Error(`no ${listRelative} or ${PLAN_FILE_NAME} in ${start} or any parent directory`)
/// }
/// ```
pub fn find_checkout_holding_a_list(start: &Path) -> Result<PathBuf, ToolchainError> {
    let list_relative: PathBuf =
        Path::new(CHECKOUT_LIST_DIRECTORY_NAME).join(CHECKOUT_LIST_FILE_NAME);
    // What: walks the starting folder and each parent looking for a folders list.
    // Why: a downloaded project may bring only `.chromapm/environment.list`,
    //  and the hook finds its checkout the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of ancestors(start)) if (isFile(join(directory, listRelative))) return directory
    // ```
    for directory in start.ancestors() {
        if directory.join(&list_relative).is_file() {
            return Ok(directory.to_path_buf());
        }
    }
    // What: when no folder holds a list, walks upward again for a plan.
    // Why: a checkout with a plan but no list is then still found,
    //  so `allow` can name the missing list and the install that writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of ancestors(start)) if (isFile(join(directory, PLAN_FILE_NAME))) return directory
    // ```
    for directory in start.ancestors() {
        if directory.join(PLAN_FILE_NAME).is_file() {
            return Ok(directory.to_path_buf());
        }
    }
    // What: a checkout with neither a list nor a plan is found by its `.git` entry.
    // Why: a plain Git worktree has no folders list yet and `allow --same-allowance-as` must still find its folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of ancestors(start)) if (existsSync(join(directory, '.git'))) return directory
    // ```
    for directory in start.ancestors() {
        if directory.join(".git").exists() {
            return Ok(directory.to_path_buf());
        }
    }
    return Err(ToolchainError::config(format!(
        "no {CHECKOUT_LIST_RELATIVE_PATH} or {PLAN_FILE_NAME} in {} or any parent directory; run chromapm inside a checkout, or use --global",
        shown_in_a_sentence(start)
    )));
}
