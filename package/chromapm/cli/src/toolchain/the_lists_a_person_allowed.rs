//! What:
//! The copies of the folder lists a person allowed on this computer:
//! one copy of the allowed list bytes for each checkout under the person's state folder,
//! and the writes `chromapm install`,
//! `chromapm allow` and `chromapm forbid` make.
//! Why:
//! The shell hooks of another run compare a checkout's list with its allowed copy byte for byte,
//! with no hash,
//! no program and no shared record file,
//! so two installs in different checkouts write different files and no allowance is lost.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-lists-a-person-allowed.ts
//! export function allowList(env: EnvMap, home: string, checkout: string, listBytes: Uint8Array): AllowWrite
//! export function forbidList(env: EnvMap, home: string, checkout: string): ForbidWrite
//! export function isListAllowed(env: EnvMap, home: string, checkout: string, listBytes: Uint8Array): boolean
//! ```

/// Imports the file-system module the allowed copies are read and written through.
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
/// Imports the folder's no-borrow marker and the borrowed-allowance record,
/// which `forbid` writes or removes and `allow` takes away.
use super::the_borrowed_allowance_of_a_folder::{
    SAME_ALLOWANCE_AS_FILE_NAME,
    record_forbidden,
    remove_forbidden,
    remove_same_allowance_as,
};
/// Imports `write_atomically_with_mode` from `super::util`,
/// the temporary-beside-and-rename write that makes the copy private and changes it in one step.
use super::util::write_atomically_with_mode;
/// Imports where the allowed copies stand and how their private folders are made.
use super::where_a_persons_allowances_stand::{
    PRIVATE_FILE_MODE,
    allowed_list_file,
    allowed_list_file_for_physical_folder,
    allowed_lists_root,
    make_private_folders,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What one `chromapm allow` write or one `chromapm install` copy did:
/// the allowed copy's path and whether the copy changed.
/// Why:
/// A command reports whether it wrote the copy or found it already equal,
/// and tests and callers can tell a new copy from one already there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowWrite = { file: string; changed: boolean }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllowWrite {
    /// The allowed copy's path.
    pub file: PathBuf,
    /// Whether this call changed the allowed copy.
    pub changed: bool,
}

/// What:
/// What one `chromapm forbid` removal did:
/// the allowed copy's path and whether the copy or a borrowed record was removed.
/// Why:
/// `forbid` takes back the checkout's allowance and any borrowed one,
/// and a checkout with neither is told so rather than silently treated as changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForbidWrite = { file: string; removed: boolean; borrowRemoved: boolean }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForbidWrite {
    /// The allowed copy's path.
    pub file: PathBuf,
    /// Whether a copy was there and was removed.
    pub removed: bool,
    /// Whether a borrowed-allowance record was there and was removed.
    pub borrow_removed: bool,
}

/// What:
/// Whether the checkout's allowed copy holds exactly `list_bytes`.
/// Why:
/// The hooks ask the same question by comparing the two files,
/// and a test asks it here before and after `allow` and `forbid`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isListAllowed(env: EnvMap, home: string, checkout: string, listBytes: Uint8Array): boolean {
///   const file = allowedListFile(env, home, checkout)
///   try { return readFileSync(file).equals(listBytes) } catch (error) { if (error.code === 'ENOENT') return false; throw error }
/// }
/// ```
pub fn is_list_allowed(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
    list_bytes: &[u8],
) -> Result<bool, ToolchainError> {
    let file: PathBuf = allowed_list_file(env, home, checkout)?;
    return match fs::read(&file) {
        Ok(allowed) => Ok(allowed.as_slice() == list_bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot read the allowed list {}: {error}",
            shown_in_a_sentence(&file)
        ))),
    };
}

