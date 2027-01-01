//! What:
//! Reading the folder record,
//! taking over the folders allowed before it,
//! and judging each entry by the evidence it carries.
//! Why:
//! A recorded folder that exists is alive and its lock is read;
//! one that is missing and whose parent folder is there,
//! readable and on the recorded device and inode is taken as deleted and its entry goes;
//! one whose parent is missing or on another file system is kept with its recorded versions.
//! A folder the record never had is unknown,
//! so the first run that writes takes over the folders that have an allowed copy
//! and the machine-wide config folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // installed-folders/the-entries-it-reads.ts
//! export function evidenceOf(scope: Scope, write: boolean): FolderEvidence
//! ```

/// Imports the ordered set the seed folders are deduplicated through.
use std::collections::BTreeSet;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports the metadata trait that answers a folder's device number and inode.
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
/// Imports the path types.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Imports the JSON value types an entry is parsed through.
use serde_json::{
    Map,
    Value,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `Scope` from `super::super::scope`.
use super::super::scope::{
    LOCK_FILE_NAME,
    Scope,
};
/// Imports the clean-up of a gone folder's private allowance.
use super::super::the_lists_a_person_allowed::remove_allowance_of_a_folder_that_is_gone;
/// Imports the atomic write that publishes a file by rename.
use super::super::util::write_atomically;
/// Imports the entry type and its file-path builders.
use super::{
    FOLDER_KEY,
    InstalledFolderEntry,
    PARENT_DEVICE_KEY,
    PARENT_INODE_KEY,
    TOOLS_KEY,
    entry_file_in,
    installed_folders_root,
    tools_in_a_lock,
    write_the_entry,
};

/// What:
/// The folder record read and each entry judged by its folder's evidence.
/// Why:
/// The three readers of the record ask one question of each entry,
/// and the answer names which entries are alive,
/// which keep only their recorded versions,
/// which were provably deleted,
/// and which entry files this run could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderEvidence = { existing: InstalledFolderEntry[]; kept: InstalledFolderEntry[]; deleted: string[]; unreadable: string[] }
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FolderEvidence {
    /// Entries whose folder exists.
    pub existing: Vec<InstalledFolderEntry>,
    /// Entries whose folder is missing with a parent that is missing or on another file system.
    pub kept: Vec<InstalledFolderEntry>,
    /// Entry files whose folder was provably deleted.
    pub deleted: Vec<PathBuf>,
    /// Entry files that could not be read as this record's entries.
    pub unreadable: Vec<PathBuf>,
}

/// What:
/// The device number and inode of `folder`'s parent folder.
/// Why:
/// The pair is written into an entry as the evidence that a missing folder was deleted rather than left on a disk
/// that is not mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentDeviceAndInode(folder: string): [number, number] {
///   const metadata = statSync(dirname(folder))
///   return [metadata.dev, metadata.ino]
/// }
/// ```
pub(in crate::toolchain::installed_folders) fn parent_device_and_inode(
    folder: &Path
) -> Result<(u64, u64), ToolchainError> {
    let parent: &Path = folder.parent().unwrap_or(folder);
    let metadata: fs::Metadata = match fs::metadata(parent) {
        Ok(found) => found,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the folder above {}: {error}",
                crate::a_path_in_a_printed_line::shown_in_a_sentence(parent)
            )));
        }
    };
    #[cfg(unix)]
    {
        return Ok((metadata.dev(), metadata.ino()));
    }
    #[cfg(not(unix))]
    {
        return Ok((0, 0));
    }
}

/// What:
/// Every entry file below `root`,
/// and the files that could not be read as entries.
/// Why:
/// The walk reads the record's own tree without following symbolic links,
/// and a file that is there and unusable is kept as a fact the caller can refuse on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEntries(root: string): [InstalledFolderEntry[], string[]] {
///   const entries = []; const unreadable = []; const pending = [root]
///   while (pending.length) { let list; try { list = readdirSync(pending.pop()) } catch (error) { if (error.code === 'ENOENT') continue; unreadable.push(pending); continue } ... }
/// }
/// ```
fn read_entries(root: &Path) -> (Vec<InstalledFolderEntry>, Vec<PathBuf>) {
    let mut entries: Vec<InstalledFolderEntry> = Vec::new();
    let mut unreadable: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let listed: fs::ReadDir = match fs::read_dir(&directory) {
            Ok(listed) => listed,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(_) => {
                unreadable.push(directory);
                continue;
            }
        };
        let mut children: Vec<PathBuf> = Vec::new();
        for entry in listed.flatten() {
            let path: PathBuf = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                children.push(path);
            } else if kind.is_file()
                && path
                    .extension()
                    .and_then(|extension| return extension.to_str())
                    == Some("json")
            {
                match read_one_entry(&path) {
                    Some(entry_read) => entries.push(entry_read),
                    None => unreadable.push(path),
                }
            }
        }
        for child in children {
            pending.push(child);
        }
    }
    entries.sort_by(|left, right| return left.folder.cmp(&right.folder));
    return (entries, unreadable);
}

