//! What:
//! Where this computer keeps what a person allowed:
//! the folder of the allowed copies in the person's state folder,
//! the path of one checkout's copy in it,
//! and the private folders on the way there.
//! Why:
//! The copies and the marks of forbidden worktrees stand beside each other,
//! so the code that writes either of them asks here where that is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // where-a-persons-allowances-stand.ts
//! export function allowedListsRoot(env: EnvMap, home: string): string
//! export function allowedListFile(env: EnvMap, home: string, checkout: string): string
//! export function makePrivateFolders(base: string, folder: string): void
//! ```

/// Imports the file-system module the files and folders here are read and written through.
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
pub(crate) const PRIVATE_FILE_MODE: u32 = 0o600;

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
    return allowed_list_file_for_physical_folder(&allowed_lists_root(env, home), &canonical);
}

/// What:
/// Answers the allowed copy's path for a folder known by its physical path,
/// without asking the file system whether that folder still exists.
/// Why:
/// `forget` and the older-folder take-over clean up the allowance of a folder that is gone,
/// so they cannot resolve that folder through a link as `allowed_list_file` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedListFileForPhysicalFolder(root: string, physical: string): string {
///   return join(root, physical.replace(/^\//, ''), 'list')
/// }
/// ```
pub(crate) fn allowed_list_file_for_physical_folder(
    root: &Path,
    physical_folder: &Path,
) -> Result<PathBuf, ToolchainError> {
    // What: the path under `allowed-lists` that mirrors `physical_folder`.
    // Why: the copy and its records stand together below `root`, so one layout lays out both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let file: string = root
    // ```
    let mut file: PathBuf = root.to_path_buf();
    for component in physical_folder.components() {
        match component {
            Component::RootDir => continue,
            Component::CurDir => continue,
            Component::Normal(part) => file.push(part),
            Component::ParentDir => {
                return Err(ToolchainError::failure(format!(
                    "the checkout {} resolves to a path that climbs with .., so its allowed list has no place",
                    shown_in_a_sentence(physical_folder)
                )));
            }
            Component::Prefix(_) => {
                return Err(ToolchainError::failure(format!(
                    "the checkout {} starts with a path prefix this computer cannot lay out as folders",
                    shown_in_a_sentence(physical_folder)
                )));
            }
        }
    }
    file.push(ALLOWED_LIST_FILE_NAME);
    // What: the finished path of the allowed copy.
    // Why: every caller needs the path, not just the folder around it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return file
    // ```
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
pub(crate) fn make_private_folders(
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
