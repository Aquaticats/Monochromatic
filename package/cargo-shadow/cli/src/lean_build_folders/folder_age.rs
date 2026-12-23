//! What:
//! How the whole-folder step reads when a host build folder was last built:
//! a handful of `stat` calls on the folder,
//! Cargo's rustc cache file at its top,
//! its profile directories,
//! and the lock files and working directories inside each profile.
//! Why:
//! The step judges a folder without reading its contents,
//! and no reading may make a folder in use look old.
//! Cargo writes no file when a build finds everything fresh
//! (read at Cargo commit `39eba940bf913a566c4763c836cbe24b9f975200`,
//! the toolchain of this repository on 2026-12-23):
//! - a fresh unit answers `Job::new_fresh()` before anything is written
//!   (`src/cargo/compiler/fingerprint/mod.rs:503`),
//!   and only `-Z mtime-on-use` touches its fingerprint hash (`:2023`);
//! - every build reads `<tree>/.rustc_info.json`
//!   (`src/cargo/context/mod.rs:461`,
//!   `src/cargo/util/rustc.rs:238`)
//!   and writes it only when its contents changed (`:305`);
//! - the lock files are opened read-write with no write (`src/cargo/compiler/layout.rs:266-276`,
//!   `src/cargo/util/flock.rs:248`),
//!   which moves no time.
//! So the folder's age is the newest of:
//! - the modification time and the status-change time of each fixed path.
//!   The status-change time is never behind a write,
//!   and it is the hour of the copy for a folder copied with its old modification times,
//!   which the modification time would call old at once;
//! - the access time of `.rustc_info.json`,
//!   the one fixed file a fresh build reads.
//!   It moves only where the mount records reads,
//!   and under `relatime` at most once a day,
//!   so it can trail a fresh build by a day;
//! - the modification time of the ledger,
//!   which the shadow sets on every start of a subcommand that may compile,
//!   in a folder it keyed (`mark_built`),
//!   the one mark of a fresh build that does not depend on the mount.
//! A folder the shadow did not key,
//! used only by builds that find everything fresh,
//! can therefore still look old;
//! a held lock and a running program keep it while it is in use.
//! Directories never count their access time,
//! because listing them to find the profile directories would refresh it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readFolderAge(tree: string, deadline: Deadline): FolderReading | AgeUnknown
//! ```

/// Metadata,
/// paths and errors.
use std::{
    fs,
    io,
    path::{
        Path,
        PathBuf,
    },
};

/// The profile walk and what it could not read.
use crate::lean_build_trees::{
    NotRead,
    RUSTC_INFORMATION_FILE,
    WalkUnknown,
    profile_dirs_of,
};
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The three file times and the test-stated times.
use crate::lean_identity::FileTimes;
/// The lock file names Cargo writes in a profile directory.
use crate::lean_lock_probe::LOCK_FILE_NAMES;
/// The ledger the shadow writes in a folder it keyed.
use crate::lean_keyed_folder::LEDGER_FILE;

/// The working directories inside a profile directory whose own times are read.
const PROFILE_WORKING_DIRECTORIES: [&str; 4] =
    [".fingerprint", "build", "deps", "incremental"];

/// What:
/// `pub struct FolderReading` is the newest time of the fixed paths and the profile directories it read.
/// Why:
/// The profile directories are kept for the lock step,
/// so one walk finds them and one handful of stats times the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderReading = { newestSeconds: number; profiles: string[] }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderReading {
    /// The newest of the modification and status-change times read,
    /// and of the access time of `.rustc_info.json`.
    pub newest_seconds: i64,
    /// The profile directories of the tree,
    /// sorted by path.
    pub profiles: Vec<PathBuf>,
}

/// Why a folder's last build could not be read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgeUnknown {
    /// The deadline passed while the folders were listed.
    DeadlinePassed,
    /// A folder of the tree could not be listed,
    /// so its profile directories are not all known.
    FolderNotRead(
        /// The folder and why it was not listed.
        NotRead,
    ),
    /// A fixed path existed but its metadata could not be read.
    Unreadable {
        /// The path.
        path: PathBuf,
        /// Why it could not be read.
        why: String,
    },
    /// The folder was gone before this pass judged it.
    Gone,
}

