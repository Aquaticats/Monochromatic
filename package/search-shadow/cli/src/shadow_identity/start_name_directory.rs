//! What:
//! A path for one start whose last segment is the tool's own name,
//! while the file it names is still the open file that was checked.
//! Why:
//! The kernel names a process after the last segment of the path the start was given
//! (`kbasename(bprm->filename)` in `fs/exec.c`),
//! so a start through `/proc/self/fd/<n>` shows `<n>` where a person expects `rg`,
//! and `pgrep`,
//! `pkill` and `killall` by name find nothing
//! (issue M1 of the second-pass read of 0.2.3-alpha.3,
//! `doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md`).
//! A symbolic link whose own name is the tool's name,
//! in a folder made for this one start,
//! pointing at `/proc/self/fd/<n>`,
//! is followed by the kernel to the checked file:
//! the checked file runs,
//! and the name the kernel sets is the link's name.
//! The link's name is the name the caller used,
//! so a process list shows the word the person typed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // start-name-directory.ts
//! export function make(toolName: string, checked: FileHandle): { path: string } | undefined
//! ```

/// Imports the borrowed operating-system text type,
/// which carries a name that need not be valid UTF-8
/// (its sibling `String` only holds valid UTF-8).
use std::ffi::OsStr;

/// Imports the file-system module that makes the folder,
/// writes the link and removes both again.
use std::fs;

/// Imports the trait that adds `mode` to the folder builder.
use std::os::unix::fs::DirBuilderExt;

/// Imports the one call that writes a symbolic link,
/// the file whose own name the kernel reads as the process's name.
use std::os::unix::fs::symlink;

/// Imports the trait that adds `as_bytes` to `OsStr`,
/// which reads the name's bytes so a separator inside it can be refused.
use std::os::unix::ffi::OsStrExt;

/// Imports the trait that adds `uid` to a file's metadata,
/// which is how this module learns which account the folder belongs to.
use std::os::unix::fs::MetadataExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the clock type and the length type the sweep compares a folder's age with.
use std::time::{
    Duration,
    SystemTime,
};

/// Imports the trait that gives an open file its descriptor number,
/// which is what the link points at.
use std::os::fd::AsRawFd;

/// The name of the folder every start's own folder is made in,
/// with the account's number appended so two accounts on one machine never share it.
const ROOT_FOLDER_PREFIX: &str = "monochromatic-shadow-start-names-";

/// The beginning of each start's own folder name,
/// which is how the sweep tells a folder of this module from anything else beside it.
const START_FOLDER_PREFIX: &str = "start-";

/// How many folder names one start tries before it gives up on naming itself.
/// A folder name is this process's number and a counter,
/// and a name can already exist when an /// earlier process had this number;
/// a hundred tries is far more than the collision needs and still ends (owner rule:
/// nothing waits without end).
const START_FOLDER_ATTEMPTS: u32 = 100;

/// The age at which a start's folder is taken for one whose process was replaced before it could /// remove it.
/// The folder's own life is the few lines of `command()` before the start:
/// measured at 24 microseconds for one start on 2026-11-30
/// (rides along with the start,
/// much shorter than the check it belongs to),
/// so a minute is thousands of times longer than any live folder,
/// and short enough that a killed run's folder is removed by the next start.
const ABANDONED_AFTER: Duration = Duration::from_secs(60);

/// How many abandoned folders one start removes.
/// Every start makes one folder and removes up to this many,
/// so the number of folders left behind falls by one per start while any are left;
/// a start whose sweep finds more than this removes some now and the rest on later starts,
/// which is why the sweep's own cost is bounded and measured (see `README.md`).
const ABANDONED_REMOVED_PER_START: u32 = 4;

/// What:
/// `pub struct StartName` is one start's own folder and the link inside it,
/// and removes both when it is dropped.
/// Why:
/// The path is only needed until the start;
/// a start that is a child (`spawn`) returns to this process,
/// which then removes the link and the folder,
/// so a shadowed run leaves nothing behind.
/// A start that replaces this process (`exec`) never returns here,
/// and its folder is removed by the sweep of a later start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StartName {
///   constructor(readonly folder: string, readonly link: string) {}
///   get path(): string { return this.link; }
///   [Symbol.dispose]() { unlinkSync(this.link); rmdirSync(this.folder); }
/// }
/// ```
pub struct StartName {
    /// The folder made for this start,
    /// which holds nothing but the link.
    folder: PathBuf,
    /// The link itself,
    /// whose final segment is the name the kernel gives the process.
    link: PathBuf,
}

