//! What:
//!  Whether nothing changed one file of a worktree,
//!  or any folder above it,
//!  since the moment the add finished giving the worktree its bytes.
//! Why:
//!  A ZFS clone and an ordinary add both keep every file's change time (`ctime`):
//!  the moment its bytes,
//!  its name,
//!  its mode or its links were last changed.
//!  No program can set that time;
//!  a program can only set the modification time,
//!  and doing so moves the change time to now.
//!  So a change time before that moment says the file's own bytes are the ones the add gave,
//!  but only while no folder above it changed since that moment.
//!  Renaming a folder moves that folder's change time and no change time below it,
//!  and adding or removing a name in a folder moves both its change and modification times.
//!  A file of a moved folder keeps its old change time under either,
//!  so a changed folder needs the file itself to say it came from the add:
//!  the file's birth time (`statx` `btime`) is read for that.
//!  For an ordinary add,
//!  including a btrfs add whose empty subvolume Git fills and the wrapper then copies into,
//!  the registration folder is made before Git fills the worktree and the wrapper copies the ignored files,
//!  so a copied file was born not before that folder
//!  and its change time is before the record the add writes after the copy.
//!  A file of an older folder a person moved in was born before the registration folder,
//!  so for an ordinary add it keeps the worktree whatever the folders' times say.
//!  A btrfs snapshot add swaps in a snapshot of its source,
//!  whose files keep the source's birth times before the registration folder,
//!  so its worktree root is told from an ordinary copy's and its files keep the folder rule.
//!  For a ZFS clone,
//!  what came with the clone was born before the clone's origin snapshot and has not changed since;
//!  a file moved in from outside the dataset is a copy,
//!  so its change time is new and it keeps the worktree by that alone.
//!  What a person moved about inside the clone came with the clone:
//!  its birth is before the snapshot and its change time is before the snapshot too,
//!  so the clone proof holds even while a folder above it moved or gained a name.
//!  A file system with no birth time proves neither case,
//!  and a changed folder keeps the worktree as the strict rule did.
//!  Folders that did not change keep the cheap age proof for their whole subtree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const asTheAddPutIt = unchangedSince(worktree, path, addMoment);
//! ```

/// Import the birth-time reader.
/// What:
///  `birth_time_of` reads `statx` birth time and lets a control hide it or make it coarse.
/// Why:
///  A file system without a birth time must fall back to the strict folder rule,
///  and a control must prove that fallback without such a file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { birthTimeOf } from './lock_birth_times';
/// ```
use crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::birth_time_of;
/// Import the reading of a file's numbers.
/// What:
///  `MetadataExt` adds `ctime()`,
///  the change time in whole seconds since 1970,
///  to what `stat` answers.
/// Why:
///  The question below is asked with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat } from 'node:fs/promises'; // Stats has ctime built in
/// ```
use std::os::unix::fs::MetadataExt as _;
/// Import the borrowed path type.
/// What:
///  `Path` is a view of a filesystem path somebody else owns.
/// Why:
///  Both paths here are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// Import the epoch for turning a birth time into seconds and nanoseconds.
/// What:
///  `UNIX_EPOCH` is the zero of `SystemTime`.
/// Why:
///  The birth time helper answers `SystemTime`,
///  while the change-time comparison works in seconds and nanoseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const epoch = 0;
/// ```
use std::time::UNIX_EPOCH;

/// What:
///  Where the moment of an add comes from,
///  and for an ordinary add when its registration folder was made.
/// Why:
///  An ordinary add proves its copied file by birth after the registration folder,
///  while a ZFS clone proves it by birth before the origin snapshot;
///  the folder rule is relaxed only when the file itself carries that proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddSource = { kind: 'ordinary'; registrationMade?: [number, number] } | { kind: 'clone' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AddSource {
    /// A wrapper add whose files were copied after Git made the registration folder.
    Ordinary {
        /// The birth time of the registration folder,
        /// or nothing when the file system reports none.
        registration_made: Option<(i64, u32)>,
    },
    /// A btrfs snapshot add whose worktree root is a snapshot of its source.
    /// Its files keep the source's own birth times,
    /// which lie before the registration folder.
    BtrfsSnapshot,
    /// A ZFS clone made from an origin snapshot.
    Clone,
}

