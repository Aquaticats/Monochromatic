//! When a remembered mount point is forgotten:
//! nothing on this computer can mount something there again.
//!
//! A pool,
//! a drive or a key that is only away keeps its mount points,
//! and so does every question that got no answer.
//! A removable drive that nothing declares and whose folder went with it is forgotten:
//! a nightly only its workspaces pin costs one download,
//! and the pass that next sees it mounted remembers it again,
//! while a list that never shrinks keeps every nightly.

/// What:
///     `BTreeMap` is a sorted `Map` and `BTreeSet` a sorted `Set` (the unordered siblings are `HashMap` and `HashSet`).
/// Why:
///     Sorted order puts a folder before everything below it,
///     so a kept mount point is known before the ones under it are judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map(), new Set(), with keys sorted before a walk.
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     Mount points are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `Spellings` answers whether a folder is one of a list of mount points,
///     also when a link spells it another way.
/// Why:
///     A register may name `/mnt/x` where the kernel names `/var/mnt/x`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Spellings } from './one-folder-in-two-spellings';
/// ```
use super::one_folder_in_two_spellings::Spellings;
/// The finder of the nearest folder that is there.
/// What:
///     `nearest_existing_directory` answers nothing when the way up meets a link that leads nowhere.
/// Why:
///     Under such a link "not there" is no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nearestExistingDirectory } from './the-nearest-entry-that-is-there';
/// ```
use super::the_nearest_entry_that_is_there::nearest_existing_directory;
/// What:
///     `Answer` is what the computer declares,
///     or why it could not say.
/// Why:
///     The rule reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from './what-the-computer-declares';
/// ```
use super::what_the_computer_declares::Answer;
/// What:
///     `MountLine` is one row of the mount table.
/// Why:
///     It says what is mounted and which file system it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MountLine } from './where-a-bind-mount-leads';
/// ```
use super::where_a_bind_mount_leads::MountLine;

/// What:
///     `struct Computer` holds the two questions as functions.
///     `&'a dyn Fn(..)` borrows any function of that shape for as long
///     as `'a`,
///     the lifetime of this value.
/// Why:
///     A test hands in functions that stand in for the computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Computer = { declared: () => Answer; mountedNow: (folder: string) => boolean };
/// ```
pub(super) struct Computer<'a> {
    /// What the register,
    /// the units and ZFS declare;
    /// asked only when a recorded mount point is not mounted.
    pub(super) declared: &'a dyn Fn() -> Answer,
    /// Whether a file system is mounted at this folder at this moment.
    pub(super) mounted_now: &'a dyn Fn(&Path) -> bool,
}

/// What:
///     `fn snapshot_of` answers `D` for `D/.zfs/snapshot/NAME`,
///     and nothing for any other path.
/// Why:
///     The kernel mounts a snapshot when somebody looks and takes it away again,
///     so its line protects nothing that the line of `D` does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotOf(point: string): string | undefined
/// ```
fn snapshot_of(point: &Path) -> Option<&Path> {
    // `?` returns nothing when there is no parent.
    let snapshots: &Path = point.parent()?;
    let control: &Path = snapshots.parent()?;
    // `ends_with` compares whole path pieces.
    if !snapshots.ends_with(".zfs/snapshot") {
        return None;
    }
    // The folder above `.zfs` is the dataset's mount point.
    return control.parent();
}