/// What:
/// `impl StartName { pub fn make(...) -> Option<StartName> }` declares the constructor of one start's name.
/// Why:
/// A start that cannot be named must go on unnamed rather than fail:
/// the search is what the caller asked for,
/// and the missing name is the older behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static make(toolName: string, checked: FileHandle): StartName | undefined
/// ```
impl StartName {
    /// What:
    /// `pub fn make(tool_name: &OsStr, checked: &fs::File) -> Option<StartName>` makes a folder for this start,
    /// a link in it named `tool_name` that points at the open file `checked`,
    /// and hands both back.
    /// Why:
    /// The start needs a path whose last segment is the tool's name and whose file is the checked one;
    /// `None` says the machine gave us no such path,
    /// and the caller starts through the descriptor instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // returns undefined when no folder of ours can be written, or the tools name is not one file name
    /// ```
    pub fn make(
        tool_name: &OsStr,
        checked: &fs::File,
    ) -> Option<StartName> {
        if !is_one_file_name(tool_name) {
            // What: a name with a separator (or none at all) cannot be a link's own name; `None` is this
            // function's "no name for this start".
            return None;
        }
        let root: PathBuf = root_folder()?;
        sweep_abandoned(&root);
        let folder: PathBuf = make_start_folder(&root)?;
        let link: PathBuf = folder.join(tool_name);
        // What: the link points at this process's descriptor, so the kernel opens the very file `vet` checked,
        // wherever the tool's path points by now.
        let target: String = format!("/proc/self/fd/{}", checked.as_raw_fd());
        if symlink(&target, &link).is_err() {
            // What: a folder this start cannot put a link in is of no use to it; it is removed here so a
            // failed naming leaves nothing behind.
            let _ = fs::remove_dir(&folder);
            return None;
        }
        return Some(StartName {
            folder,
            link,
        });
    }

    /// What:
    /// `pub fn path(&self) -> &Path` is the path to hand the start:
    /// the link,
    /// whose final segment is the tool's name.
    /// Why:
    /// The start names itself after that segment,
    /// and follows the link to the checked file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.link; }
    /// ```
    pub fn path(&self) -> &Path {
        return &self.link;
    }
}

/// What:
/// `impl Drop for StartName` removes the link and then the folder,
/// however the start ended.
/// Why:
/// A child start returns here and must not leave a folder behind;
/// the removal is ignored when it fails,
/// because a failed removal is the sweep's to repair and never /// a reason to fail the search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { try { unlinkSync(link); rmdirSync(folder); } catch {} }
/// ```
impl Drop for StartName {
    /// What:
    /// `fn drop(&mut self)` is the removal itself.
    /// Why:
    /// It runs when the checked program's owner (`Vetted`) goes out of scope,
    /// which for a child start is /// right after the child was created,
    /// and which a replacing start never reaches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // see [Symbol.dispose] above
    /// ```
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.link);
        let _ = fs::remove_dir(&self.folder);
    }
}

/// What:
/// `fn is_one_file_name(name: &OsStr) -> bool` answers whether the text can be a single file name.
/// Why:
/// A link's name is one segment;
/// a name holding a separator would make the link in another folder,
/// and an empty name,
/// `.` and `..` name no file at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOneFileName(name: string): boolean { return name !== '' && name !== '.' && name !== '..' && !name.includes('/') && !name.includes('\0') }
/// ```
fn is_one_file_name(name: &OsStr) -> bool {
    let bytes: &[u8] = name.as_bytes();
    if bytes.is_empty() || bytes == b"." || bytes == b".." {
        // What: `false` says this text is none of "one name", "the folder itself" or "the folder above".
        return false;
    }
    return !bytes.contains(&b'/') && !bytes.contains(&b'\0');
}

/// What:
/// `enum RootChoice` is what a test says about the folder a start's name is made in:
/// use this very folder,
/// or behave as a machine on which no folder can be used.
/// Why:
/// The two behaviours a person can meet are the named start and the unnamed one,
/// and a test cannot take a machine's own folders away from it.
/// It is compiled for tests only,
/// so no shipped start reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RootChoice = { kind: 'use'; folder: string } | { kind: 'unavailable' };
/// ```
#[cfg(test)]
#[derive(Clone)]
pub enum RootChoice {
    /// Make the start's folder in this one.
    Use(
        /// The folder the test hands the start.
        PathBuf,
    ),
    /// Answer as a machine that gives no folder.
    Unavailable,
}

// What:     `thread_local!` declares storage each thread has its own copy of.
// Why:      The tests of this crate run as threads of one process,
//           so one test's choice of folder must not reach another test's start.
//           A macro call takes a plain comment, because a doc comment on it documents nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// const rootChoice: { value?: RootChoice } = { value: undefined }; // per test, not per process
// ```
#[cfg(test)]
thread_local! {
    /// The choice a test made,
    /// or nothing for the machine's own folders.
    static ROOT_CHOICE: std::cell::RefCell<Option<RootChoice>> = const { std::cell::RefCell::new(None) };
}