/// What:
/// `fn times_of(path: &Path) -> Result<Option<FileTimes>, io::Error>` reads one path's times,
/// answering `None` when the path is absent and an error only when it exists and cannot be read.
/// Why:
/// An optional Cargo file that is not there is not a folder that cannot be read,
/// while a path that is there and refuses metadata keeps the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timesOf = (path: string): FileTimes | undefined => { try { const s = lstatSync(path); return { accessed: ..., modified: ..., changed: ... }; } catch (e) { if (e.code === 'ENOENT') return undefined; throw e; } }
/// ```
fn times_of(path: &Path) -> Result<Option<FileTimes>, io::Error> {
    match fs::symlink_metadata(path) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    let Some(times): Option<FileTimes> = crate::lean_identity::stated_or_real_times(path) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "its timestamps could not be read",
        ));
    };
    return Ok(Some(times));
}

/// What:
/// `fn record(path: &Path, reads_count: bool, newest: &mut i64) -> Result<(), AgeUnknown>` raises `newest`
/// to a path's modification or status-change time,
/// and with `reads_count` also to its access time.
/// Why:
/// The status-change time keeps a copied folder young,
/// and the access time is asked of the one file whose reading says a build ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(path: string, readsCount: boolean, newest: { value: number }): void { const found = timesOf(path); if (found === undefined) return; newest.value = Math.max(newest.value, found.modified, found.changed, readsCount ? found.accessed : 0); }
/// ```
fn record(
    path: &Path,
    reads_count: bool,
    newest: &mut i64,
) -> Result<(), AgeUnknown> {
    let times: FileTimes = match times_of(path) {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(()),
        Err(error) => {
            return Err(AgeUnknown::Unreadable {
                path: path.to_path_buf(),
                why: error.to_string(),
            });
        }
    };
    *newest = (*newest).max(times.modified).max(times.changed);
    if reads_count {
        *newest = (*newest).max(times.accessed);
    }
    return Ok(());
}

/// What:
/// `pub fn read_folder_age(tree: &Path, deadline: &Deadline) -> Result<FolderReading, AgeUnknown>` reads the folder's last build from its fixed paths.
/// Why:
/// This is the handful of `stat` calls the step judges a folder by,
/// never a read of the files Cargo wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readFolderAge(tree: string, deadline: Deadline): FolderReading { let newest = 0; record(tree, newest); record(join(tree, '.rustc_info.json'), newest); record(join(tree, LEDGER_FILE), newest); const profiles = profileDirsOf(tree, deadline); for (const profile of profiles) { record(profile, newest); for (const lock of LOCK_FILE_NAMES) record(join(profile, lock), newest); for (const dir of PROFILE_WORKING_DIRECTORIES) record(join(profile, dir), newest); } return { newestSeconds: newest, profiles }; }
/// ```
pub fn read_folder_age(
    tree: &Path,
    deadline: &Deadline,
) -> Result<FolderReading, AgeUnknown> {
    if crate::lean_identity::missing(tree) {
        return Err(AgeUnknown::Gone);
    }
    let mut newest: i64 = 0;
    record(tree, false, &mut newest)?;
    record(&tree.join(RUSTC_INFORMATION_FILE), true, &mut newest)?;
    record(&tree.join(LEDGER_FILE), false, &mut newest)?;
    let profiles: Vec<PathBuf> = match profile_dirs_of(tree, deadline) {
        Ok(found) => found,
        Err(WalkUnknown::DeadlinePassed) => return Err(AgeUnknown::DeadlinePassed),
        Err(WalkUnknown::FolderNotRead(not_read)) => {
            return Err(AgeUnknown::FolderNotRead(not_read));
        }
    };
    for profile in &profiles {
        record(profile, false, &mut newest)?;
        for lock in LOCK_FILE_NAMES {
            record(&profile.join(lock), false, &mut newest)?;
        }
        for directory in PROFILE_WORKING_DIRECTORIES {
            record(&profile.join(directory), false, &mut newest)?;
        }
    }
    return Ok(FolderReading {
        newest_seconds: newest,
        profiles,
    });
}