/// What:
///     `fn is_a_snapshot_folder` says whether this path is a snapshot's folder below a ZFS file system mounted now.
/// Why:
///     The mount table,
///     not the name alone,
///     says that `.zfs` there is ZFS's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isASnapshotFolder = (point, lines) => lines.some((l) => l.point === snapshotOf(point) && l.fileSystem === 'zfs');
/// ```
pub(super) fn is_a_snapshot_folder(
    point: &Path,
    lines: &[MountLine],
) -> bool {
    // `let Some(..) else` takes the dataset's folder, or answers no when the path has not that shape.
    let Some(dataset) = snapshot_of(point) else {
        return false;
    };
    for line in lines {
        if line.point == dataset && line.file_system == "zfs" {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn the_table_names` says whether a row of the mount table is for this folder.
/// Why:
///     A folder the table names is mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTableNames = (point, lines) => lines.some((line) => line.point === point);
/// ```
pub(super) fn the_table_names(
    point: &Path,
    lines: &[MountLine],
) -> bool {
    // `&[MountLine]` borrows the rows, and the loop looks at each.
    for line in lines {
        if line.point == point {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn pool_mounted_at` names the ZFS pool of the file system mounted at this folder,
///     if it is a ZFS one.
///     `Option<String>` is a name or nothing.
/// Why:
///     The record keeps it,
///     so that the line is kept while the pool is not imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function poolMountedAt(point: string, lines: MountLine[]): string | undefined
/// ```
pub(super) fn pool_mounted_at(
    point: &Path,
    lines: &[MountLine],
) -> Option<String> {
    // `rev()` walks the rows from the last, which is the mount on top.
    for line in lines.iter().rev() {
        if line.point != point {
            continue;
        }
        if line.file_system != "zfs" {
            return None;
        }
        // The source of a ZFS mount is the dataset, and its pool is the name up to the first `/`. `map` copies it.
        return line.source.split('/').next().map(str::to_owned);
    }
    // `None` is "no row for this folder".
    return None;
}

/// What:
///     `enum Verdict` is one of two cases,
///     each carrying its reason.
///     `&'static str` is a text written in the program.
/// Why:
///     Every forgotten and every kept mount point can be said with why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Verdict = { keep: string } | { forget: string };
/// ```
enum Verdict {
    /// Something can still be mounted there,
    /// or nobody could say.
    Keep(
        /// Why,
        /// in words that end a sentence about the mount point.
        &'static str,
    ),
    /// Nothing on this computer can mount something there again.
    Forget(
        /// Why,
        /// in words that end a sentence about the mount point.
        &'static str,
    ),
}

/// What:
///     `fn of_the_folder` judges what is at the path itself,
///     without following a link.
/// Why:
///     An empty folder may be waiting for a manual mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ofTheFolder(point: string): Verdict
/// ```
fn of_the_folder(point: &Path) -> Verdict {
    // What: `symlink_metadata` is TypeScript's `lstatSync`, and `match` picks a branch by its answer.
    // Why: only "not found" says that nothing is there; another failure is no answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { found = lstatSync(point) } catch (e) { return e.code === 'ENOENT' ? forget : keep }
    // ```
    let found: std::fs::Metadata = match std::fs::symlink_metadata(point) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Verdict::Forget("nothing declares a mount there and the folder is gone");
        }
        Err(_) => return Verdict::Keep("the folder could not be looked at"),
    };
    if found.is_symlink() {
        return Verdict::Keep("a symbolic link is there");
    }
    if !found.is_dir() {
        return Verdict::Forget("nothing declares a mount there and a file is there");
    }
    // `read_dir` lists a folder; `next()` asks for its first entry only.
    let Ok(mut entries) = std::fs::read_dir(point) else {
        return Verdict::Keep("the folder could not be listed");
    };
    if entries.next().is_none() {
        return Verdict::Keep("an empty folder is there, which may wait for a mount");
    }
    return Verdict::Forget("nothing declares a mount there and the folder holds files of its own");
}

/// What:
///     `fn judge` decides one recorded mount point that is not mounted.
///     `kept` holds the ones above it that are kept,
///     `recorded_pool` the pool the record names for it.
/// Why:
///     A mount above that is away makes "not there" no answer at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judge(point, answer, declared, kept, recordedPool, computer): Verdict
/// ```
fn judge(
    point: &Path,
    pools: &BTreeSet<String>,
    declared: &Spellings,
    kept: &BTreeSet<PathBuf>,
    recorded_pool: Option<&String>,
    computer: &Computer<'_>,
) -> Verdict {
    // `if let Some(pool)` looks at the recorded name only when there is one.
    if let Some(pool) = recorded_pool
        && !pools.contains(pool)
    {
        return Verdict::Keep("its ZFS pool is not imported");
    }
    // `ancestors()` walks the path itself and every folder above it.
    for above in point.ancestors() {
        // `named_point` answers the declared spelling, or nothing.
        if declared.named_point(above).is_some() {
            if above == point {
                return Verdict::Keep("a mount there is declared");
            }
            // `(computer.mounted_now)(above)` calls the function held in the field.
            if !(computer.mounted_now)(above) {
                return Verdict::Keep("a declared mount above it is not mounted");
            }
        }
        if above != point && kept.contains(above) {
            return Verdict::Keep("a mount point above it is kept and not mounted");
        }
    }
    // `is_none()` is true when the walk up met a link that leads nowhere or could not look.
    if nearest_existing_directory(point).is_none() {
        return Verdict::Keep("the way to it leads nowhere");
    }
    return of_the_folder(point);
}

/// What:
///     `fn ask` puts the question and prepares its folders for the lookup.
///     `(A, B)` is a pair,
///     TypeScript's `[A, B]`.
/// Why:
///     One question serves every mount point of a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(computer: Computer): [Answer, Spellings]
/// ```
fn ask(computer: &Computer<'_>) -> (Answer, Spellings) {
    // Calls the function held in the field.
    let answer: Answer = (computer.declared)();
    // `match` takes the folders of an answer, and none when there is no answer.
    let declared: Spellings = match &answer {
        Ok(found) => Spellings::of(&found.folders),
        Err(_) => Spellings::of(&[]),
    };
    return (answer, declared);
}

/// What:
///     `fn forget_what_nothing_can_mount` takes out of `points` every mount point that is gone for good,
///     writes what it did into `notes`,
///     and answers those points as a sorted set (`BTreeSet`).
///     `&mut` lends a value to be changed;
///     `dry_run` leaves `points` whole and still answers the set.
/// Why:
///     The record is what keeps a missing path from being read as gone,
///     and a line that can never be true again keeps every nightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetWhatNothingCanMount(points, pools, lines, computer, dryRun, notes): Set<string>
/// ```
pub(super) fn forget_what_nothing_can_mount(
    points: &mut BTreeSet<PathBuf>,
    pools: &BTreeMap<PathBuf, String>,
    lines: &[MountLine],
    computer: &Computer<'_>,
    dry_run: bool,
    notes: &mut Vec<String>,
) -> BTreeSet<PathBuf> {
    // The mount points that are kept although nothing is mounted at them.
    let mut kept: BTreeSet<PathBuf> = BTreeSet::new();
    // How many were kept for each reason.
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    let mut forgotten: Vec<(PathBuf, &'static str)> = Vec::new();
    // `Option` around the answer: nothing until the first mount point needs it, so a pass with none asks nothing.
    let mut answered: Option<(Answer, Spellings)> = None;
    // `points.iter()` walks the sorted set, so a folder comes before what is below it.
    for point in points.iter() {
        if is_a_snapshot_folder(point, lines) {
            forgotten.push((
                point.clone(),
                "the kernel mounts a snapshot folder when somebody looks",
            ));
            continue;
        }
        if the_table_names(point, lines) || (computer.mounted_now)(point) {
            continue;
        }
        // Asks the first time only.
        if answered.is_none() {
            answered = Some(ask(computer));
        }
        // `let Some(..) = &mut answered else` lends what was just filled in.
        let Some((answer, declared)) = &mut answered else {
            continue;
        };
        let verdict: Verdict = match answer {
            Ok(found) => judge(
                point,
                &found.pools,
                declared,
                &kept,
                pools.get(point),
                computer,
            ),
            Err(_) => Verdict::Keep("a question about what can be mounted got no answer"),
        };
        match verdict {
            Verdict::Keep(why) => {
                kept.insert(point.clone());
                // `entry(..).or_default()` is TypeScript's `map.get(k) ?? 0`, lent so it can be raised.
                *reasons.entry(why.to_owned()).or_default() += 1;
            }
            Verdict::Forget(why) => forgotten.push((point.clone(), why)),
        }
    }
    // `if let Some((Err(why), _))` runs only when a question was asked and got no answer.
    if let Some((Err(why), _)) = &answered {
        notes.push(format!(
            "mount record: {why}, so every mount point that is not mounted is kept"
        ));
    }
    for (why, count) in &reasons {
        notes.push(format!(
            "mount record: kept {count} mount points that are not mounted: {why}"
        ));
    }
    let mut gone: BTreeSet<PathBuf> = BTreeSet::new();
    for (point, why) in forgotten {
        if dry_run {
            notes.push(format!(
                "mount record: would forget {point:?} on a real pass: {why}; this dry run judges as if it were forgotten"
            ));
        } else {
            // `remove` takes the line out of the set the record is written from.
            points.remove(&point);
            notes.push(format!("mount record: forgot {point:?}: {why}"));
        }
        gone.insert(point);
    }
    // The tail `gone` is the answer.
    return gone;
}

/// Includes the controls of the rule.
/// What:
///     `#[cfg(test)]` compiles the module only for tests,
/// and `#[path]` names its file.
/// Why:
///     Each case of forgetting and keeping has a control beside the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // forgetting-a-mount-point.test.ts
/// ```
#[cfg(test)]
#[path = "forgetting_a_mount_point_tests.rs"]
mod forgetting_a_mount_point_tests;
