//! What:
//! The root folder a start's own folder is made in:
//! the candidates tried in order,
//! the check that makes such a folder this account's own,
//! and the folder a test states instead of the machine's own.
//! Why:
//! The folder a start's folder is made in must be one only this account may write in,
//! because that folder's owner could otherwise replace the start's folder and the link inside it,
//! so a folder that fails the check is passed over and the next candidate is tried.
//! A test cannot take a machine's own folders away from it,
//! so it states the folder to use,
//! or states that this machine gives none.
//! The link inside a start's folder,
//! the sweep of the folders abandoned starts left,
//! and the name each of them carries are in `start_name_directory.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // start-name-root-folder.ts
//! export function rootFolder(): [string, number] | undefined
//! export function useRootForTest(choice?: RootChoice): void
//! ```

/// Imports the file-system module that makes a candidate folder and reads its record.
use std::fs;

/// Imports the trait that adds `mode` to the folder builder,
/// which is how a folder is made writable by this account alone.
use std::os::unix::fs::DirBuilderExt;

/// Imports the trait that adds `uid` and `mode` to a folder's record,
/// which is how this module tells a folder this account owns and nothing else may write in.
use std::os::unix::fs::MetadataExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// The name of the folder every start's own folder is made in,
/// with the account's number appended so two accounts on one machine never share it.
const ROOT_FOLDER_PREFIX: &str = "monochromatic-shadow-start-names-";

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
#[cfg(any(test, feature = "test-only-switches"))]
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
#[cfg(any(test, feature = "test-only-switches"))]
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
#[cfg(any(test, feature = "test-only-switches"))]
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
#[cfg(any(test, feature = "test-only-switches"))]
fn chosen_root() -> Option<RootChoice> {
    return ROOT_CHOICE.with(|slot| return slot.borrow().clone());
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
#[cfg(any(test, feature = "test-only-switches"))]
const UNSTATED_ROOT_CHOICE: &str = "a test of this crate started a program without stating the folder its name is made in, and the folders a start falls back on are the account's own (`$XDG_RUNTIME_DIR`, `$TMPDIR`, `$HOME/.cache`: issue 6873): state a folder of the test's own (`use_root_for_test(Some(RootChoice::Use(folder)))`) or a machine that gives none (`Some(RootChoice::Unavailable)`)";

/// What:
/// `const TEST_PROCESS_VARIABLE: &str` is the name of the variable a test binary records its own process number in.
/// Why:
/// `refuse_unless_stated` runs only in the process whose own number the variable holds,
/// so a program a test starts,
/// which inherits its parent's number,
/// is not refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_PROCESS_VARIABLE = 'MONOCHROMATIC_EMPTY_HOME_PROCESS';
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
const TEST_PROCESS_VARIABLE: &str = "MONOCHROMATIC_EMPTY_HOME_PROCESS";

/// What:
/// `fn this_process_is_the_test_binary() -> bool` tells whether this process records its own number in the variable
/// a test binary sets.
/// Why:
/// The guard must stay for unit tests and must not fire in a program tests start,
/// and a program inherits its parent's number and never its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisProcessIsTheTestBinary(): boolean { return process.env[TEST_PROCESS_VARIABLE] === String(process.pid); }
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
fn this_process_is_the_test_binary() -> bool {
    // What: `std::env::var_os(TEST_PROCESS_VARIABLE)` reads the recorded number as operating-system text.
    // Why: the variable may be unset or hold anything, and none of those may make this function fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = process.env[TEST_PROCESS_VARIABLE];
    // ```
    let recorded: Option<std::ffi::OsString> = std::env::var_os(TEST_PROCESS_VARIABLE);
    // What: `std::process::id().to_string()` writes this process's number as text.
    // Why: the recorded value and this one are compared as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = String(process.pid);
    // ```
    let own: String = std::process::id().to_string();
    // What: `recorded.as_deref() == Some(OsStr::new(own.as_str()))` is true only when the variable names this process.
    // Why: a child program holds its parent's number and answers false here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recorded === own;
    // ```
    return recorded.as_deref() == Some(std::ffi::OsStr::new(own.as_str()));
}

/// What:
/// `fn refuse_unless_stated()` is the guard,
/// and it panics when no test of this thread stated a folder for the start's name.
/// Why:
/// `root_folder` calls it before it reads any of `$XDG_RUNTIME_DIR`,
/// `$TMPDIR` and `$HOME`,
/// and in a test process those name the account's own folders,
/// so a test that stated none would read and write the person's own directories (issue 6873).
/// A process that is not the test binary,
/// such as a program the test started,
/// is not refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refuseUnlessStated = (): void => { if (!thisProcessIsTheTestBinary()) return; if (cell.get() === undefined) crash(UNSTATED_ROOT_CHOICE) }
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
fn refuse_unless_stated() {
    // What: `is_test_binary` is whether this process records its own number as a test binary does.
    // Why: a program tests start must make its name in the machine's folders rather than fail the guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isTestBinary = thisProcessIsTheTestBinary();
    // ```
    let is_test_binary: bool = this_process_is_the_test_binary();
    if !is_test_binary {
        return;
    }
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
/// `fn usable_root(folder: &Path, account: u32) -> Option<PathBuf>` makes the folder when it is not there,
/// and hands it back when it is a folder the account numbered `account` owns
/// and that nothing else may write in.
/// Why:
/// The name of each start's folder may not be reachable by another account,
/// so the folder it is made in is checked rather than trusted,
/// and a folder that fails the check is passed over.
/// Gotcha:
/// Creating a folder that already exists answers "it exists" whatever its owner and mode are,
/// so this check is the only thing that tells an existing folder of this account's own from one of another's.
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
/// `pub(super) fn root_folder() -> Option<(PathBuf, u32)>` is the folder every start's folder is made in,
/// made when it is not there yet,
/// together with the number of the account it was checked for.
/// Why:
/// The link must live where this account may write and where an execution is allowed;
/// the first candidate that answers is used,
/// and `None` says this machine gave none,
/// which is a start through the descriptor and the older process name.
/// It is `pub(super)` because the one caller is beside it in `start_name_directory.rs`,
/// and no code outside the two files reaches it.
/// The account's number travels with the folder so the sweep that follows compares each folder it meets with the same
/// number the root was checked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootFolder(): [string, number] | undefined { let account: number; try { account = statSync('/proc/self').uid } catch { return undefined } for (const candidate of candidates()) { const folder = prepare(candidate, account); if (folder) return [folder, account] } }
/// ```
pub(super) fn root_folder() -> Option<(PathBuf, u32)> {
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
    #[cfg(any(test, feature = "test-only-switches"))]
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