/// What:
/// One entry read from its file,
/// or `None` when the text is not an entry this release can read.
/// Why:
/// A file that cannot be read names no folder,
/// and reading it as an empty entry would lose the versions it might protect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneEntry(file: string): InstalledFolderEntry | undefined {
///   let value; try { value = JSON.parse(readFileSync(file, 'utf8')) } catch { return undefined }
///   const folder = value.folder; const dev = value.parentDevice; const ino = value.parentInode; const tools = value.tools
///   if (typeof folder !== 'string' || !Number.isInteger(dev) || !Number.isInteger(ino) || typeof tools !== 'object' || Array.isArray(tools) || tools === null) return undefined
///   return { file, folder, parentDevice: dev, parentInode: ino, tools }
/// }
/// ```
fn read_one_entry(file: &Path) -> Option<InstalledFolderEntry> {
    let text: String = fs::read_to_string(file).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let object: &Map<String, Value> = value.as_object()?;
    let folder_text: &str = object.get(FOLDER_KEY)?.as_str()?;
    let parent_device: u64 = object.get(PARENT_DEVICE_KEY)?.as_u64()?;
    let parent_inode: u64 = object.get(PARENT_INODE_KEY)?.as_u64()?;
    let tools: &Map<String, Value> = object.get(TOOLS_KEY)?.as_object()?;
    return Some(InstalledFolderEntry {
        file: file.to_path_buf(),
        folder: PathBuf::from(folder_text),
        parent_device,
        parent_inode,
        tools: tools.clone(),
    });
}

/// What:
/// The folders a record without the older folders takes them from:
/// the current scope's folder,
/// the machine-wide config folder,
/// and every folder that has an allowance file under this account's allowed-lists folder.
/// Why:
/// A folder installed for before the record existed is known by its allowed copy,
/// and the machine-wide config folder has its lock read by every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seedFoldersOf(scope: Scope): string[] {
///   const found = new Set([physicalFolderPath(scope.root)])
///   if (scope.otherScopeLock) found.add(physicalFolderPath(dirname(scope.otherScopeLock)))
///   else found.add(physicalFolderPath(scope.root))
///   const allowed = scope.allowedListsRoot
///   for (const file of allowanceFilesUnder(allowed)) { const relative = relative(allowed, dirname(file)); found.add('/' + relative) }
///   return [...found]
/// }
/// ```
fn seed_folders_of(scope: &Scope) -> BTreeSet<PathBuf> {
    let mut found: BTreeSet<PathBuf> = BTreeSet::new();
    found.insert(super::physical_folder_path(&scope.root));
    let config_folder: PathBuf = match &scope.other_scope_lock {
        Some(lock) => match lock.parent() {
            Some(parent) => parent.to_path_buf(),
            None => scope.root.clone(),
        },
        None => scope.root.clone(),
    };
    if config_folder.is_dir() {
        found.insert(super::physical_folder_path(&config_folder));
    }
    let mut pending: Vec<PathBuf> = vec![scope.allowed_lists_root.clone()];
    while let Some(directory) = pending.pop() {
        let listed: fs::ReadDir = match fs::read_dir(&directory) {
            Ok(listed) => listed,
            Err(_) => continue,
        };
        for entry in listed.flatten() {
            let path: PathBuf = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            // What: the entry's own name, which says whether it is an allowance file.
            // Why: a folder is known by its allowed copy or its borrowed-allowance record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const name = entry.fileName()
            // ```
            let name: std::ffi::OsString = entry.file_name();
            if !kind.is_file() || (name != "list" && name != "same-allowance-as") {
                continue;
            }
            let Some(parent) = path.parent() else {
                continue;
            };
            let Ok(relative) = parent.strip_prefix(&scope.allowed_lists_root) else {
                continue;
            };
            let mut folder: PathBuf = PathBuf::from("/");
            let mut usable: bool = !relative.as_os_str().is_empty();
            for component in relative.components() {
                match component {
                    Component::Normal(name) => folder.push(name),
                    _ => usable = false,
                }
            }
            if usable {
                found.insert(super::physical_folder_path(&folder));
            }
        }
    }
    return found;
}