/// What:
///  The moment the add finished giving a worktree its ignored state:
///  the creation second of a ZFS clone's origin snapshot,
///  or the modification time of the record the ordinary add writes after its copy;
///  and for an ordinary add with a record of this release,
///  the moment the add began.
/// Why:
///  A file's change time is compared with it,
///  and the ordinary add's record has nanoseconds while the snapshot is given in whole seconds.
///  A file whose modification time is not older than the add's start keeps the worktree:
///  the copy keeps the source's old modification time,
///  so a newer file was not copied from what stood there before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddMoment = { second: bigint; nanosecond: number; source: AddSource; started?: [number, number] };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct AddMoment {
    /// Seconds since 1970,
    /// the type `MetadataExt` answers.
    pub(crate) second: i64,
    /// Nanoseconds within that second;
    /// zero for a whole-second snapshot.
    pub(crate) nanosecond: u32,
    /// Which add made the worktree and what the file's birth must show.
    source: AddSource,
    /// When the ordinary add began,
    /// or nothing for a path-only record of an earlier release and for a clone.
    started: Option<(i64, u32)>,
}

impl AddMoment {
    /// What:
    ///  The moment of a ZFS clone's origin snapshot.
    /// Why:
    ///  A clone's files prove themselves by birth before this second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// AddMoment.snapshot(second)
    /// ```
    pub(crate) fn snapshot(second: i64) -> AddMoment {
        return AddMoment {
            second,
            nanosecond: 0,
            source: AddSource::Clone,
            started: None,
        };
    }

    /// What:
    ///  The moment an ordinary add wrote its record,
    ///  with the registration folder's birth time read once for the copy proof.
    /// Why:
    ///  The record dates the copy's end,
    ///  and the registration folder dates its beginning.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// AddMoment.ordinary(second, nanosecond, admin)
    /// ```
    pub(crate) fn ordinary(
        second: i64,
        nanosecond: u32,
        admin: &Path,
    ) -> AddMoment {
        return AddMoment {
            second,
            nanosecond,
            source: AddSource::Ordinary {
                registration_made: birth_in_parts(admin),
            },
            started: None,
        };
    }

    /// What:
    ///  The moment a btrfs snapshot add wrote its record,
    ///  dated in nanoseconds like an ordinary add.
    /// Why:
    ///  The snapshot carries its source's files and birth times,
    ///  older than the registration folder,
    ///  so the ordinary add's younger-birth proof cannot judge its files;
    ///  the folder rule dates them against this record instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// AddMoment.btrfsSnapshot(second, nanosecond)
    /// ```
    pub(crate) fn btrfs_snapshot(
        second: i64,
        nanosecond: u32,
    ) -> AddMoment {
        return AddMoment {
            second,
            nanosecond,
            source: AddSource::BtrfsSnapshot,
            started: None,
        };
    }

    /// What:
    ///  The same moment with the ordinary add's start from its record.
    /// Why:
    ///  A record made by the version in use carries no start,
    ///  so it stays without one and is judged as that version judged it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// AddMoment.withStarted(started)
    /// ```
    pub(crate) fn with_started(
        self,
        started: Option<(i64, u32)>,
    ) -> AddMoment {
        return AddMoment {
            started,
            ..self
        };
    }
}

/// What:
///  A birth time as seconds and nanoseconds since 1970,
///  or nothing when the file system reports none.
/// Why:
///  One read feeds both the ordinary add's folder comparison and the clone's snapshot comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const birthInParts = (path) => { const t = birthTimeOf(path); return t ? [sec(t), nsec(t)] : undefined; };
/// ```
fn birth_in_parts(path: &Path) -> Option<(i64, u32)> {
    let born = birth_time_of(path)?;
    let since = born.duration_since(UNIX_EPOCH).ok()?;
    let second: i64 = i64::try_from(since.as_secs()).ok()?;
    return Some((second, since.subsec_nanos()));
}

/// What:
///  Whether a time stands before `moment`.
/// Why:
///  A time at the moment itself is no proof it came before the add finished,
///  so it counts as changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = (sec, nsec, moment) => sec < moment.second || (sec === moment.second && nsec < moment.nanosecond);
/// ```
fn before(
    second: i64,
    nanosecond: i64,
    moment: AddMoment,
) -> bool {
    return second < moment.second
        || (second == moment.second && nanosecond < i64::from(moment.nanosecond));
}

/// What:
///  Whether one seconds-and-nanoseconds pair stands strictly before another.
/// Why:
///  A file is born before a snapshot or not before a registration folder,
///  and those two comparisons need the same pair order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pairBefore = (a, b) => a[0] < b[0] || (a[0] === b[0] && a[1] < b[1]);
/// ```
fn pair_before(
    first: (i64, u32),
    second: (i64, u32),
) -> bool {
    return first.0 < second.0 || (first.0 == second.0 && first.1 < second.1);
}

