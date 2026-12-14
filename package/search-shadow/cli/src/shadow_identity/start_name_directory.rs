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
/// and a name can already exist when an earlier process had this number;
/// a hundred tries is far more than the collision needs and still ends (owner rule:
/// nothing waits without end).
const START_FOLDER_ATTEMPTS: u32 = 100;

/// The age at which a start's folder is taken for one whose process was replaced before it could remove it.
/// What the threshold has to outlast is the few lines between the link being made
/// and the kernel opening it,
/// which is the only stretch in which the link is needed:
/// measured at 191 to 299 microseconds for a start that replaces its process
/// and 324 to 491 microseconds for one that starts a child,
/// ten rounds for each under a tracer that inflates every reading
/// (`doc/start-names/start-folder-life-arms.txt`),
/// so a minute is thousands of times longer than that stretch.
/// The folder of a child start lives as long as the tool it started:
/// measured at 3,289 to 5,305 microseconds for a search of one file
/// and 501,668 to 504,086 microseconds for a stand-in tool that sleeps half a second.
/// The sweep can therefore reach a folder whose start is still running,
/// which is harmless,
/// because the kernel opened the link at the start
/// and the removal that start makes afterwards is ignored when it fails.
/// A folder of a replaced start is removed by no process of its own,
/// and a minute is short enough that the next start removes it.
const ABANDONED_AFTER: Duration = Duration::from_secs(60);

/// How many abandoned folders one start removes.
/// Every start makes one folder and removes up to this many,
/// so the number of folders left behind falls by one per start while any are left;
/// a start whose sweep finds more than this removes some now and the rest on later starts,
/// which is why the cost of one start is at most one reading of each name in the root
/// plus this many cleared folders.
const ABANDONED_REMOVED_PER_START: u32 = 4;

// What:     `#[cfg(test)]` compiles the two items below into a test build only, and `pub` is what lets the shared unit
//           tests read them.
// Why:      A test stages these folders by hand and has to spell the prefix the sweep looks for and an age the sweep
//           acts on; reading them from here means a test cannot drift away from the one value the code uses.
//
// In TS you'd write (pseudocode):
// ```ts
// export const START_FOLDER_PREFIX_FOR_TESTS = START_FOLDER_PREFIX;   // test build only
// export const ABANDONED_AFTER_FOR_TESTS = ABANDONED_AFTER;           // test build only
// ```
#[cfg(test)]
pub const START_FOLDER_PREFIX_FOR_TESTS: &str = START_FOLDER_PREFIX;

/// What:
/// `pub const ABANDONED_AFTER_FOR_TESTS: Duration` is the age at which a start's folder counts as abandoned.
/// Why:
/// A test ages a folder it wants removed, and one it wants left alone is made now,
/// so the threshold the sweep compares with is the one value that decides both.
#[cfg(test)]
pub const ABANDONED_AFTER_FOR_TESTS: Duration = ABANDONED_AFTER;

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
        let root: PathBuf;
        let account: u32;
        match root_folder() {
            Some((found, number)) => {
                root = found;
                account = number;
            }
            None => {
                return None;
            }
        }
        sweep_abandoned(&root, account);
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
/// because a failed removal is the sweep's to repair and never a reason to fail the search.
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
    /// which for a start that runs the tool as a child is after the real tool has finished,
    /// so that folder lives as long as the tool does;
    /// a start that replaces this process never reaches it at all,
    /// and the sweep of a later start removes that folder.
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
/// `None` takes the choice away again,
/// so a thread states no folder until a test states one;
/// a start that reads the folders a test stated none of is the account's own folders,
/// and `root_folder` refuses it (issue 6873).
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