/// What:
/// The entry one seed folder gets:
/// its parent's device and inode when the folder is there,
/// and the tool rows its lock names when the lock can be read.
/// Why:
/// A folder missing at seed time has no trustworthy parent evidence,
/// so its entry keeps zeroes and its empty snapshot makes the readers keep every version it might use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seededEntryOf(scope: Scope, folder: string): InstalledFolderEntry {
///   let tools = {}; let dev = 0; let ino = 0
///   if (folderIsDirectory(folder)) {
///     [dev, ino] = parentDeviceAndInode(folder)
///     try { const text = readFileSync(join(folder, 'chromapm.lock.json'), 'utf8'); tools = toolsInALock(text) } catch {}
///   }
///   return { file: entryFileIn(installedFoldersRoot(scope.stateDir), folder), folder, parentDevice: dev, parentInode: ino, tools }
/// }
/// ```
fn seeded_entry_of(
    scope: &Scope,
    folder: &Path,
) -> Result<InstalledFolderEntry, ToolchainError> {
    let mut tools: Map<String, Value> = Map::new();
    let mut parent_device: u64 = 0;
    let mut parent_inode: u64 = 0;
    if folder.is_dir() {
        let (device, inode): (u64, u64) = parent_device_and_inode(folder)?;
        parent_device = device;
        parent_inode = inode;
        if let Ok(text) = fs::read_to_string(folder.join(LOCK_FILE_NAME))
            && let Ok(parsed) = tools_in_a_lock(&text)
        {
            tools = parsed;
        }
    }
    return Ok(InstalledFolderEntry {
        file: entry_file_in(&installed_folders_root(&scope.state_dir), folder),
        folder: folder.to_path_buf(),
        parent_device,
        parent_inode,
        tools,
    });
}

/// What:
/// The file that says the folders allowed before the record are in it.
/// Why:
/// An install writes its own entry whether or not the older folders are known,
/// so a record that holds an entry proves nothing about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLDER_FOLDERS_TAKEN_OVER = '.older-folders-taken-over'
/// ```
const OLDER_FOLDERS_TAKEN_OVER: &str = ".older-folders-taken-over";

/// What:
/// The entries of folders allowed before the record that the record does not hold yet,
/// and none once the marker says they were taken over.
/// Why:
/// Only the record keeps a tool version another folder uses,
/// so a folder missing from it loses that version at the next cleanup.
/// A folder that was deleted uses nothing.
/// In a run that writes it gets no entry and loses its allowance files;
/// one whose parent is missing too may stand on a disk that is not mounted and gets one.
/// The marker is written last,
/// so a run killed on the way is done again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function olderFoldersNotInTheRecord(scope: Scope, known: InstalledFolderEntry[], write: boolean): InstalledFolderEntry[] {
///   const root = installedFoldersRoot(scope.stateDir)
///   if (existsSync(join(root, OLDER_FOLDERS_TAKEN_OVER))) return []
///   const found = [...seedFoldersOf(scope)]
///     .filter((folder) => !(isDirectory(dirname(folder)) && !isDirectory(folder)))
///     .filter((folder) => !known.some((entry) => entry.folder === folder))
///     .map((folder) => seededEntryOf(scope, folder))
///   if (write) { found.forEach(writeTheEntry); writeAtomically(join(root, OLDER_FOLDERS_TAKEN_OVER), '') }
///   return found
/// }
/// ```
fn older_folders_not_in_the_record(
    scope: &Scope,
    known: &[InstalledFolderEntry],
    write: bool,
) -> Result<Vec<InstalledFolderEntry>, ToolchainError> {
    let root: PathBuf = installed_folders_root(&scope.state_dir);
    let marker: PathBuf = root.join(OLDER_FOLDERS_TAKEN_OVER);
    let mut found: Vec<InstalledFolderEntry> = Vec::new();
    if fs::symlink_metadata(&marker).is_ok() {
        return Ok(found);
    }
    for folder in seed_folders_of(scope) {
        if !folder.is_dir() && folder.parent().is_some_and(Path::is_dir) {
            // What: removes the two allowance files of a deleted folder when this run may write.
            // Why: the folder is provably gone and no hook can match its copy any more.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removeAllowanceOfAFolderThatIsGone(scope.allowedListsRoot, folder, write)
            // ```
            remove_allowance_of_a_folder_that_is_gone(&scope.allowed_lists_root, &folder, write);
            continue;
        }
        if known.iter().any(|entry| return entry.folder == folder) {
            continue;
        }
        // What: a folder whose facts cannot be read is left out.
        // Why:  It went between the two looks, and one folder's fault must not end an install of another.
        let Ok(entry) = seeded_entry_of(scope, &folder) else {
            continue;
        };
        if write {
            write_the_entry(
                &entry.file,
                &entry.folder,
                entry.parent_device,
                entry.parent_inode,
                &entry.tools,
            )?;
        }
        found.push(entry);
    }
    if write {
        fs::create_dir_all(&root).map_err(|error| {
            return ToolchainError::failure(format!(
                "cannot create the folder record {}: {error}",
                crate::a_path_in_a_printed_line::shown_in_a_sentence(&root)
            ));
        })?;
        write_atomically(&marker, b"")?;
    }
    return Ok(found);
}