/// What:
/// Copies `list_bytes` to the checkout's allowed copy,
/// making its private folders and writing it in one step,
/// and leaves the copy alone when its bytes are already equal.
/// Why:
/// A person allows a list by its exact bytes,
/// and a later install that writes the same list keeps the file's inode and timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function allowList(env: EnvMap, home: string, checkout: string, listBytes: Uint8Array): AllowWrite {
///   const file = allowedListFile(env, home, checkout)
///   try { if (readFileSync(file).equals(listBytes)) return { file, changed: false } }
///   catch (error) { if (error.code !== 'ENOENT') throw error }
///   const root = allowedListsRoot(env, home)
///   makePrivateFolders(dirname(root), dirname(file))
///   writeAtomicallyWithMode(file, listBytes, 0o600)
///   return { file, changed: true }
/// }
/// ```
pub fn allow_list(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
    list_bytes: &[u8],
) -> Result<AllowWrite, ToolchainError> {
    let file: PathBuf = allowed_list_file(env, home, checkout)?;
    // What: compares the existing copy's bytes with the list bytes the person allowed.
    // Why: an equal copy is left untouched so its inode and timestamp stay as they were.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { if (readFileSync(file).equals(listBytes)) return { file, changed: false } } catch ...
    // ```
    match fs::read(&file) {
        Ok(existing) if existing.as_slice() == list_bytes => {
            // What: `?` returns the failure when the old forbid marker or borrowed record cannot be removed.
            // Why: an allowance restored here is the folder's own, and no earlier forbid or borrow may keep it away.
            remove_forbidden(env, home, checkout)?;
            remove_same_allowance_as(env, home, checkout)?;
            return Ok(AllowWrite {
                file,
                changed: false,
            });
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the allowed list {}: {error}",
                shown_in_a_sentence(&file)
            )));
        }
    }
    let Some(parent) = file.parent() else {
        return Err(ToolchainError::failure(format!(
            "the allowed list path {} has no folder to write it in",
            shown_in_a_sentence(&file)
        )));
    };
    let root: PathBuf = allowed_lists_root(env, home);
    let Some(base) = root.parent() else {
        return Err(ToolchainError::failure(format!(
            "the allowed lists folder {} has no folder above it to make",
            shown_in_a_sentence(&root)
        )));
    };
    make_private_folders(base, parent)?;
    write_atomically_with_mode(&file, list_bytes, Some(PRIVATE_FILE_MODE))?;
    // What: allowing a folder's list again clears the marker and borrowed record an earlier `forbid` left.
    // Why: the new allowance is the folder's own, and no older borrow or marker may override it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // removeForbidden(env, home, checkout)
    // removeSameAllowanceAs(env, home, checkout)
    // ```
    // What: `?` returns a failure to remove the old forbid marker or borrowed record.
    // Why: the folder's own allowance needs neither beside it.
    remove_forbidden(env, home, checkout)?;
    remove_same_allowance_as(env, home, checkout)?;
    return Ok(AllowWrite {
        file,
        changed: true,
    });
}

/// What:
/// Removes the checkout's allowed copy,
/// then removes each folder from its parent upward that is empty,
/// stopping at the folder above `allowed-lists`.
/// Why:
/// `chromapm forbid` takes the allowance back whatever bytes the checkout's list holds now,
/// and leaves no empty folders of its own behind while another checkout's copy keeps shared folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forbidList(env: EnvMap, home: string, checkout: string): ForbidWrite {
///   const file = allowedListFile(env, home, checkout)
///   try { unlinkSync(file) } catch (error) { if (error.code === 'ENOENT') return { file, removed: false }; throw error }
///   const stop = dirname(allowedListsRoot(env, home))
///   for (let folder = dirname(file); folder !== stop; folder = dirname(folder)) {
///     try { rmdirSync(folder) } catch (error) { if (error.code === 'ENOTEMPTY') break; if (error.code !== 'ENOENT') throw error }
///   }
///   return { file, removed: true }
/// }
/// ```
pub fn forbid_list(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<ForbidWrite, ToolchainError> {
    let file: PathBuf = allowed_list_file(env, home, checkout)?;
    let removed: bool = match fs::remove_file(&file) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot remove the allowed list {}: {error}",
                shown_in_a_sentence(&file)
            )));
        }
    };
    // What: removes any borrowed-allowance record this folder has.
    // Why: taking the folder's allowance back must also end what it borrowed from another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const borrowRemoved = removeSameAllowanceAs(env, home, checkout)
    // ```
    let borrow_removed: bool = remove_same_allowance_as(env, home, checkout)?;
    // What: writes the no-borrow marker for this folder.
    // Why: a later record must not take effect until `allow` clears this marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recordForbidden(env, home, checkout)
    // ```
    record_forbidden(env, home, checkout)?;
    if !removed {
        return Ok(ForbidWrite {
            file,
            removed: false,
            borrow_removed,
        });
    }
    let root: PathBuf = allowed_lists_root(env, home);
    let stop: Option<&Path> = root.parent();
    let mut directory: Option<&Path> = file.parent();
    // What: removes empty folders one step at a time, beginning beside the removed copy.
    // Why: a folder another checkout's copy still fills is not empty, and then no folder above it is either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (directory !== stop) { try { rmdirSync(directory) } catch ...; directory = dirname(directory) }
    // ```
    while let Some(current) = directory {
        if Some(current) == stop {
            break;
        }
        match fs::remove_dir(current) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) if error.kind() == std::io::ErrorKind::DirectoryNotEmpty => break,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot remove the empty folder {}: {error}",
                    shown_in_a_sentence(current)
                )));
            }
        }
        directory = current.parent();
    }
    return Ok(ForbidWrite {
        file,
        removed: true,
        borrow_removed,
    });
}

