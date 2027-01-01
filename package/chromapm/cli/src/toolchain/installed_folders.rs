//! What:
//! The record of the folders chromapm installed for:
//! one file per folder under `<data home>/monochromatic-dev/chromapm/installed-folders`,
//! holding the folder's physical path,
//! its parent folder's device number and inode,
//! and the tool rows its lock named when the entry was written.
//! Why:
//! The cleanup of unnamed versions,
//! the retirement of manager installs and the removal of old copies
//! must know which living checkouts still name an install,
//! and asking Git for the worktrees made chromapm know worktrees and start a Git program on every check.
//! One file per folder written by rename lets many installs in different folders run at once
//! and lose no entry.
//! A folder that is gone is judged by its recorded evidence,
//! so a deleted checkout stops protecting versions and an unmounted disk keeps its lock's versions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // installed-folders.ts
//! export function installedFoldersRoot(stateDir: string): string
//! export function recordFolder(stateDir: string, folder: string, lockText?: string): void
//! export function forgetFolder(stateDir: string, folder: string): boolean
//! export function evidenceOf(scope: Scope, write: boolean): FolderEvidence
//! ```

/// Imports the JSON value types the entry and its lock snapshot are read and written through.
use serde_json::{
    Map,
    Value,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports the borrow and owned path types.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Whether the folder record lists another living folder.
mod a_folder_the_record_lists;
/// The entries on disk and how their folders' evidence stands.
mod the_entries_it_reads;
/// The question of whether a missing folder's entry counts as deleted.
mod the_entry_provably_deleted;

/// Imports the question whether the record already lists one folder,
/// which lets a copied entry stay untouched without reading another folder's files.
pub(in crate::toolchain) use self::a_folder_the_record_lists::the_record_lists_this_folder;
/// Imports what answers the recorded evidence of every folder.
pub use self::the_entries_it_reads::{
    FolderEvidence,
    evidence_of,
};
/// Imports the metadata reading a parent's device number and inode,
/// and what takes the folders allowed before the record into it.
pub(in crate::toolchain::installed_folders) use self::the_entries_it_reads::{
    parent_device_and_inode,
    take_over_the_older_folders,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;
/// Imports the atomic write that publishes a file by rename.
use super::util::write_atomically;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The name of the folder record's folder inside this tool's state directory.
/// Why:
/// A name that says what its files hold is what a person reads it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_NAME = 'installed-folders'
/// ```
const FOLDER_NAME: &str = "installed-folders";

/// What:
/// The keys of one entry the JSON object holds.
/// Why:
/// The writer and the reader name the fields once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_KEY = 'folder'; const PARENT_DEVICE_KEY = 'parentDevice'; const PARENT_INODE_KEY = 'parentInode'; const TOOLS_KEY = 'tools';
/// ```
const FOLDER_KEY: &str = "folder";
/// The key of the parent folder's device number.
const PARENT_DEVICE_KEY: &str = "parentDevice";
/// The key of the parent folder's inode.
const PARENT_INODE_KEY: &str = "parentInode";
/// The key of the tool rows the folder's lock named.
const TOOLS_KEY: &str = "tools";

/// What:
/// One folder recorded as installed for:
/// the entry file,
/// the folder's physical path,
/// its recorded parent evidence,
/// and the tool rows its lock named.
/// Why:
/// The parent's device and inode tell a deleted folder from an unmounted disk,
/// and the tool rows protect their versions when the folder cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstalledFolderEntry = { file: string; folder: string; parentDevice: number; parentInode: number; tools: object }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstalledFolderEntry {
    /// The entry's file.
    pub file: PathBuf,
    /// The folder's physical path.
    pub folder: PathBuf,
    /// The device number its parent folder had when the entry was written.
    pub parent_device: u64,
    /// The inode its parent folder had when the entry was written.
    pub parent_inode: u64,
    /// The lock's `tools` object when the entry was written.
    pub tools: Map<String, Value>,
}

/// What:
/// The folder record's root inside this tool's state directory.
/// Why:
/// Both scopes of the account write and read one record,
/// and every path of the record hangs off this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installedFoldersRoot(stateDir: string): string { return join(stateDir, FOLDER_NAME) }
/// ```
pub fn installed_folders_root(state_dir: &Path) -> PathBuf {
    return state_dir.join(FOLDER_NAME);
}

/// What:
/// The physical path of `folder` with every existing prefix resolved through symbolic links,
/// and a trailing part that does not exist kept as given.
/// Why:
/// Two spellings of one checkout (a home reached through `/home` and `/var/home`) are one entry,
/// and `forget` must find an entry whose folder a wrapper has already removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function physicalFolderPath(folder: string): string {
///   if (existsSync(folder)) return realpathSync(folder)
///   const absolute = isAbsolute(folder) ? folder : join(cwd(), folder)
///   const rest = []
///   for (let at = absolute; !existsSync(at); at = dirname(at)) { rest.unshift(basename(at)); if (at === dirname(at)) break }
///   return join(realpathSync(at), ...rest)
/// }
/// ```
pub fn physical_folder_path(folder: &Path) -> PathBuf {
    if let Ok(found) = fs::canonicalize(folder) {
        return found;
    }
    let absolute: PathBuf = if folder.is_absolute() {
        folder.to_path_buf()
    } else {
        match std::env::current_dir() {
            Ok(directory) => directory.join(folder),
            Err(_) => folder.to_path_buf(),
        }
    };
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    let mut at: PathBuf = absolute.clone();
    loop {
        if let Ok(base) = fs::canonicalize(&at) {
            let mut found: PathBuf = base;
            for part in rest.iter().rev() {
                found.push(part);
            }
            return found;
        }
        let Some(name) = at.file_name().map(|name| return name.to_os_string()) else {
            return absolute;
        };
        let Some(parent) = at.parent().map(Path::to_path_buf) else {
            return absolute;
        };
        rest.push(name);
        if parent == at {
            return absolute;
        }
        at = parent;
    }
}

/// What:
/// The file one folder's entry lives in:
/// its physical path under the record's root with `.json` on the last name.
/// Why:
/// One file per folder means a writer touches only its own entry and concurrent installs lose none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryFileIn(root: string, physicalFolder: string): string {
///   const parts = physicalFolder.split('/').filter(Boolean)
///   if (parts.length === 0) return join(root, 'root.json')
///   parts[parts.length - 1] += '.json'
///   return join(root, ...parts)
/// }
/// ```
pub fn entry_file_in(
    root: &Path,
    physical_folder: &Path,
) -> PathBuf {
    let mut file: PathBuf = root.to_path_buf();
    let mut last: Option<std::ffi::OsString> = None;
    for component in physical_folder.components() {
        if let Component::Normal(name) = component {
            if let Some(previous) = last.take() {
                file.push(previous);
            }
            last = Some(name.to_os_string());
        }
    }
    match last {
        Some(mut name) => {
            name.push(".json");
            file.push(name);
        }
        None => file.push("root.json"),
    }
    return file;
}

/// What:
/// The entry file for `folder` in this account's record.
/// Why:
/// Every writer and `forget` builds the file through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function entry_file_of(stateDir: string, folder: string): string { return entryFileIn(installedFoldersRoot(stateDir), physicalFolderPath(folder)) }
/// ```
pub fn entry_file_of(
    state_dir: &Path,
    folder: &Path,
) -> PathBuf {
    return entry_file_in(
        &installed_folders_root(state_dir),
        &physical_folder_path(folder),
    );
}

/// What:
/// The tool rows a lock's text names,
/// with the fields the readers of a lock need and no artifact URLs or digests.
/// Why:
/// A missing folder keeps the versions its recorded lock named,
/// and the readers of a lock read the same row shape from a file and from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolsInALock(lockText: string): object {
///   const lock = JSON.parse(lockText)
///   const kept = {}
///   for (const [id, row] of Object.entries(lock.tools)) {
///     const copy = {}
///     for (const key of ['request', 'route', 'version', 'packageId', 'bins', 'options', 'os']) if (key in row) copy[key] = row[key]
///     kept[id] = copy
///   }
///   return kept
/// }
/// ```
pub(in crate::toolchain::installed_folders) fn tools_in_a_lock(
    lock_text: &str
) -> Result<Map<String, Value>, ToolchainError> {
    let lock: Value = match serde_json::from_str(lock_text) {
        Ok(value) => value,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "the lock is not JSON: {error}"
            )));
        }
    };
    let Some(tools) = lock.get("tools").and_then(Value::as_object) else {
        return Err(ToolchainError::failure(
            "the lock has no `tools` object".to_string(),
        ));
    };
    let mut kept: Map<String, Value> = Map::new();
    for (id, row) in tools {
        let mut copy: Map<String, Value> = Map::new();
        if let Some(object) = row.as_object() {
            for key in [
                "request",
                "route",
                "version",
                "packageId",
                "bins",
                "options",
                "os",
            ] {
                if let Some(value) = object.get(key) {
                    copy.insert(key.to_string(), value.clone());
                }
            }
        }
        kept.insert(id.clone(), Value::Object(copy));
    }
    return Ok(kept);
}

