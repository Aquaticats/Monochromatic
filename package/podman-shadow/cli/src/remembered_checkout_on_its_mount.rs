//! What:
//! Decides of each remembered checkout whether a pass can read it,
//! may forget its record because the checkout was deleted on the disk that stands there now,
//! or must keep every named image and volume because the disk it stood on is not mounted.
//! Why:
//! A checkout inside a folder removed with it is gone for good,
//! while a checkout whose disk is not mounted now may be back tomorrow;
//! the mount point written in the record tells the two apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkoutsForAPass(state: string, nowSeconds: number, forgetAfterSeconds: number): { checkouts: string[]; unreadable: string[] }
//! ```

/// Import the file calls that look at the checkout folder and the mount table.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the mount table reader and the mount covering one path.
use crate::mountinfo::{
    MountEntry,
    covering_mount,
    parse_mountinfo,
};
/// Import the record age check.
use crate::remembered_checkout_record::record_is_older_than;
/// Import the remembered records and the two record operations a pass needs.
use crate::remembered_checkouts::{
    RememberedCheckout,
    forget_checkout,
    read_remembered_checkouts,
};

/// What:
/// `RememberedCheckoutState` is what a pass decides about one remembered checkout.
/// Why:
/// A readable checkout adds its sources,
/// a forgotten one removes its record,
/// and an unreadable one keeps every named image and volume in that pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RememberedCheckoutState =
///   | { kind: 'readable'; folder: string }
///   | { kind: 'forgotten' }
///   | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RememberedCheckoutState {
    /// The checkout folder is there on the mount it was recorded on and can be read.
    Readable(
        /// The checkout folder a pass reads the sources of.
        PathBuf,
    ),
    /// The checkout is gone for good and its record goes.
    Forgotten,
    /// The checkout may only be out of reach,
    /// and its record stays.
    Unreadable(
        /// The sentence naming the checkout and why it may be out of reach.
        String,
    ),
}

/// What:
/// `fn current_mount_point(mounts: &[MountEntry], path: &Path) -> Option<String>` answers the mount point covering
/// `path` in the given mount table.
/// Why:
/// The record's mount point is compared with the mount covering the nearest folder still there,
/// which the test hands in as a made-up table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const currentMountPoint = (mounts: MountEntry[], path: string): string | undefined =>
///   coveringMount(mounts, path)?.mountPoint;
/// ```
fn current_mount_point(
    mounts: &[MountEntry],
    path: &Path,
) -> Option<String> {
    let text: &str = path.to_str()?;
    let entry: &MountEntry = covering_mount(mounts, text)?;
    return Some(entry.mount_point.clone());
}

/// What:
/// `fn nearest_existing_folder(folder: &Path) -> Option<PathBuf>` walks upward from `folder` and answers the first
/// folder that is there now.
/// Why:
/// When the checkout and the folder it stood in are gone,
/// the nearest folder still there names the mount that holds what is left of the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nearestExistingFolder(folder: string): string | undefined {
///   let current = dirname(folder);
///   for (;;) {
///     try { if (statSync(current).isDirectory()) return current; } catch {}
///     const parent = dirname(current); if (parent === current) return undefined; current = parent;
///   }
/// }
/// ```
fn nearest_existing_folder(folder: &Path) -> Option<PathBuf> {
    let mut current: &Path = folder.parent()?;
    loop {
        if let Ok(metadata) = fs::metadata(current)
            && metadata.is_dir()
        {
            return Some(current.to_path_buf());
        }
        let parent: &Path = current.parent()?;
        if parent == current {
            return None;
        }
        current = parent;
    }
}