/// What:
/// Removes the allowed copy and borrowed-allowance record of a folder that is gone,
/// then each folder from the allowed copy's parent upward that is empty,
/// stopping at the folder above `allowed-lists`.
/// Why:
/// `chromapm forget` and the first take-over clean up a folder that was deleted,
/// and a `forbidden` marker beside the copy is a person's refusal that always stays.
/// A run that may not write removes nothing.
/// The answer is whether one of the two files was removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeAllowanceOfAFolderThatIsGone(root: string, physical: string, write: boolean): boolean {
///   if (!write) return false
///   const file = allowedListFileForPhysicalFolder(root, physical)
///   let removed = false
///   for (const path of [file, join(dirname(file), 'same-allowance-as')]) {
///     try { unlinkSync(path); removed = true }
///     catch (error) { if (error.code === 'ENOENT') continue; say(`chromapm: warning: cannot remove ${path}: ${error}`) }
///   }
///   if (!removed) return false
///   const stop = dirname(root)
///   for (let folder = dirname(file); folder !== stop; folder = dirname(folder)) {
///     try { rmdirSync(folder) } catch (error) {
///       if (error.code === 'ENOTEMPTY') break
///       if (error.code !== 'ENOENT') { say(`chromapm: warning: cannot remove the empty folder ${folder}: ${error}`); break }
///     }
///   }
///   return true
/// }
/// ```
pub(crate) fn remove_allowance_of_a_folder_that_is_gone(
    allowed_lists_root: &Path,
    physical_folder: &Path,
    write: bool,
) -> bool {
    // What: whether this run may change the state folder.
    // Why: a dry run or `list` must leave a deleted folder's allowance in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!write) return
    // ```
    if !write {
        return false;
    }
    // What: the gone folder's allowed copy path.
    // Why: both allowance files stand beside that copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = allowedListFileForPhysicalFolder(root, physical)
    // ```
    let file: PathBuf =
        match allowed_list_file_for_physical_folder(allowed_lists_root, physical_folder) {
            Ok(file) => file,
            Err(error) => {
                crate::notices::say(&format!("chromapm: warning: {}", error.text()));
                return false;
            }
        };
    // What: the folder holding the allowed copy and its records.
    // Why: the borrowed record sits beside the copy and the empty-folder walk starts there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = dirname(file)
    // ```
    let Some(folder) = file.parent() else {
        return false;
    };
    // What: the borrowed-allowance record's path.
    // Why: a gone folder must leave neither that record nor its allowed copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const borrowed = join(folder, 'same-allowance-as')
    // ```
    let borrowed: PathBuf = folder.join(SAME_ALLOWANCE_AS_FILE_NAME);
    // What: whether at least one of the two files was removed.
    // Why: only then is walking the empty folders above them useful,
    //  and a folder that had neither file keeps another folder's shared parents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let removedAny = false
    // ```
    let mut removed_any: bool = false;
    for (path, label) in [
        (&file, "the allowed list"),
        (&borrowed, "the borrowed allowance"),
    ] {
        match fs::remove_file(path) {
            Ok(()) => removed_any = true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                crate::notices::say(&format!(
                    "chromapm: warning: cannot remove {label} {}: {error}",
                    shown_in_a_sentence(path)
                ));
            }
        }
    }
    if !removed_any {
        return false;
    }
    // What: the folder above `allowed-lists`, where the walk upward stops.
    // Why: the walk removes empty folders up to and including `allowed-lists` but never its parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stop = dirname(root)
    // ```
    let stop: Option<&Path> = allowed_lists_root.parent();
    let mut directory: Option<&Path> = Some(folder);
    while let Some(current) = directory {
        if Some(current) == stop {
            break;
        }
        match fs::remove_dir(current) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) if error.kind() == std::io::ErrorKind::DirectoryNotEmpty => break,
            Err(error) => {
                crate::notices::say(&format!(
                    "chromapm: warning: cannot remove the empty folder {}: {error}",
                    shown_in_a_sentence(current)
                ));
                break;
            }
        }
        directory = current.parent();
    }
    return true;
}