/// What:
/// Writes the entry of `folder` with its physical path,
/// its parent's device number and inode,
/// and the tool rows its lock named.
/// Why:
/// An atomic rename publishes the whole entry,
/// and two installs in different folders write two files and lose neither line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordFolder(stateDir: string, folder: string, lockText?: string): void {
///   const physical = physicalFolderPath(folder)
///   const parent = parentDeviceAndInode(physical)
///   const tools = lockText === undefined ? {} : toolsInALock(lockText)
///   const file = entryFileIn(installedFoldersRoot(stateDir), physical)
///   mkdirSync(dirname(file), { recursive: true })
///   writeAtomically(file, JSON.stringify({ folder: physical, parentDevice: parent.device, parentInode: parent.inode, tools }))
/// }
/// ```
pub fn record_folder(
    state_dir: &Path,
    folder: &Path,
    lock_text: Option<&str>,
) -> Result<(), ToolchainError> {
    let physical: PathBuf = physical_folder_path(folder);
    let (parent_device, parent_inode): (u64, u64) = parent_device_and_inode(&physical)?;
    let tools: Map<String, Value> = match lock_text {
        Some(text) => tools_in_a_lock(text)?,
        None => Map::new(),
    };
    let file: PathBuf = entry_file_in(&installed_folders_root(state_dir), &physical);
    return write_the_entry(&file, &physical, parent_device, parent_inode, &tools);
}