/// What:
///  Whether `inside` itself says it came from the add,
///  so a folder above it may have changed without keeping the worktree.
/// Why:
///  An ordinary add copied the file after the registration folder was made,
///  so a copied file was born not before that folder;
///  a ZFS clone's file came with the clone,
///  so it was born before the origin snapshot.
///  A file with no birth time,
///  an ordinary add whose registration folder has no birth time,
///  a btrfs snapshot's file,
///  and any other file prove nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const provesAdd = (moment, born) => moment.source.kind === 'clone' ? born && pairBefore(born, moment) : moment.source.registrationMade && born && !pairBefore(born, registrationMade);
/// ```
fn file_carries_the_add(
    moment: AddMoment,
    born: Option<(i64, u32)>,
    modified: Option<(i64, u32)>,
) -> bool {
    return match (moment.source, born, modified) {
        (
            AddSource::Ordinary {
                registration_made: Some(made),
            },
            Some(file_born),
            Some(file_modified),
        ) => {
            // A copied file was born after the registration folder and keeps the source's older modification time.
            // A fresh note written elsewhere during a long add and moved in afterwards was also born after that
            // folder, but its modification time is not older than that folder or than the add's start.
            let before_the_add: (i64, u32) = match moment.started {
                Some(started) => started,
                None => made,
            };
            !pair_before(file_born, made) && pair_before(file_modified, before_the_add)
        }
        (AddSource::Clone, Some(file_born), _) => {
            pair_before(file_born, (moment.second, moment.nanosecond))
        }
        _ => {
            // A file with no birth time, an ordinary add whose registration folder has no birth time,
            // a btrfs snapshot's file and any other file prove nothing,
            // so a changed folder keeps the worktree as the strict rule did.
            false
        }
    };
}

/// What:
///  Whether `inside`,
///  a path below `worktree`,
///  kept its own change time before `moment`
///  and no folder between the two changed after it,
///  unless the file itself carries the add's proof.
/// Why:
///  A file whose change time is not before `moment` was written or renamed after the add,
///  so it keeps the worktree.
///  An ordinary add's file born before the registration folder keeps the worktree
///  whatever the folders' change times say,
///  since an older folder moved in during the add can leave both before the record.
///  A folder whose change time is not before `moment` was renamed,
///  had its mode changed,
///  or gained or lost a name after the add,
///  and any of those can leave an old file at another path,
///  so it keeps the worktree unless the file's own birth time proves it came from the add.
///  Any question the filesystem does not answer is `false`,
///  which keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unchangedSince(worktree: string, inside: string, moment: AddMoment): boolean
/// ```
pub(crate) fn unchanged_since(
    worktree: &Path,
    inside: &Path,
    moment: AddMoment,
) -> bool {
    let Ok(inside_entry) = std::fs::symlink_metadata(inside) else {
        return false;
    };
    let born: Option<(i64, u32)> = birth_in_parts(inside);
    let modified: Option<(i64, u32)> = Some((
        inside_entry.mtime(),
        u32::try_from(inside_entry.mtime_nsec()).unwrap_or(0),
    ));
    if let Some(started) = moment.started
        && let Some(file_modified) = modified
        && !pair_before(file_modified, started)
    {
        return false;
    }
    let proved: bool = file_carries_the_add(moment, born, modified);
    // What: `match` answers whether this is an ordinary add whose file was born before the registration folder.
    // Why:  a person can move an older folder in while the add runs,
    //       whose folder and file change times both lie before the record the add writes at its end;
    //       the file's birth time before the registration folder alone keeps the worktree, whatever the folders say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bornBeforeRegistration = moment.source.kind === 'ordinary' && moment.source.registrationMade && born && pairBefore(born, moment.source.registrationMade);
    // ```
    let born_before_registration: bool = match (moment.source, born) {
        (
            AddSource::Ordinary {
                registration_made: Some(made),
            },
            Some(file_born),
        ) => pair_before(file_born, made),
        _ => false,
    };
    if born_before_registration {
        return false;
    }
    // What: `ancestors()` walks the path itself and then each folder above it.
    // Why:  the walk ends at the worktree, whose own change time moves with every new name at its top
    //       and which nobody can rename from inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let path = inside; path !== worktree; path = dirname(path)) { ... }
    // ```
    for path in inside.ancestors() {
        if path == worktree {
            return true;
        }
        // What: `symlink_metadata` is `lstat`; `let Ok(entry) = .. else` takes the answer out or leaves at once.
        // Why:  a link is dated itself, never what it points at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entry; try { entry = await lstat(path); } catch { return false; }
        // ```
        let Ok(entry) = std::fs::symlink_metadata(path) else {
            return false;
        };
        let changed: bool = !before(entry.ctime(), entry.ctime_nsec(), moment);
        if path == inside {
            if changed {
                return false;
            }
            continue;
        }
        if changed && !proved {
            return false;
        }
    }
    // The walk never met the worktree, so the path does not lie inside it.
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "an_ignored_file_unchanged_since_a_second_tests.rs"]
mod tests;