/// What:
/// `pub fn use_root_for_test(choice: Option<RootChoice>)` sets this thread's choice of folder.
/// Why:
/// A test needs a folder of its own,
/// and a test of the unnamed start needs a machine that gives none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function useRootForTest(choice?: RootChoice): void
/// ```
#[cfg(test)]
pub fn use_root_for_test(choice: Option<RootChoice>) {
    ROOT_CHOICE.with(|slot| {
        *slot.borrow_mut() = choice;
    });
}

/// What:
/// `fn chosen_root() -> Option<Option<PathBuf>>` is what the tests said,
/// or nothing when they said nothing.
/// Why:
/// The three answers are "use this folder",
/// "give none" and "as the machine is",
/// and the last one must be told apart from the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chosenRoot(): RootChoice | undefined
/// ```
#[cfg(test)]
fn chosen_root() -> Option<RootChoice> {
    return ROOT_CHOICE.with(|slot| return slot.borrow().clone());
}

/// What:
/// `fn root_folder() -> Option<PathBuf>` is the folder every start's folder is made in,
/// made when it is not there yet.
/// Why:
/// The link must live where this account may write and where an execution is allowed;
/// the first candidate that answers is used,
/// and `None` says this machine gave none,
/// which is a start through the descriptor and the older process name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootFolder(): string | undefined { for (const candidate of candidates()) { const folder = prepare(candidate); if (folder) return folder } }
/// ```
fn root_folder() -> Option<PathBuf> {
    // What: a test's own choice comes first; the `return` inside leaves this function with that answer.
    #[cfg(test)]
    {
        if let Some(choice) = chosen_root() {
            let answered: Option<PathBuf> = match choice {
                RootChoice::Use(folder) => usable_root(&folder),
                RootChoice::Unavailable => None,
            };
            return answered;
        }
    }
    // What: the candidates in the order they are tried: the runtime folder of this login session (a small
    // in-memory file system the session clears on logout), the temporary folder, the account's cache folder,
    // and the system temporary folder.
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        candidates.push(PathBuf::from(runtime));
    }
    if let Some(temporary) = std::env::var_os("TMPDIR") {
        candidates.push(PathBuf::from(temporary));
    }
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(home).join(".cache"));
    }
    candidates.push(PathBuf::from("/tmp"));
    // What: the account's own number, read from `/proc/self`, whose owner is this process's effective user;
    // the folder name carries it so two accounts never share one folder.
    let account: String = match fs::metadata("/proc/self") {
        Ok(metadata) => metadata.uid().to_string(),
        Err(_) => {
            // What: without the account's number the folder name would be shared; an empty number keeps the
            // name harmless and is still one folder per machine.
            String::new()
        }
    };
    let name: String = format!("{ROOT_FOLDER_PREFIX}{account}");
    for candidate in candidates {
        if let Some(folder) = prepare_root(&candidate, &name) {
            return Some(folder);
        }
    }
    return None;
}

/// What:
/// `fn prepare_root(parent: &Path, name: &str) -> Option<PathBuf>` makes `<parent>/<name>` when it is not there,
/// and hands it back when it is a folder of this account that nothing else may write.
/// Why:
/// A folder another account could write would let that account put a link there first,
/// so a folder that is not this account's own is skipped rather than trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareRoot(parent: string, name: string): string | undefined { try { mkdirSync(join(parent, name), { mode: 0o700 }) } catch (error) { if (error.code !== 'EEXIST') return undefined } const stats = lstatSync(folder); if (!stats.isDirectory() || (stats.mode & 0o077) !== 0) return undefined; return folder }
/// ```
fn prepare_root(
    parent: &Path,
    name: &str,
) -> Option<PathBuf> {
    return usable_root(&parent.join(name));
}