/// What:
/// Takes the folders allowed before the record into it,
/// once on each account.
/// Why:
/// The install that writes the first entry does it,
/// so no later run has to read every allowed folder again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function takeOverTheOlderFolders(scope: Scope): void {
///   if (existsSync(join(installedFoldersRoot(scope.stateDir), OLDER_FOLDERS_TAKEN_OVER))) return
///   olderFoldersNotInTheRecord(scope, readEntries(installedFoldersRoot(scope.stateDir))[0], true)
/// }
/// ```
pub(in crate::toolchain::installed_folders) fn take_over_the_older_folders(
    scope: &Scope
) -> Result<(), ToolchainError> {
    let root: PathBuf = installed_folders_root(&scope.state_dir);
    if fs::symlink_metadata(root.join(OLDER_FOLDERS_TAKEN_OVER)).is_ok() {
        return Ok(());
    }
    let (known, _unreadable): (Vec<InstalledFolderEntry>, Vec<PathBuf>) = read_entries(&root);
    older_folders_not_in_the_record(scope, &known, true)?;
    return Ok(());
}

/// What:
/// The folder record with each entry's evidence judged,
/// joined by the folders allowed before the record while it does not hold them yet.
/// Why:
/// `write` is true in a run that may write:
/// it writes the seeded entries and removes the files of entries whose folders are provably deleted;
/// a dry run or list passes false and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function evidenceOf(scope: Scope, write: boolean): FolderEvidence {
///   const root = installedFoldersRoot(scope.stateDir)
///   let [entries, unreadable] = readEntries(root)
///   entries.push(...olderFoldersNotInTheRecord(scope, entries, write))
///   const evidence = new FolderEvidence(); evidence.unreadable = unreadable
///   for (const entry of entries) {
///     if (folderIsDirectory(entry.folder)) { evidence.existing.push(entry); continue }
///     if (!exists(entry.folder) && folderIsProvablyDeleted(entry)) {
///       evidence.deleted.push(entry.file)
///       if (write) tryUnlink(entry.file)
///       continue
///     }
///     evidence.kept.push(entry)
///   }
///   return evidence
/// }
/// ```
pub fn evidence_of(
    scope: &Scope,
    write: bool,
) -> Result<FolderEvidence, ToolchainError> {
    let root: PathBuf = installed_folders_root(&scope.state_dir);
    let (mut entries, unreadable): (Vec<InstalledFolderEntry>, Vec<PathBuf>) = read_entries(&root);
    let older: Vec<InstalledFolderEntry> = older_folders_not_in_the_record(scope, &entries, write)?;
    entries.extend(older);
    let mut evidence: FolderEvidence = FolderEvidence {
        unreadable,
        ..FolderEvidence::default()
    };
    for entry in entries {
        if entry.folder.is_dir() {
            evidence.existing.push(entry);
            continue;
        }
        if fs::symlink_metadata(&entry.folder).is_err() && provably_deleted(&entry) {
            evidence.deleted.push(entry.file.clone());
            if write {
                let _ = fs::remove_file(&entry.file);
            }
            continue;
        }
        evidence.kept.push(entry);
    }
    return Ok(evidence);
}

/// What:
/// Whether an entry's missing folder has a parent folder that is there,
/// readable,
/// and still the device and inode the entry recorded.
/// Why:
/// A parent on the recorded file system that can be listed is the evidence the folder was deleted;
/// a missing parent or another device is what a disk that is not mounted looks like.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function provablyDeleted(entry: InstalledFolderEntry): boolean {
///   const parent = entry.folder.parent(); if (!parent) return false
///   let metadata; try { metadata = statSync(parent) } catch { return false }
///   if (!metadata.isDirectory()) return false
///   try { readdirSync(parent) } catch { return false }
///   return metadata.dev === entry.parentDevice && metadata.ino === entry.parentInode
/// }
/// ```
fn provably_deleted(entry: &InstalledFolderEntry) -> bool {
    let Some(parent) = entry.folder.parent() else {
        return false;
    };
    let metadata: fs::Metadata = match fs::metadata(parent) {
        Ok(found) => found,
        Err(_) => return false,
    };
    if !metadata.is_dir() || fs::read_dir(parent).is_err() {
        return false;
    }
    #[cfg(unix)]
    {
        return metadata.dev() == entry.parent_device && metadata.ino() == entry.parent_inode;
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        return false;
    }
}
