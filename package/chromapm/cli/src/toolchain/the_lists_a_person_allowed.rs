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
//! export const ALLOWED_LISTS_RELATIVE_PATH = 'monochromatic-dev/allowed-lists'
//! export function allowedListsRoot(env: EnvMap, home: string): string
//! export function allowedListFile(env: EnvMap, home: string, checkout: string): string
//! export function allowList(env: EnvMap, home: string, checkout: string, listBytes: Uint8Array): AllowWrite
//! export function forbidList(env: EnvMap, home: string, checkout: string): ForbidWrite
//! export function isListAllowed(env: EnvMap, home: string, checkout: string, listBytes: Uint8Array): boolean
//! ```

/// Imports the file-system module the allowed copies are read and written through.
use std::fs;
/// Imports the path components and the borrowed and owned path types.
use std::path::{
    Component,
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
/// the temporary-beside-and-rename write that makes the copy private and changes it in one step.
use super::util::write_atomically_with_mode;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The folder of allowed copies relative to the person's state folder.
/// Why:
/// The hooks and the README read one spelling,
/// and `${XDG_STATE_HOME:-$HOME/.local/state}` is the state folder the owner's tools use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALLOWED_LISTS_RELATIVE_PATH = 'monochromatic-dev/allowed-lists'
/// ```
pub const ALLOWED_LISTS_RELATIVE_PATH: &str = "monochromatic-dev/allowed-lists";

/// What:
/// The file name of one checkout's allowed copy inside the folder that mirrors its physical path.
/// Why:
/// A hook builds `<allowed-lists>/<physical path>/list`,
/// so the last part needs one spelling in the code and in the README.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALLOWED_LIST_FILE_NAME = 'list'
/// ```
pub const ALLOWED_LIST_FILE_NAME: &str = "list";

/// What:
/// The file name a `chromapm forbid` typed in a linked worktree leaves beside its allowed copy.
/// Why:
/// Rules 3 and 4 of the folder-list rules would otherwise let the worktree keep using the main checkout's allowance,
/// and a person taking the allowance back in a worktree expects that allowance to stop there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKTREE_FORBIDDEN_FILE_NAME = 'forbidden'
/// ```
pub const WORKTREE_FORBIDDEN_FILE_NAME: &str = "forbidden";

/// What:
/// The mode the allowed copy gets from its creation:
/// readable and writable by the person alone.
/// Why:
/// The copy lists checkouts of one account,
/// and no other account needs to read where they are or what their folders are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_FILE_MODE = 0o600
/// ```
const PRIVATE_FILE_MODE: u32 = 0o600;

/// What:
/// The mode of every folder from `allowed-lists` down to a checkout's copy:
/// usable by the person alone.
/// Why:
/// A folder another account can enter would let it read the paths and bytes of the allowed copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_DIRECTORY_MODE = 0o700
/// ```
#[cfg(unix)]
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;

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
/// the allowed copy's path and whether a copy was removed.
/// Why:
/// `forbid` takes back the checkout's allowance,
/// and a checkout with none is told so rather than silently treated as changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForbidWrite = { file: string; removed: boolean }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForbidWrite {
    /// The allowed copy's path.
    pub file: PathBuf,
    /// Whether a copy was there and was removed.
    pub removed: bool,
}

/// What:
/// `${XDG_STATE_HOME:-$HOME/.local/state}`.
/// Why:
/// The owner's state folder is where a person's own allowances live,
/// apart from the checkout they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateHome(env: EnvMap, home: string): string {
///   return env.XDG_STATE_HOME ?? join(home, '.local', 'state')
/// }
/// ```
fn state_home(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return match env.get("XDG_STATE_HOME") {
        Some(directory) => PathBuf::from(directory),
        None => home.join(".local").join("state"),
    };
}

/// What:
/// Answers the folder that holds one subfolder per checkout's allowed copy.
/// Why:
/// The copy's path hangs off one folder,
/// and the hooks and the writer name it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function allowedListsRoot(env: EnvMap, home: string): string {
///   return join(stateHome(env, home), ALLOWED_LISTS_RELATIVE_PATH)
/// }
/// ```
pub fn allowed_lists_root(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return state_home(env, home).join(ALLOWED_LISTS_RELATIVE_PATH);
}

/// What:
/// Answers the file that holds one checkout's allowed copy:
/// `<allowed-lists>/<the checkout's physical path>/list`,
/// with the checkout's leading `/` left out so its segments become folders below `allowed-lists`.
/// Why:
/// Every checkout owns one file,
/// so no tab or length limit applies to the path and two checkouts never share a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function allowedListFile(env: EnvMap, home: string, checkout: string): string {
///   const canonical = realpathSync(checkout)
///   return join(allowedListsRoot(env, home), canonical.replace(/^\//, ''), ALLOWED_LIST_FILE_NAME)
/// }
/// ```
pub fn allowed_list_file(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<PathBuf, ToolchainError> {
    let canonical: PathBuf = match fs::canonicalize(checkout) {
        Ok(path) => path,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot resolve the checkout {} to find its allowed list: {error}",
                shown_in_a_sentence(checkout)
            )));
        }
    };
    let mut file: PathBuf = allowed_lists_root(env, home);
    for component in canonical.components() {
        match component {
            Component::RootDir => continue,
            Component::CurDir => continue,
            Component::Normal(part) => file.push(part),
            Component::ParentDir => {
                return Err(ToolchainError::failure(format!(
                    "the checkout {} resolves to a path that climbs with .., so its allowed list has no place",
                    shown_in_a_sentence(&canonical)
                )));
            }
            Component::Prefix(_) => {
                return Err(ToolchainError::failure(format!(
                    "the checkout {} starts with a path prefix this computer cannot lay out as folders",
                    shown_in_a_sentence(&canonical)
                )));
            }
        }
    }
    file.push(ALLOWED_LIST_FILE_NAME);
    return Ok(file);
}