/// What:
/// `fn usable_root(folder: &Path) -> Option<PathBuf>` makes the folder when it is not there and hands it back
/// when it is a folder nothing but this account may write in.
/// Why:
/// The name of each start's folder may not be reachable by another account,
/// so the folder it is made in is checked rather than trusted,
/// and a folder that fails the check is passed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usableRoot(folder: string): string | undefined { try { mkdirSync(folder, { mode: 0o700 }) } catch (error) { if (error.code !== 'EEXIST') return undefined } const stats = lstatSync(folder); if (!stats.isDirectory() || (stats.mode & 0o077) !== 0) return undefined; return folder }
/// ```
fn usable_root(folder: &Path) -> Option<PathBuf> {
    let made: std::io::Result<()> = fs::DirBuilder::new().mode(0o700).create(folder);
    if let Err(error) = made
        && error.kind() != std::io::ErrorKind::AlreadyExists
    {
        // What: a parent that cannot hold the folder (read only, missing, or a file) is skipped; the next
        // candidate is tried.
        return None;
    }
    // What: `symlink_metadata` answers for the name itself, so a symbolic link standing where the folder
    // should be is seen as a link and not followed.
    let metadata: fs::Metadata = match fs::symlink_metadata(folder) {
        Ok(found) => found,
        Err(_) => {
            return None;
        }
    };
    if !metadata.is_dir() || metadata.mode() & 0o077 != 0 {
        // What: a folder another account may write in, or a link, is not this account's own.
        return None;
    }
    return Some(folder.to_path_buf());
}

/// What:
/// `fn make_start_folder(root: &Path) -> Option<PathBuf>` makes this start's own folder inside `root`.
/// Why:
/// The randomness the name needs sits in the folder,
/// because the link inside it must carry the tool's name exactly;
/// a name that already exists is passed over,
/// so a folder this start did not make is never used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeStartFolder(root: string): string | undefined { for (let attempt = 0; attempt < ATTEMPTS; attempt++) { const folder = join(root, `start-${process.pid}-${attempt}`); try { mkdirSync(folder, { mode: 0o700 }); return folder } catch (error) { if (error.code !== 'EEXIST') return undefined } } }
/// ```
fn make_start_folder(root: &Path) -> Option<PathBuf> {
    let process: u32 = std::process::id();
    for attempt in 0..START_FOLDER_ATTEMPTS {
        let folder: PathBuf = root.join(format!("{START_FOLDER_PREFIX}{process}-{attempt}"));
        let made: std::io::Result<()> = fs::DirBuilder::new().mode(0o700).create(&folder);
        if made.is_ok() {
            return Some(folder);
        }
        if let Err(error) = made
            && error.kind() != std::io::ErrorKind::AlreadyExists
        {
            // What: the root refuses new folders (it was removed, or a quota is full); no name for this start.
            return None;
        }
    }
    return None;
}

/// What:
/// `fn sweep_abandoned(root: &Path)` removes up to `ABANDONED_REMOVED_PER_START` folders left by starts
/// that never returned to remove their own.
/// Why:
/// A start that replaces this process cannot clean up after itself,
/// so the next start does it:
/// without the sweep the folders of every search would stay for as long as the login session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepAbandoned(root: string): void { let removed = 0; for (const entry of readdirSync(root)) { if (removed >= LIMIT) break; if (!entry.startsWith(PREFIX)) continue; if (age(join(root, entry)) < ABANDONED_AFTER) continue; clear(join(root, entry)); removed++ } }
/// ```
fn sweep_abandoned(root: &Path) {
    let entries: fs::ReadDir = match fs::read_dir(root) {
        Ok(found) => found,
        Err(_) => {
            return;
        }
    };
    let mut removed: u32 = 0;
    for entry in entries.flatten() {
        if removed >= ABANDONED_REMOVED_PER_START {
            break;
        }
        let name: std::ffi::OsString = entry.file_name();
        if !name.as_bytes().starts_with(START_FOLDER_PREFIX.as_bytes()) {
            continue;
        }
        let metadata: fs::Metadata = match fs::symlink_metadata(entry.path()) {
            Ok(found) => found,
            Err(_) => {
                continue;
            }
        };
        if !metadata.is_dir() {
            continue;
        }
        let age: Duration = match metadata.modified().ok().and_then(|modified| {
            return SystemTime::now().duration_since(modified).ok();
        }) {
            Some(found) => found,
            None => {
                // What: a folder whose clock reading is unreadable, or in the future, is left alone; it may
                // belong to a start that is running right now.
                continue;
            }
        };
        if age < ABANDONED_AFTER {
            continue;
        }
        clear_folder(&entry.path());
        removed += 1;
    }
}

/// What:
/// `fn clear_folder(folder: &Path)` removes every entry of a folder and then the folder.
/// Why:
/// A start's folder holds exactly one link,
/// but the sweep must not stop at a name it does not know,
/// because a folder it cannot empty cannot be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearFolder(folder: string): void { try { for (const entry of readdirSync(folder)) rmSync(join(folder, entry), { force: true }) } catch {} try { rmdirSync(folder) } catch {} }
/// ```
fn clear_folder(folder: &Path) {
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            let _ = fs::remove_file(entry.path());
        }
    }
    let _ = fs::remove_dir(folder);
}
