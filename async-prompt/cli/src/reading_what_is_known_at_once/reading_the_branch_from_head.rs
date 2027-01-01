//! What:
//! Reads the branch or short commit id from the Git folder's `HEAD` file.
//! Why:
//! The owner chose "Read HEAD instead" so the branch is known at once,
//! and chose "Wait for status" for a reftable repository whose `HEAD` holds
//! the placeholder `ref: refs/heads/.invalid`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type BranchFromHead =
//!   | { kind: 'on-branch'; name: string }
//!   | { kind: 'detached'; shortObjectId: string };
//! function readBranchFromHead(gitFolder: string): BranchFromHead | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files as text.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// The branch name or detached id is written in the Git folder's `HEAD` file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// Reading `HEAD` only needs to borrow the Git folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function readBranchFromHead(gitFolder: string): BranchFromHead | undefined;
/// ```
use std::path::Path;

/// The name of the file that holds the current branch or commit.
const HEAD_FILE_NAME: &str = "HEAD";

/// The prefix of a symbolic `HEAD` that names a branch under `refs/heads/`.
const BRANCH_REF_PREFIX: &str = "ref: refs/heads/";

/// The placeholder Git writes in `HEAD` when references use reftable.
/// Git 2.56.1 gave this text in a reftable repository's `HEAD`
/// while `git symbolic-ref HEAD` named the branch.
const REFTABLE_PLACEHOLDER: &str = "ref: refs/heads/.invalid";

/// How many hexadecimal characters of a detached commit id are shown.
/// Seven is Git's default short object id length in a small repository.
pub const SHORT_OBJECT_ID_LENGTH: usize = 7;

/// The number of hexadecimal characters in a SHA-1 object id.
const SHA1_OBJECT_ID_HEX_LENGTH: usize = 40;

/// The number of hexadecimal characters in a SHA-256 object id.
const SHA256_OBJECT_ID_HEX_LENGTH: usize = 64;

/// What:
/// What `HEAD` says about the current branch.
/// Why:
/// The prompt shows a branch name on a branch and a short commit id on a detached head.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BranchFromHead =
///   | { kind: 'on-branch'; name: string }
///   | { kind: 'detached'; shortObjectId: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BranchFromHead {
    /// The branch name after `ref: refs/heads/`.
    OnBranch(
        /// The name of the branch `HEAD` points at.
        String,
    ),
    /// The short hexadecimal object id of a detached `HEAD`.
    DetachedAtShortObjectId(
        /// The first characters of the object id `HEAD` holds.
        String,
    ),
}

/// What:
/// Reads `HEAD` from one Git folder and answers what it says.
/// Why:
/// The branch and short commit id are known at once without starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBranchFromHead(gitFolder: string): BranchFromHead | undefined {
///   const text = tryReadFile(join(gitFolder, 'HEAD'));
///   if (text === undefined) return undefined;
///   const line = text.split('\n')[0] ?? '';
///   if (line === 'ref: refs/heads/.invalid') return undefined;
///   if (line.startsWith('ref: refs/heads/')) {
///     const name = line.slice('ref: refs/heads/'.length);
///     return name === '' ? undefined : { kind: 'on-branch', name };
///   }
///   if (line.length !== 40 && line.length !== 64) return undefined;
///   if (!/^[0-9a-fA-F]+$/.test(line)) return undefined;
///   return { kind: 'detached', shortObjectId: line.slice(0, 7) };
/// }
/// ```
pub fn read_branch_from_head(git_folder: &Path) -> Option<BranchFromHead> {
    // What:
    // `join` builds the path of `HEAD` inside the Git folder,
    // and `fs::read_to_string` reads it as UTF-8.
    // `.ok()?` turns a read failure into `None`.
    // Why:
    // Without a readable `HEAD` there is no branch or object id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = tryReadFile(join(gitFolder, 'HEAD'));
    // if (text === undefined) return undefined;
    // ```
    let head_text: String = fs::read_to_string(git_folder.join(HEAD_FILE_NAME)).ok()?;
    // What:
    // `.lines()` yields each line without its line ending,
    // and `.next()` takes the first line.
    // Why:
    // Git reads the first line of `HEAD`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = text.split('\n')[0];
    // ```
    let first_line: Option<&str> = head_text.lines().next();
    // `?` leaves with `None` for an empty file.
    let line: &str = first_line?;
    // What:
    // `==` compares the whole first line with the reftable placeholder.
    // Why:
    // The owner chose "Wait for status": a reftable repository shows no branch at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line === 'ref: refs/heads/.invalid') return undefined;
    // ```
    if line == REFTABLE_PLACEHOLDER {
        // The status call will supply the branch for a reftable repository.
        return None;
    }
    // What:
    // `.strip_prefix(BRANCH_REF_PREFIX)` answers the branch name when the line
    // begins `ref: refs/heads/`.
    // Why:
    // That is how Git writes the current branch in `HEAD`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line.startsWith('ref: refs/heads/')) {
    // ```
    if let Some(name) = line.strip_prefix(BRANCH_REF_PREFIX) {
        // What: `is_empty()` tests for a missing branch name.
        // Why: `ref: refs/heads/` alone names no branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name === '') return undefined;
        // ```
        if name.is_empty() {
            // An empty branch name is not a branch.
            return None;
        }
        // What: `.to_string()` owns a copy of the branch name.
        // Why: The answer must outlive the borrowed `HEAD` text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'on-branch', name };
        // ```
        return Some(BranchFromHead::OnBranch(name.to_string()));
    }
    // What:
    // `line.len() == ...` compares the byte count with the two hash lengths.
    // `&&` and `||` combine the tests; the parentheses keep the two accepted lengths together.
    // Why:
    // A detached `HEAD` holds one full SHA-1 or SHA-256 object id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line.length !== 40 && line.length !== 64) return undefined;
    // ```
    let has_hash_length: bool =
        line.len() == SHA1_OBJECT_ID_HEX_LENGTH || line.len() == SHA256_OBJECT_ID_HEX_LENGTH;
    // A line of any other length is not an object id.
    if !has_hash_length {
        return None;
    }
    // What:
    // `all_hex` starts true and becomes false at a non-hexadecimal byte.
    // Why:
    // A `HEAD` line that is not hexadecimal is not a detached object id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let allHex = true;
    // ```
    let mut all_hex: bool = true;
    // `.bytes()` walks the line's bytes one at a time.
    for byte in line.bytes() {
        // What:
        // `is_ascii_hexdigit()` tests whether the byte is one of 0-9, a-f or A-F.
        // Why:
        // Git object ids are hexadecimal text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!/[0-9a-fA-F]/.test(String.fromCharCode(byte))) {
        // ```
        if !byte.is_ascii_hexdigit() {
            // A non-hexadecimal byte rejects this line.
            all_hex = false;
            // The loop can stop after the first bad byte.
            break;
        }
    }
    // A non-hexadecimal line names no detached object.
    if !all_hex {
        return None;
    }
    // What:
    // `line[..SHORT_OBJECT_ID_LENGTH]` lends the first characters of the object id.
    // Why:
    // The owner asked for the detached head to be shown short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const short = line.slice(0, 7);
    // ```
    let short_id: &str = &line[..SHORT_OBJECT_ID_LENGTH];
    // What:
    // `DetachedAtShortObjectId(short_id.to_string())` makes an owned short id.
    // Why: The answer must outlive the borrowed `HEAD` text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'detached', shortObjectId: short };
    // ```
    return Some(BranchFromHead::DetachedAtShortObjectId(
        short_id.to_string(),
    ));
}
