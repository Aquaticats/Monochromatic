//! What:
//! The mark that `chromapm forbid` leaves for a linked worktree,
//! beside the place of that worktree's allowed copy.
//! Why:
//! A worktree may use the folders its main checkout is allowed,
//! so taking its own copy away would not end that,
//! and the shell hooks look for this mark.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-worktrees-a-person-forbade.ts
//! export function recordWorktreeForbidden(env: EnvMap, home: string, checkout: string): void
//! export function removeWorktreeForbidden(env: EnvMap, home: string, checkout: string): void
//! export function isWorktreeForbidden(env: EnvMap, home: string, checkout: string): boolean
//! ```

/// Imports the file-system module the files and folders here are read and written through.
use std::fs;
/// Imports the borrowed and the owned path type.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`,
/// the one failure type every toolchain command answers with.
use super::error::ToolchainError;
/// Imports `EnvMap` from `super::scope`,
/// which names the person's state folder.
use super::scope::EnvMap;
/// Imports `write_atomically_with_mode` from `super::util`,
/// the temporary-beside-and-rename write that makes a file private and changes it in one step.
use super::util::write_atomically_with_mode;
/// Imports where the allowed copies stand and how their private folders are made.
use super::where_a_persons_allowances_stand::{
    PRIVATE_FILE_MODE,
    allowed_list_file,
    allowed_lists_root,
    make_private_folders,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The file name a `chromapm forbid` typed in a linked worktree leaves beside its allowed copy.
/// Why:
/// The worktree would otherwise keep using what its main checkout is allowed,
/// and a person taking the allowance back in a worktree expects that allowance to stop there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKTREE_FORBIDDEN_FILE_NAME = 'forbidden'
/// ```
pub const WORKTREE_FORBIDDEN_FILE_NAME: &str = "forbidden";

/// What:
/// Answers the marker file a `chromapm forbid` in a linked worktree leaves.
/// Why:
/// The shell hooks and `doctor` need the same path the writer uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function worktreeForbiddenFile(env: EnvMap, home: string, checkout: string): string {
///   return join(dirname(allowedListFile(env, home, checkout)), WORKTREE_FORBIDDEN_FILE_NAME)
/// }
/// ```
pub fn worktree_forbidden_file(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<PathBuf, ToolchainError> {
    // What: `?` returns a failure when the checkout's allowed copy path cannot be named.
    // Why: the marker stands beside that copy.
    let allowed: PathBuf = allowed_list_file(env, home, checkout)?;
    let folder: &Path = match allowed.parent() {
        Some(folder) => folder,
        None => {
            return Err(ToolchainError::failure(format!(
                "the allowed list path {} has no folder for a worktree's forbidden marker",
                shown_in_a_sentence(&allowed)
            )));
        }
    };
    return Ok(folder.join(WORKTREE_FORBIDDEN_FILE_NAME));
}

/// What:
/// Writes the marker a `chromapm forbid` in a linked worktree leaves,
/// creating its private folders when they are missing.
/// Why:
/// A worktree may have had no allowed copy at all,
/// and then rule 4 would still apply without a marker;
/// writing it makes `forbid` win there too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordWorktreeForbidden(env: EnvMap, home: string, checkout: string): void {
///   const marker = worktreeForbiddenFile(env, home, checkout)
///   const root = allowedListsRoot(env, home)
///   makePrivateFolders(dirname(root), dirname(marker))
///   writeAtomicallyWithMode(marker, Buffer.from('forbidden\n'), 0o600)
/// }
/// ```
pub fn record_worktree_forbidden(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<(), ToolchainError> {
    // What: `?` returns a failure when the marker path cannot be named.
    // Why: a marker whose path is unknown cannot be written.
    let marker: PathBuf = worktree_forbidden_file(env, home, checkout)?;
    let Some(parent) = marker.parent() else {
        return Err(ToolchainError::failure(format!(
            "the worktree forbidden marker {} has no folder to write it in",
            shown_in_a_sentence(&marker)
        )));
    };
    let root: PathBuf = allowed_lists_root(env, home);
    let Some(base) = root.parent() else {
        return Err(ToolchainError::failure(format!(
            "the allowed lists folder {} has no folder above it to make",
            shown_in_a_sentence(&root)
        )));
    };
    // What: `?` returns a failure to make the private folders or to write the marker.
    // Why: either failure leaves the marker absent and rule 4 still applying.
    make_private_folders(base, parent)?;
    write_atomically_with_mode(&marker, b"forbidden\n", Some(PRIVATE_FILE_MODE))?;
    return Ok(());
}

/// What:
/// Removes the marker a `chromapm forbid` in a linked worktree leaves,
/// when there is one.
/// Why:
/// `chromapm allow` or `chromapm install` in the worktree restores its allowance,
/// and the marker must not keep rule 2 from holding there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeWorktreeForbidden(env: EnvMap, home: string, checkout: string): void {
///   const marker = worktreeForbiddenFile(env, home, checkout)
///   try { unlinkSync(marker) } catch (error) { if (error.code !== 'ENOENT') throw error }
/// }
/// ```
pub fn remove_worktree_forbidden(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<(), ToolchainError> {
    // What: `?` returns a failure when the marker path cannot be named.
    // Why: the removal names the exact marker beside the allowed copy.
    let marker: PathBuf = worktree_forbidden_file(env, home, checkout)?;
    match fs::remove_file(&marker) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot remove the worktree forbidden marker {}: {error}",
                shown_in_a_sentence(&marker)
            )));
        }
    }
    return Ok(());
}

/// What:
/// Answers whether a linked worktree has the marker a `chromapm forbid` there leaves.
/// Why:
/// `doctor` reports which rule holds,
/// and a forbidden worktree is rule 5 no matter what its own list says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isWorktreeForbidden(env: EnvMap, home: string, checkout: string): boolean {
///   return existsSync(worktreeForbiddenFile(env, home, checkout))
/// }
/// ```
pub fn is_worktree_forbidden(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<bool, ToolchainError> {
    // What: `?` returns a failure when the marker path cannot be named.
    // Why: the caller needs a yes or no about that exact file.
    let marker: PathBuf = worktree_forbidden_file(env, home, checkout)?;
    return Ok(marker.is_file());
}