/// What:
/// `pub fn judge_remembered_checkout(...) -> RememberedCheckoutState` decides one remembered checkout.
/// Why:
/// A folder still there on its recorded mount is read,
/// a folder gone while its nearest folder still stands on that mount was deleted with the disk there,
/// and anything else may only be out of reach and stays unreadable until it was untouched longer than
/// `forget_after_seconds`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judgeRememberedCheckout(recorded: RememberedCheckout, mounts: MountEntry[], nowSeconds: number, forgetAfterSeconds: number): RememberedCheckoutState {
///   const stat = tryStat(recorded.folder);
///   if (stat.present) {
///     if (recorded.mountPoint === '') return { kind: 'readable', folder: recorded.folder };
///     const current = currentMountPoint(mounts, recorded.folder);
///     if (current === undefined || current === recorded.mountPoint) return { kind: 'readable', folder: recorded.folder };
///     if (recordIsOlderThan(recorded.record, nowSeconds, forgetAfterSeconds)) return { kind: 'forgotten' };
///     return { kind: 'unreadable', reason: `${recorded.folder}: it stands on mount point ${current} now, not on the recorded ${recorded.mountPoint}` };
///   }
///   if (stat.error !== 'ENOENT') return { kind: 'unreadable', reason: `${recorded.folder}: ${stat.error}` };
///   const ancestor = nearestExistingFolder(recorded.folder);
///   const current = ancestor === undefined ? undefined : currentMountPoint(mounts, ancestor);
///   if (recorded.mountPoint !== '' && current !== undefined && current === recorded.mountPoint) return { kind: 'forgotten' };
///   if (recordIsOlderThan(recorded.record, nowSeconds, forgetAfterSeconds)) return { kind: 'forgotten' };
///   return { kind: 'unreadable', reason: `${recorded.folder}: its folder is gone and the folder above it stands on mount point ${current ?? 'unknown'}, not on the recorded ${recorded.mountPoint || 'unknown'}` };
/// }
/// ```
pub fn judge_remembered_checkout(
    recorded: &RememberedCheckout,
    mounts: &[MountEntry],
    now_seconds: i64,
    forget_after_seconds: i64,
) -> RememberedCheckoutState {
    match fs::symlink_metadata(&recorded.folder) {
        Ok(_) => {
            if recorded.mount_point.is_empty() {
                return RememberedCheckoutState::Readable(recorded.folder.clone());
            }
            let Some(current) = current_mount_point(mounts, &recorded.folder) else {
                return RememberedCheckoutState::Readable(recorded.folder.clone());
            };
            if current == recorded.mount_point {
                return RememberedCheckoutState::Readable(recorded.folder.clone());
            }
            if record_is_older_than(&recorded.record, now_seconds, forget_after_seconds) {
                return RememberedCheckoutState::Forgotten;
            }
            return RememberedCheckoutState::Unreadable(format!(
                "{}: it stands on mount point {current} now, not on the recorded {}",
                recorded.folder.display(),
                recorded.mount_point
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let ancestor: Option<PathBuf> = nearest_existing_folder(&recorded.folder);
            let current: Option<String> = ancestor
                .as_deref()
                .and_then(|folder| return current_mount_point(mounts, folder));
            if !recorded.mount_point.is_empty()
                && current.as_deref() == Some(recorded.mount_point.as_str())
            {
                return RememberedCheckoutState::Forgotten;
            }
            if record_is_older_than(&recorded.record, now_seconds, forget_after_seconds) {
                return RememberedCheckoutState::Forgotten;
            }
            return RememberedCheckoutState::Unreadable(format!(
                "{}: its folder is gone and the folder above it stands on mount point {}, not on the recorded {}",
                recorded.folder.display(),
                current.as_deref().unwrap_or("unknown"),
                if recorded.mount_point.is_empty() {
                    "unknown"
                } else {
                    recorded.mount_point.as_str()
                }
            ));
        }
        Err(error) => {
            return RememberedCheckoutState::Unreadable(format!(
                "{}: {error}",
                recorded.folder.display()
            ));
        }
    }
}

/// What:
/// `pub fn checkouts_for_a_pass(state: &Path, now_seconds: i64, forget_after_seconds: i64)` reads every remembered
/// checkout,
/// forgets the records of those gone on the mount that is still there,
/// and answers the folders to read and the reasons that keep every named image and volume.
/// Why:
/// The pass gets one list and one list of reasons,
/// and its own code stays free of mountinfo and record details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkoutsForAPass(state: string, nowSeconds: number, forgetAfterSeconds: number): [string[], string[]] {
///   let records; try { records = readRememberedCheckouts(state); } catch (reason) { return [[], [reason]]; }
///   let mounts: MountEntry[] = [];
///   try { mounts = parseMountinfo(readFileSync('/proc/self/mountinfo', 'utf8')); } catch {}
///   const checkouts: string[] = []; const unreadable: string[] = [];
///   for (const recorded of records) {
///     const state = judgeRememberedCheckout(recorded, mounts, nowSeconds, forgetAfterSeconds);
///     if (state.kind === 'readable') { if (!checkouts.includes(state.folder)) checkouts.push(state.folder); }
///     else if (state.kind === 'forgotten') { const _ = forgetCheckout(recorded.record); }
///     else unreadable.push(state.reason);
///   }
///   return [checkouts, unreadable];
/// }
/// ```
pub fn checkouts_for_a_pass(
    state: &Path,
    now_seconds: i64,
    forget_after_seconds: i64,
) -> (Vec<PathBuf>, Vec<String>) {
    let records: Vec<RememberedCheckout> = match read_remembered_checkouts(state) {
        Ok(found) => found,
        Err(reason) => return (Vec::new(), vec![reason]),
    };
    let mounts: Vec<MountEntry> = match fs::read_to_string("/proc/self/mountinfo") {
        Ok(text) => parse_mountinfo(&text),
        Err(_) => Vec::new(),
    };
    let mut checkouts: Vec<PathBuf> = Vec::new();
    let mut unreadable: Vec<String> = Vec::new();
    for recorded in records {
        match judge_remembered_checkout(&recorded, &mounts, now_seconds, forget_after_seconds) {
            RememberedCheckoutState::Readable(folder) => {
                if !checkouts.contains(&folder) {
                    checkouts.push(folder);
                }
            }
            RememberedCheckoutState::Forgotten => {
                let _ = forget_checkout(&recorded.record);
            }
            RememberedCheckoutState::Unreadable(reason) => unreadable.push(reason),
        }
    }
    return (checkouts, unreadable);
}

/// The tests of judging a remembered checkout by the mount it stood on.
#[cfg(test)]
#[path = "remembered_checkout_on_its_mount_tests.rs"]
mod remembered_checkout_on_its_mount_tests;

/// The tests of remembering and judging a checkout by a real mount in a private namespace.
#[cfg(test)]
#[path = "remembered_checkout_on_its_real_mount_tests.rs"]
mod remembered_checkout_on_its_real_mount_tests;
