//! What:
//! The identity of a file system entry (device and inode,
//! read without following links),
//! the clock the lean-folder tools measure age against,
//! and the deadline every walk of theirs obeys.
//! Why:
//! A removal is judged on an identity taken when the entry was classified and checked again just before the unlink,
//! so a path that was swapped for another entry in between is never removed.
//! Nothing here may wait without end:
//! a walk that passes its deadline stops and says so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const identityOf = (path: string): { device: bigint; inode: bigint } => { const s = lstatSync(path, { bigint: true }); return { device: s.dev, inode: s.ino }; };
//! ```

/// The metadata fields that carry device and inode.
use std::os::unix::fs::MetadataExt;
/// Instants for deadlines and the system clock for ages.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};
/// Paths and the file system error type.
use std::{
    fs,
    io,
    path::Path,
};

/// The device and inode of one entry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Identity {
    /// The device number (`st_dev`).
    pub device: u64,
    /// The inode number (`st_ino`).
    pub inode: u64,
}

/// What:
/// `pub fn identity_of(path: &Path) -> io::Result<Identity>` reads the identity of the entry itself,
/// never of a link's target.
/// Why:
/// A removal must name what it removes,
/// and a link is removed as a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function identityOf(path: string): Identity  // lstat
/// ```
pub fn identity_of(path: &Path) -> io::Result<Identity> {
    let metadata: fs::Metadata = fs::symlink_metadata(path)?;
    return Ok(Identity {
        device: metadata.dev(),
        inode: metadata.ino(),
    });
}

/// What:
/// `pub fn seconds_since_epoch(time: SystemTime) -> i64` is a file time as whole seconds from the Unix epoch (negative before it).
/// Why:
/// Ages and thresholds are compared as plain integers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const secondsSinceEpoch = (time: Date): number => Math.floor(time.getTime() / 1000);
/// ```
pub fn seconds_since_epoch(time: SystemTime) -> i64 {
    return match time.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => -i64::try_from(before.duration().as_secs()).unwrap_or(i64::MAX),
    };
}

/// What:
/// `pub fn missing(path: &Path) -> bool` says whether the entry at a path is confirmed absent.
/// Why:
/// `Path::exists()` answers the same for a path that is not there and one whose metadata could not be read
/// (a directory this user may not search,
/// an input and output error,
/// a link that loops),
/// and a caller that removes what a path stands for must not read a refusal as absence:
/// only a `NotFound` answer is absence,
/// and every other answer keeps whatever the caller would remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missing = (path: string): boolean => { try { lstatSync(path); return false; } catch (error) { return error.code === 'ENOENT'; } };
/// ```
pub fn missing(path: &Path) -> bool {
    return matches!(fs::symlink_metadata(path), Err(error) if error.kind() == io::ErrorKind::NotFound);
}

/// What:
/// `pub fn modified_seconds(path: &Path) -> io::Result<i64>` is the modification time of the entry itself in seconds.
/// Why:
/// Idle and age rules read file times and nothing else of the entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const modifiedSeconds = (path: string): number => Math.floor(lstatSync(path).mtimeMs / 1000);
/// ```
pub fn modified_seconds(path: &Path) -> io::Result<i64> {
    return Ok(fs::symlink_metadata(path)?.mtime());
}

/// What:
/// `#[path = "failpoints_age_times.rs"] #[cfg(test)] pub(crate) mod age_times;` declares the switch that states a file's three times,
/// from the file beside this one.
/// Why:
/// No fixture can give a file an old status-change time,
/// so the age rule's cases are stated rather than made,
/// and the module that reads the times is the one that declares the switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // age-times.failpoints.ts, imported by this module
/// ```
#[cfg(test)]
#[path = "failpoints_age_times.rs"]
pub(crate) mod age_times;

/// The wall-clock time now in seconds,
/// the single place the tools read the clock so tests can pass their own.
pub fn now_seconds() -> i64 {
    return seconds_since_epoch(SystemTime::now());
}