/// What:
/// Writes one entry's file from its fields by atomic rename.
/// Why:
/// `record_folder` and the first run's seeding publish the same entry shape through one writer.
///
pub(in crate::toolchain::installed_folders) fn write_the_entry(
    file: &Path,
    folder: &Path,
    parent_device: u64,
    parent_inode: u64,
    tools: &Map<String, Value>,
) -> Result<(), ToolchainError> {
    let mut entry: Map<String, Value> = Map::new();
    entry.insert(
        FOLDER_KEY.to_string(),
        Value::String(folder.to_string_lossy().to_string()),
    );
    entry.insert(
        PARENT_DEVICE_KEY.to_string(),
        Value::Number(parent_device.into()),
    );
    entry.insert(
        PARENT_INODE_KEY.to_string(),
        Value::Number(parent_inode.into()),
    );
    entry.insert(TOOLS_KEY.to_string(), Value::Object(tools.clone()));
    let text: String = match serde_json::to_string(&Value::Object(entry)) {
        Ok(text) => text,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot encode the folder record entry: {error}"
            )));
        }
    };
    if fs::read(file).ok().as_deref() == Some(text.as_bytes()) {
        return Ok(());
    }
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {} for the folder record: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    return write_atomically(file, text.as_bytes());
}

/// What:
/// Records the scope's folder from its lock file,
/// or with an empty snapshot when it holds no lock.
/// Why:
/// `install` and `allow` write the one entry this account's cleanup later reads,
/// and a lock this run cannot read is a fault it reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordThisScope(scope: Scope): void {
///   let text: string | undefined
///   try { text = readFileSync(scope.lockFile, 'utf8') } catch (error) { if (error.code !== 'ENOENT') throw error }
///   recordFolder(scope.stateDir, scope.root, text)
///   takeOverTheOlderFolders(scope)
/// }
/// ```
pub fn record_this_scope(scope: &Scope) -> Result<(), ToolchainError> {
    let lock_text: Option<String> = match fs::read_to_string(&scope.lock_file) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the lock {} for the folder record: {error}",
                shown_in_a_sentence(&scope.lock_file)
            )));
        }
    };
    record_folder(&scope.state_dir, &scope.root, lock_text.as_deref())?;
    return take_over_the_older_folders(scope);
}

/// What:
/// Removes the entry of `folder`,
/// answering whether an entry was there.
/// Why:
/// `chromapm forget <folder>` is how the wrapper tells chromapm a worktree is gone,
/// without its disk having to be inspected or a person acting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forgetFolder(stateDir: string, folder: string): boolean {
///   const file = entryFileOf(stateDir, folder)
///   try { unlinkSync(file); return true } catch (error) { if (error.code === 'ENOENT') return false; throw error }
/// }
/// ```
pub fn forget_folder(
    state_dir: &Path,
    folder: &Path,
) -> Result<bool, ToolchainError> {
    let file: PathBuf = entry_file_of(state_dir, folder);
    match fs::remove_file(&file) {
        Ok(()) => return Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot remove the folder record entry {}: {error}",
                shown_in_a_sentence(&file)
            )));
        }
    }
}