// What:     `thread_local!` declares storage each thread has its own copy of, and `Cell<u32>` is a number the tests both
//           read and write without borrowing the storage.
// Why:      The tests of this crate run as threads of one process, so one test's count of opens must not reach another
//           test's; the siblings `RefCell<u32>` and `AtomicU32` would either borrow the value or share it across
//           threads, and neither is what a count per test wants.
//
// In TS you'd write (pseudocode):
// ```ts
// const openedStartFolders = { value: 0 };  // per test, not per process
// ```
#[cfg(test)]
thread_local! {
    /// How many start folders the sweeps of this thread have opened.
    static OPENED_START_FOLDERS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// What:
/// `pub fn opened_start_folders_for_test() -> u32` is how many start folders the sweeps of this thread have opened.
/// Why:
/// The sweep leaves a young folder alone, and whether it opened that folder is the one thing a test can read that a
/// slow host cannot move;
/// a count of opens therefore answers what a timing could only guess at.
/// It is compiled for tests only, so no shipped start reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function openedStartFoldersForTest(): number { return openedStartFolders.value; }
/// ```
#[cfg(test)]
pub fn opened_start_folders_for_test() -> u32 {
    // What: `count.get()` copies the number out of this thread's storage, so the test reads it and the storage stays
    //       whole for the next call.
    // Why: a count handed back by reference would need a borrow that outlives this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openedStartFolders.value;
    // ```
    return OPENED_START_FOLDERS.with(|count| return count.get());
}

/// What:
/// `pub fn forget_opened_start_folders_for_test()` sets that count back to none.
/// Why:
/// Other tests of this thread may have run a start before this one, and a test that counted those opens would fail on
/// work another test did.
/// It is compiled for tests only, so no shipped start reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forgetOpenedStartFoldersForTest(): void { openedStartFolders.value = 0; }
/// ```
#[cfg(test)]
pub fn forget_opened_start_folders_for_test() {
    // What: `count.set(0)` writes the number this thread's storage holds, and holds nothing else.
    // Why: the caller then counts from this start alone, whatever this thread did before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openedStartFolders.value = 0;
    // ```
    OPENED_START_FOLDERS.with(|count| count.set(0));
}

/// What:
/// `const UNSTATED_ROOT_CHOICE` is the sentence the guard fails a test with,
/// saying what the test did,
/// which folders a start falls back on,
/// and the two calls that say what the test meant.
/// Why:
/// The test runner names the failing test,
/// so this line has to say why it failed and what to write instead,
/// and a reader of a red run then needs nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNSTATED_ROOT_CHOICE = 'a test of this crate started a program without stating the folder ...'
/// ```
#[cfg(test)]
const UNSTATED_ROOT_CHOICE: &str = "a test of this crate started a program without stating the folder its name is made in, and the folders a start falls back on are the account's own (`$XDG_RUNTIME_DIR`, `$TMPDIR`, `$HOME/.cache`: issue 6873): state a folder of the test's own (`use_root_for_test(Some(RootChoice::Use(folder)))`) or a machine that gives none (`Some(RootChoice::Unavailable)`)";

/// What:
/// `fn refuse_unless_stated()` is the guard,
/// and it panics when no test of this thread stated a folder for the start's name.
/// Why:
/// `root_folder` calls it before it reads any of `$XDG_RUNTIME_DIR`,
/// `$TMPDIR` and `$HOME`,
/// and in a test process those name the account's own folders,
/// so a test that stated none would read and write the person's own directories (issue 6873).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refuseUnlessStated = (): void => { if (cell.get() === undefined) crash(UNSTATED_ROOT_CHOICE) }
/// ```
#[cfg(test)]
fn refuse_unless_stated() {
    // What: `stated` is whether this thread's test stated a folder at all; `assert!` prints the guard's sentence
    // when it did not.
    // Why: the refusal has to be the one thing a test that reaches the account's own folders meets, and it names
    //  the two calls that state a folder instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = cell.get() !== undefined;
    // if (!stated) crash(UNSTATED_ROOT_CHOICE);
    // ```
    let stated: bool = ROOT_CHOICE.with(|slot| return slot.borrow().is_some());
    assert!(stated, "{}", UNSTATED_ROOT_CHOICE);
}

/// What:
/// `fn root_folder() -> Option<(PathBuf, u32)>` is the folder every start's folder is made in,
/// made when it is not there yet,
/// together with the number of the account it was checked for.
/// Why:
/// The link must live where this account may write and where an execution is allowed;
/// the first candidate that answers is used,
/// and `None` says this machine gave none,
/// which is a start through the descriptor and the older process name.
/// The account's number travels with the folder so the sweep that follows compares each folder it meets with the same
/// number the root was checked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootFolder(): [string, number] | undefined { let account: number; try { account = statSync('/proc/self').uid } catch { return undefined } for (const candidate of candidates()) { const folder = prepare(candidate, account); if (folder) return [folder, account] } }
/// ```
fn root_folder() -> Option<(PathBuf, u32)> {
    // What: the account's own number, read from `/proc/self`, whose record belongs to this process's effective user.
    // Why: a folder is only this account's own when its owner is that number, so it is read once here and handed to
    // every check below; a number that cannot be read leaves this start no folder to claim.
    let account: u32 = match fs::metadata("/proc/self") {
        Ok(metadata) => metadata.uid(),
        Err(_) => {
            return None;
        }
    };
    // What: the guard comes first in a test build, and then a test's own choice, whose `return` leaves this
    // function with that answer.
    // Why: the machine's own folders are read below, and they are the account's, so a test that stated no folder
    // must not reach them (issue 6873).
    #[cfg(test)]
    {
        refuse_unless_stated();
        if let Some(choice) = chosen_root() {
            let answered: Option<PathBuf> = match choice {
                RootChoice::Use(folder) => usable_root(&folder, account),
                RootChoice::Unavailable => None,
            };
            // What: `answered.map(|found| return (found, account))` turns the folder a test chose into the folder and
            // the account's number, and keeps `None` as `None`.
            // Why: the caller needs both, and a test that chose a folder still names it for the account it runs as.
            return answered.map(|found| return (found, account));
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
    // What: the folder's own name carries the account's number, so two accounts never share one folder.
    // Why: the name and the owner check say the same thing, and a name without the number would put both
    // accounts' starts in one folder.
    let name: String = format!("{ROOT_FOLDER_PREFIX}{account}");
    for candidate in candidates {
        if let Some(folder) = prepare_root(&candidate, &name, account) {
            return Some((folder, account));
        }
    }
    return None;
}

/// What:
/// `fn prepare_root(parent: &Path, name: &str, account: u32) -> Option<PathBuf>` makes `<parent>/<name>` when it is
/// not there,
/// and hands it back when it is a folder of the account numbered `account` that nothing else may write in.
/// Why:
/// A folder another account could write would let that account put a link there first,
/// so a folder that is not this account's own is skipped rather than trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareRoot(parent: string, name: string, account: number): string | undefined { try { mkdirSync(join(parent, name), { mode: 0o700 }) } catch (error) { if (error.code !== 'EEXIST') return undefined } const stats = lstatSync(folder); if (!stats.isDirectory() || (stats.mode & 0o077) !== 0 || stats.uid !== account) return undefined; return folder }
/// ```
fn prepare_root(
    parent: &Path,
    name: &str,
    account: u32,
) -> Option<PathBuf> {
    return usable_root(&parent.join(name), account);
}

/// What:
/// `fn usable_root(folder: &Path, account: u32) -> Option<PathBuf>` makes the folder when it is not there,
/// and hands it back when it is a folder the account numbered `account` owns
/// and that nothing else may write in.
/// Why:
/// The name of each start's folder may not be reachable by another account,
/// so the folder it is made in is checked rather than trusted,
/// and a folder that fails the check is passed over.
/// Gotcha:
/// Creating a folder that already exists answers "it exists" whatever its owner and mode are,
/// so this check is the only thing that tells an existing folder of this account's own
/// from one of another's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usableRoot(folder: string, account: number): string | undefined { try { mkdirSync(folder, { mode: 0o700 }) } catch (error) { if (error.code !== 'EEXIST') return undefined } const stats = lstatSync(folder); if (!stats.isDirectory() || (stats.mode & 0o077) !== 0 || stats.uid !== account) return undefined; return folder }
/// ```
fn usable_root(
    folder: &Path,
    account: u32,
) -> Option<PathBuf> {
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
    if !metadata.is_dir() || metadata.mode() & 0o077 != 0 || metadata.uid() != account {
        // What: a folder another account may write in, a link, or a folder another account owns, is not this
        // account's own.
        // Why: an account that may write inside another account's folder (an account running with root's
        // rights) could have its start folder and the link in it replaced by that folder's owner.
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
/// `fn age_of_name(path: &Path) -> Option<Duration>` is how long ago the name's own record was last written,
/// read without opening the name.
/// Why:
/// The sweep acts only on a folder older than `ABANDONED_AFTER`,
/// so an answer read from the name itself tells it what it needs to know before any folder is opened,
/// and a name it will leave alone costs one reading of that name and nothing else.
/// The record read is the name's own rather than the record of what it leads to,
/// so a link is judged by when the link was made and a folder by when the folder was last written inside.
/// Gotcha:
/// A reading that cannot be taken, and one that is in the future, is no answer at all rather than a young age;
/// the caller decides what that means, and the sweep leaves such a name alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ageOfName(path: string): number | undefined { try { const named = lstatSync(path); return ageOfReading(named.mtimeMs) } catch { return undefined } }
/// ```
fn age_of_name(path: &Path) -> Option<Duration> {
    // What: `symlink_metadata` answers for the name itself, so the link that stands where a folder belongs has its own
    //       reading and is not followed.
    // Why: following it would judge a moment by the age of a folder this module never made.
    let named: fs::Metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(_) => {
            return None;
        }
    };
    // What: `named.modified()` is when the record of this name was last written, and nothing when the system does not
    //       keep that time.
    // Why: it is the one reading an unopened name can give.
    let modified: SystemTime = match named.modified() {
        Ok(found) => found,
        Err(_) => {
            return None;
        }
    };
    // What: `age_of_reading(modified)` turns that clock reading into how long ago it was, or into `None` when it is in
    //       the future.
    // Why: both readings the sweep takes are compared with one threshold, so both are turned into an age the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ageOfReading(modified);
    // ```
    return age_of_reading(modified);
}

/// What:
/// `fn age_of_reading(modified: SystemTime) -> Option<Duration>` is how long ago a clock reading was.
/// Why:
/// The sweep takes two readings of one folder, the name's own and the opened folder's,
/// and one rule for turning a reading into an age is what keeps the two comparisons with `ABANDONED_AFTER` the same.
/// Gotcha:
/// `SystemTime::now().duration_since(modified)` is the system's subtraction of two clock readings, and it answers an
/// error, not a wrapped age, when `modified` is after the clock: a folder's time can stand in the future after a
/// wall-clock correction, and the sweep must not read that as an age past the threshold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ageOfReading(modified: number): number | undefined { const age = Date.now() - modified; return age < 0 ? undefined : age }
/// ```
fn age_of_reading(modified: SystemTime) -> Option<Duration> {
    // What: `.ok()` turns the answer into `Some(age)` for a reading in the past and `None` for one in the future, and the
    //       call without `;` is this function's tail expression, so it is what the caller gets.
    // Why: the caller treats no answer as a name to leave alone, which is what a reading in the future means.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return age < 0 ? undefined : age;
    // ```
    return SystemTime::now().duration_since(modified).ok();
}

/// What:
/// `fn sweep_abandoned(root: &Path, account: u32)` removes up to `ABANDONED_REMOVED_PER_START` folders of the account
/// numbered `account` that starts never returned to remove.
/// Why:
/// A start that replaces this process cannot clean up after itself,
/// so the next start does it:
/// without the sweep the folders of every search would stay for as long as the login session.
/// Gotcha:
/// A folder this account does not own is left whole.
/// The folder is identified by the record of the one that was opened,
/// so a name that is another account's folder is refused before anything inside it is read.
/// A name that is a symbolic link is left alone,
/// and nothing inside the folder it leads to is removed.
/// A name that is not a folder is never opened,
/// so a named pipe named like a start folder cannot make the sweep wait.
/// The age of a name is read before it is opened,
/// so a folder this start will not remove costs one reading of its name and is left unopened,
/// and the reading is taken again from the folder that was opened before anything inside it is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepAbandoned(root: string, account: number): void { let removed = 0; for (const entry of readdirSync(root)) { if (removed >= LIMIT) break; if (!entry.startsWith(PREFIX)) continue; const path = join(root, entry); const namedAge = ageOfName(path); if (namedAge === undefined || namedAge < ABANDONED_AFTER) continue; const folder = openFolderOf(path, account); if (folder === undefined) continue; if (!oldEnough(folder.metadata())) continue; clearFolder(path); removed++ } }
/// ```
fn sweep_abandoned(
    root: &Path,
    account: u32,
) {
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
        // What: `path` is the entry the loop is about, built once so the reading below and the removal after it name the
        //       same entry.
        // Why: the sweep reads a name, then opens it, then removes it, and all three have to be of one entry.
        let path: PathBuf = entry.path();
        // What: `named_age` is how long ago the entry's own record was written, read without opening anything.
        // Why: a folder younger than `ABANDONED_AFTER` belongs to a start that is running right now, so this start will
        //      not remove it, and opening it would cost this start four more calls for nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namedAge = ageOfName(path);
        // ```
        let named_age: Option<Duration> = age_of_name(&path);
        // What: `too_young` is whether that age is short of the threshold, which a missing age and a reading in the
        //       future also count as.
        // Why: a folder whose clock reading is unreadable, or in the future, may belong to a start that is running right
        //      now, so it is left alone.
        let too_young: bool = match named_age {
            Some(age) => age < ABANDONED_AFTER,
            None => true,
        };
        if too_young {
            continue;
        }
        // What: the folder itself, open, or nothing when it is not a folder this account owns.
        // Why: the record this check answers from is the one of the folder that was opened, so another account's
        // folder is left whole, and a name that is not a folder is never opened, so a named pipe there cannot make
        // this sweep wait for a writer.
        let folder: fs::File = match open_start_folder(&path, account) {
            Some(found) => found,
            None => {
                continue;
            }
        };
        let metadata: fs::Metadata = match folder.metadata() {
            Ok(found) => found,
            Err(_) => {
                continue;
            }
        };
        // What: `age` is how long ago the folder that was opened was last written inside, and the `and_then(age_of_reading)`
        //       turns that reading into an age or into nothing.
        // Why: the name's own reading was taken before the open, so a folder put under this name in between is judged by
        //      its own age here, and a young folder is never cleared on an old name's reading.
        let age: Duration = match metadata.modified().ok().and_then(age_of_reading) {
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
        clear_folder(&path);
        removed += 1;
    }
}

/// What:
/// `fn open_start_folder(folder: &Path, account: u32) -> Option<fs::File>` opens a folder,
/// and hands it back only when it is a folder the account numbered `account` owns
/// and its name is that folder itself rather than a link to another one.
/// Why:
/// The sweep unlinks what is inside a folder and then removes the folder,
/// so the folder is identified once,
/// by the record of the very folder that was opened,
/// and a folder of another account is left whole:
/// an account that may write in another account's folder could otherwise clear it,
/// which is what an account running with root's rights may do.
/// Gotcha:
/// The entry's own record is read before the open,
/// and an entry whose own record is not a folder is never opened.
/// Opening a name that is not a folder can wait without end,
/// because a named pipe answers an open only when a writer comes,
/// and no writer comes for a pipe a process of this account made by hand.
/// The record is read from the open folder and never from the name again,
/// so the answer is about the folder the caller then clears.
/// A name that is a symbolic link is left alone,
/// because the folder it leads to is not one this module made,
/// and clearing it would remove plain files a person keeps there.
/// The record of the name is read beside the record of the folder,
/// and the device and inode of a link's own record differ from those of the folder it leads to,
/// so a link is seen even though opening the name followed it.
/// What the first record cannot cover is a folder replaced by a named pipe between the two reads:
/// that open waits,
/// and the comparison after it is never reached.
/// The sweep calls this only for a name whose own record is readable and older than `ABANDONED_AFTER`,
/// which is exactly the set of folders it is about to clear,
/// so the window is narrower than the age of a folder that a start is still using.
/// The three flags that would close that window are `O_NONBLOCK` and `O_DIRECTORY` and `O_NOFOLLOW`,
/// and they belong to a crate three of these shadows do not share,
/// so this file carries the check that needs none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openStartFolder(folder: string, account: number): number | undefined { try { if (!lstatSync(folder).isDirectory()) return undefined; const fd = openSync(folder, 'r'); const opened = fstatSync(fd); const named = lstatSync(folder); if (named.isSymbolicLink() || named.dev !== opened.dev || named.ino !== opened.ino) { closeSync(fd); return undefined } if (opened.uid !== account || !opened.isDirectory()) { closeSync(fd); return undefined } return fd } catch { return undefined } }
/// ```
fn open_start_folder(
    folder: &Path,
    account: u32,
) -> Option<fs::File> {
    // What: `#[cfg(test)]` keeps this line out of a shipped start, and the call adds one to this thread's count of the
    //       folders its sweeps opened.
    // Why: the count is how a test reads that a folder the sweep will not remove was never opened, which no timing on a
    //      loaded machine can say as exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openedStartFolders.value += 1;   // test build only
    // ```
    #[cfg(test)]
    OPENED_START_FOLDERS.with(|count| count.set(count.get() + 1));
    // What: `named_before_open` is the entry's own record, read before anything is opened.
    // Why: it decides what the entry is, and an entry that is not a folder is never opened, so a named pipe there
    // cannot make this call wait for a writer.
    let named_before_open: fs::Metadata = match fs::symlink_metadata(folder) {
        Ok(found) => found,
        Err(_) => {
            return None;
        }
    };
    if !named_before_open.file_type().is_dir() {
        // What: a name that is a pipe, a plain file, a link or anything else that is not a folder is left alone.
        // Why: opening a named pipe for reading waits until a writer comes, and no writer comes for a name a process
        // of this account made by hand, so the whole start would wait with no output (owner rule: nothing waits
        // without end).
        return None;
    }
    let opened: fs::File = match fs::File::open(folder) {
        Ok(found) => found,
        Err(_) => {
            return None;
        }
    };
    // What: `opened.metadata()` answers from the descriptor, so it describes the folder that was opened and not
    // whatever the name points at by now.
    // Why: the owner check must be about the very folder whose entries are cleared next.
    let metadata: fs::Metadata = match opened.metadata() {
        Ok(found) => found,
        Err(_) => {
            return None;
        }
    };
    // What: `fs::symlink_metadata` answers for the name itself, so `named` is the record of the entry the sweep read
    // and never the record of what that entry leads to.
    // Why: opening the name follows a link that stands where a folder belongs, and an entry can be replaced between
    // the record above and the open, so this second record is what tells the folder the caller meant apart from the
    // folder a link leads to or from one put there in between.
    let named: fs::Metadata = match fs::symlink_metadata(folder) {
        Ok(found) => found,
        Err(_) => {
            return None;
        }
    };
    if named.file_type().is_symlink()
        || named.dev() != metadata.dev()
        || named.ino() != metadata.ino()
    {
        // What: a name that is a link, or one whose own record is not the record of the folder that was opened, is
        // not a folder this module made.
        // Why: the folder a link leads to holds whatever a person put there, and the sweep removes plain files, so
        // following the link would empty a folder the sweep was never meant to touch.
        return None;
    }
    if !metadata.is_dir() || metadata.uid() != account {
        // What: a folder another account owns is not this account's to clear.
        // Why: an account that may write inside it (one running with root's rights) would otherwise unlink entries of
        // another account's folder.
        return None;
    }
    // What: `Some(opened)` hands the open folder back, and the descriptor is closed when the caller drops it.
    // Why: the caller asks the folder's age from this record, which is the one that was checked.
    return Some(opened);
}

/// What:
/// `fn clear_folder(folder: &Path)` removes every entry of a folder and then the folder.
/// Why:
/// A start's folder holds exactly one link,
/// but the sweep must not stop at a name it does not know,
/// because a folder it cannot empty cannot be removed.
/// Gotcha:
/// This looks the name up again,
/// which a process of this same account could point elsewhere between the owner check and this call;
/// that is the same-account window this module already states as what the route gives up,
/// and an account that does not own the folder cannot write in it,
/// so no other account can move the name here.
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
