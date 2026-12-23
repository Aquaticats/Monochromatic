//! What:
//! How the whole-folder step reads when a host build folder was last built:
//! a handful of `stat` calls on the folder,
//! Cargo's rustc cache file at its top,
//! its profile directories,
//! and the lock files and working directories inside each profile.
//! Why:
//! The step judges a folder without reading its contents.
//! The stats use the newest of a directory's modification and status-change times,
//! and also a file's access time,
//! because:
//! - a build that compiles a unit changes that unit's `.timestamp` file,
//!   fingerprint hash and JSON,
//!   dep-info file and output directory,
//!   and Cargo writes all of them below a profile directory rather than at these fixed paths
//!   (`src/compiler/fingerprint/mod.rs:546-551`,
//!   `:1972-1986`,
//!   `src/compiler/mod.rs:484`,
//!   `:1220`,
//!   `src/compiler/custom_build.rs:595`);
//! - a build that finds every unit fresh returns `Job::new_fresh()` and writes no file at all
//!   (`src/compiler/fingerprint/mod.rs:500-501`),
//!   except under `-Z mtime-on-use`,
//!   which touches a unit's extensionless fingerprint hash file
//!   (`src/compiler/fingerprint/mod.rs:2025-2029`);
//! - every build that reaches Cargo's rustc info cache reads `<tree>/.rustc_info.json`
//!   (`src/context/mod.rs:456-481`,
//!   `src/util/rustc.rs:215-238`),
//!   so its access time moves on a fresh build where the mount records reads,
//!   while `Cache::drop` writes it only when its contents are dirty (`src/util/rustc.rs:303-314`);
//! - Cargo's lock files are opened read-write/create without a write
//!   (`src/compiler/layout.rs:178-201`,
//!   `src/util/flock.rs:248-251`),
//!   so opening them changes no time.
//! No one fixed file is written by every build.
//! Taking the newest time found,
//!   including the status-change time,
//! errs toward keeping a folder in use:
//! a metadata change moves status-change time later and keeps the folder longer.
//! A rebuild that changes only files inside a unit directory is missed by these fixed paths,
//! which errs toward removing that folder sooner than a deep read would.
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
    /// The newest of the modification,
    /// status-change and (for files) access times read.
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
fn times_of(path: &Path) -> Result<Option<(bool, FileTimes)>, io::Error> {
    let metadata: fs::Metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let Some(times): Option<FileTimes> = crate::lean_identity::stated_or_real_times(path) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "its timestamps could not be read",
        ));
    };
    return Ok(Some((metadata.is_dir(), times)));
}

/// What:
/// `fn record(path: &Path, newest: &mut i64) -> Result<(), AgeUnknown>` raises `newest` to a path's newest time.
/// Why:
/// Directories take their modification and status-change times,
/// not their access time,
/// because listing a directory to find its profile directories would itself refresh that access time;
/// files take their access time too,
/// because Cargo reads `.rustc_info.json` on every build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(path: string, newest: { value: number }): void { const found = timesOf(path); if (found === undefined) return; const t = Math.max(found.times.modified, found.times.changed, found.isDir ? 0 : found.times.accessed); newest.value = Math.max(newest.value, t); }
/// ```
fn record(
    path: &Path,
    newest: &mut i64,
) -> Result<(), AgeUnknown> {
    let (is_dir, times): (bool, FileTimes) = match times_of(path) {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(()),
        Err(error) => {
            return Err(AgeUnknown::Unreadable {
                path: path.to_path_buf(),
                why: error.to_string(),
            });
        }
    };
    let mut newest_here: i64 = times.modified.max(times.changed);
    if !is_dir {
        newest_here = newest_here.max(times.accessed);
    }
    *newest = (*newest).max(newest_here);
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
    record(tree, &mut newest)?;
    record(&tree.join(RUSTC_INFORMATION_FILE), &mut newest)?;
    record(&tree.join(LEDGER_FILE), &mut newest)?;
    let profiles: Vec<PathBuf> = match profile_dirs_of(tree, deadline) {
        Ok(found) => found,
        Err(WalkUnknown::DeadlinePassed) => return Err(AgeUnknown::DeadlinePassed),
        Err(WalkUnknown::FolderNotRead(not_read)) => {
            return Err(AgeUnknown::FolderNotRead(not_read));
        }
    };
    for profile in &profiles {
        record(profile, &mut newest)?;
        for lock in LOCK_FILE_NAMES {
            record(&profile.join(lock), &mut newest)?;
        }
        for directory in PROFILE_WORKING_DIRECTORIES {
            record(&profile.join(directory), &mut newest)?;
        }
    }
    return Ok(FolderReading {
        newest_seconds: newest,
        profiles,
    });
}