/// What:
/// Creates one folder with the owner-only mode,
/// or checks that a folder already there is a folder and gives it that mode.
/// Why:
/// The folders below `allowed-lists` must be `0700` whatever the account's file creation mask is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivateDirectory(path: string): void {
///   try { mkdirSync(path) } catch (error) { if (error.code !== 'EEXIST' || !statSync(path).isDirectory()) throw error }
///   chmodSync(path, 0o700)
/// }
/// ```
fn make_private_directory(path: &Path) -> Result<(), ToolchainError> {
    // What: `fs::create_dir` makes one folder and fails when the path is already there.
    // Why: each folder in the chain is made in turn so the private mode is put on the folder this write made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(path) } catch (error) { ... }
    // ```
    match fs::create_dir(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            match fs::metadata(path) {
                Ok(metadata) if metadata.is_dir() => {}
                Ok(_) => {
                    return Err(ToolchainError::failure(format!(
                        "cannot make the private folder {} because a file is there",
                        shown_in_a_sentence(path)
                    )));
                }
                Err(metadata_error) => {
                    return Err(ToolchainError::failure(format!(
                        "cannot read the folder {} to give it its private mode: {metadata_error}",
                        shown_in_a_sentence(path)
                    )));
                }
            }
        }
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot make the private folder {}: {error}",
                shown_in_a_sentence(path)
            )));
        }
    }
    // What: on Unix, `fs::Permissions::from_mode(0o700)` puts the owner-only bits on the folder.
    // Why: the mode `create_dir` asks for is cut by the account's mask, and the rule says the folders are `0700`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onUnix(() => chmodSync(path, 0o700))
    // ```
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`,
        /// which carries the mode bits of a file or folder.
        use std::os::unix::fs::PermissionsExt;
        if let Err(error) =
            fs::set_permissions(path, fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE))
        {
            return Err(ToolchainError::failure(format!(
                "cannot give the folder {} its private mode: {error}",
                shown_in_a_sentence(path)
            )));
        }
    }
    return Ok(());
}

/// What:
/// Makes the base folder and every folder from `directory` down to the copy,
/// with the owner-only mode on `base` and each folder below it.
/// Why:
/// The copy needs its whole path laid out before the one-step write,
/// and `create_dir_all` would leave the folders with the account's mask instead of `0700`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivateFolders(base: string, directory: string): void {
///   mkdirSync(dirname(base), { recursive: true })
///   makePrivateDirectory(base)
///   let current = base
///   for (const part of relative(base, directory).split('/')) {
///     current = join(current, part)
///     makePrivateDirectory(current)
///   }
/// }
/// ```
fn make_private_folders(
    base: &Path,
    directory: &Path,
) -> Result<(), ToolchainError> {
    // What: `fs::create_dir_all` makes the state folder above `base` when it is missing.
    // Why: the folder `monochromatic-dev` and the folders below it are then made one by one with `0700`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(base), { recursive: true })
    // makePrivateDirectory(base)
    // ```
    if let Some(parent) = base.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot make the state folder {} for the allowed list: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    make_private_directory(base)?;
    let relative: &Path = match directory.strip_prefix(base) {
        Ok(relative) => relative,
        Err(_) => {
            return Err(ToolchainError::failure(format!(
                "cannot lay out the allowed list folder {} below {}",
                shown_in_a_sentence(directory),
                shown_in_a_sentence(base)
            )));
        }
    };
    let mut current: PathBuf = base.to_path_buf();
    for component in relative.components() {
        current.push(component.as_os_str());
        make_private_directory(&current)?;
    }
    return Ok(());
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
            // What: `?` returns the failure when the old forbid marker cannot be removed.
            // Why: an allowance restored here must not leave the marker that stopped rule 2.
            remove_worktree_forbidden(env, home, checkout)?;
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
    // What: allowing a worktree's list again clears the marker an earlier `forbid` there left.
    // Why: the new allowance is the worktree's own, and the marker must not make rule 2 stop holding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // removeWorktreeForbidden(env, home, checkout)
    // ```
    // What: `?` returns a failure to remove the old forbid marker.
    // Why: the worktree's new allowance needs no marker against its own list.
    remove_worktree_forbidden(env, home, checkout)?;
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
    // What: a linked worktree also gets the marker that stops rules 3 and 4 from using the main checkout's allowance.
    // Why: removing only the worktree's own copy would leave the main checkout's allowed list applying there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (linkedWorktreeOf(checkout) !== undefined) recordWorktreeForbidden(env, home, checkout)
    // ```
    if super::the_linked_worktree_of_a_checkout::linked_worktree_of(checkout).is_some() {
        // What: `?` returns a failure to write the forbid marker.
        // Why: a forbid that could not be recorded must not read as done.
        record_worktree_forbidden(env, home, checkout)?;
    }
    if !removed {
        return Ok(ForbidWrite {
            file,
            removed: false,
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
    });
}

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
/// function removeWorktreeForbidden(env: EnvMap, home: string, checkout: string): void {
///   const marker = worktreeForbiddenFile(env, home, checkout)
///   try { unlinkSync(marker) } catch (error) { if (error.code !== 'ENOENT') throw error }
/// }
/// ```
fn remove_worktree_forbidden(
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