/// A point in time after which a walk stops.
#[derive(Clone, Copy, Debug)]
pub struct Deadline {
    /// The instant the walk must be over by.
    at: Instant,
    /// What:
    ///     `Option<&'static AtomicBool>` is "nothing,
    ///     or a borrowed flag that lives as long as the program";
    ///     an `AtomicBool` may be set by one thread and read by another.
    /// Why:
    ///     A control says when the deadline passes,
    ///     at the event it waits for,
    ///     instead of hoping a time span is long enough on a loaded machine.
    ///     It exists in test builds only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// passedWhenTold?: { value: boolean }
    /// ```
    #[cfg(test)]
    told: Option<&'static std::sync::atomic::AtomicBool>,
}

/// Construction and tests of a deadline.
impl Deadline {
    /// A deadline `limit` from now.
    pub fn after(limit: Duration) -> Deadline {
        return Deadline {
            at: Instant::now() + limit,
            #[cfg(test)]
            told: None,
        };
    }

    /// A deadline that also passes once `flag` is set,
    /// for a control that says itself when the run's time is up.
    #[cfg(test)]
    pub(crate) fn passing_when(flag: &'static std::sync::atomic::AtomicBool) -> Deadline {
        return Deadline {
            told: Some(flag),
            ..Deadline::after(Duration::from_secs(600))
        };
    }

    /// Whether the deadline has passed.
    pub fn passed(&self) -> bool {
        #[cfg(test)]
        if self
            .told
            .is_some_and(|flag| return flag.load(std::sync::atomic::Ordering::SeqCst))
        {
            return true;
        }
        return Instant::now() >= self.at;
    }

    /// The time left,
    /// zero when it has passed.
    pub fn remaining(&self) -> Duration {
        return self.at.saturating_duration_since(Instant::now());
    }
}

/// What:
/// `pub struct FileTimes` is the three times the file system keeps for one file,
/// each in whole seconds from the Unix epoch:
/// when it was last read (`accessed`),
/// when its contents were last written (`modified`),
/// and when its metadata or contents were last changed (`changed`,
/// the status-change time).
/// Why:
/// The age rules weigh read against changed,
/// and the two existing rules weigh written against changed,
/// so a caller that reads an entry once gets all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileTimes = { accessed: number; modified: number; changed: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileTimes {
    /// The access time:
    /// when something last read this file.
    pub accessed: i64,
    /// The modification time:
    /// when the file's contents last changed.
    pub modified: i64,
    /// The status-change time:
    /// when the file's metadata or contents last changed.
    pub changed: i64,
}

/// What:
/// `pub fn file_times(path: &Path) -> io::Result<FileTimes>` is the three times of the entry at a path,
/// never of a link's target.
/// Why:
/// Every age rule of the cleanup reads an entry's times,
/// and one read gives them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileTimes = (path: string): FileTimes => { const s = lstatSync(path); return { accessed: s.atimeMs / 1000 | 0, modified: s.mtimeMs / 1000 | 0, changed: s.ctimeMs / 1000 | 0 }; };
/// ```
pub fn file_times(path: &Path) -> io::Result<FileTimes> {
    let metadata: fs::Metadata = fs::symlink_metadata(path)?;
    return Ok(FileTimes {
        accessed: metadata.atime(),
        modified: metadata.mtime(),
        changed: metadata.ctime(),
    });
}

/// What:
/// `pub fn stated_or_real_times(path: &Path) -> Option<FileTimes>` is a control's stated times for a path when one armed them,
/// and the file's own times otherwise.
/// Why:
/// No fixture can give a file an old status-change time,
/// so the cases that tell one day from two are stated by a control rather than made by dating files backwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statedOrRealTimes = (path: string): FileTimes | undefined => statedTimes(path) ?? fileTimes(path);
/// ```
pub fn stated_or_real_times(path: &Path) -> Option<FileTimes> {
    // What: `crate::lean_identity::age_times::stated_times(path)` is the times a control stated for exactly this path.
    // Why: the status-change time is written only by the kernel, so a control that needs an old one has to state it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = statedTimes(path);
    // if (stated !== undefined) return stated;
    // ```
    #[cfg(test)]
    if fs::symlink_metadata(path).is_ok()
        && let Some(stated) = crate::lean_identity::age_times::stated_times(path)
    {
        return Some(stated);
    }
    return file_times(path).ok();
}
