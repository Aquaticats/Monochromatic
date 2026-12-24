//! What:
//!     Picks,
//!     from a list of mounted volumes,
//!     the one that holds a path.
//! Why:
//!     A file belongs to the mount on top at its folder,
//!     which is not always the one with the longest mount point:
//!     mounting over a folder hides whatever was mounted below it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function volumeHolding(volumes: MountedVolume[], path: string): MountedVolume | undefined
//! ```

/// The record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedVolume, type SystemDetails } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::{
    MountedVolume,
    SystemDetails,
};
/// What:
///     `HashSet` is a `Set`.
/// Why:
///     Asking once per step whether a parent is in the list must not walk the list each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `Set` is built in.
/// ```
use std::collections::HashSet;
/// What:
///     `Path` is a borrowed path.
///     Its `starts_with` compares whole folder names,
///     not letters.
/// Why:
///     `/mnt/disk` must not hold `/mnt/diskette`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::Path;

/// How many folder names a mount point has.
/// `components` hands them out one by one and `count` counts them.
fn depth(volume: &MountedVolume) -> usize {
    return volume.mount_point.components().count();
}

/// The longest mount point above the path;
/// of two at the same place,
/// the one listed later.
/// `&'volumes` says the answer is borrowed from the list and lives as long as it does.
fn longest<'volumes>(
    volumes: &'volumes [MountedVolume],
    path: &Path,
) -> Option<&'volumes MountedVolume> {
    // `Option` is a value or nothing; `None` is nothing found yet.
    let mut best: Option<&MountedVolume> = None;
    for volume in volumes {
        if !path.starts_with(&volume.mount_point) {
            continue;
        }
        // `match` compares with what is held so far, when something is.
        let deeper: bool = match best {
            Some(found) => depth(volume) >= depth(found),
            None => true,
        };
        if deeper {
            // `Some(...)` marks a value as present.
            best = Some(volume);
        }
    }
    return best;
}

/// The mount and parent numbers,
/// which only a Linux record has.
fn numbers(volume: &MountedVolume) -> Option<(u64, u64)> {
    // `match` takes the Linux variant apart; the two others have no such numbers.
    match &volume.details {
        SystemDetails::Linux(linux) => return Some((linux.mount_id, linux.parent_id)),
        SystemDetails::Macos(_) | SystemDetails::Windows(_) => return None,
    }
}

/// The number of a mount itself,
/// which only a Linux record has.
fn own_number(volume: &MountedVolume) -> Option<u64> {
    // `?` returns "nothing" at once; `.0` is the first of the pair.
    return Some(numbers(volume)?.0);
}

/// Whether a mount stands in the mount `above`,
/// or,
/// with no `above`,
/// in a mount the list does not have (the top of the tree).
/// `listed` holds the numbers of all mounts of the list.
fn stands_in(
    volume: &MountedVolume,
    above: Option<u64>,
    listed: &HashSet<u64>,
) -> bool {
    // `let ... else` takes the pair out of `Some` or leaves the function.
    let Some((own, parent)) = numbers(volume) else {
        return false;
    };
    // A mount that names itself as its parent is the top, not something that stands in itself.
    match above {
        Some(number) => return parent == number && own != number,
        None => return !listed.contains(&parent) || parent == own,
    }
}

/// What:
///     Walks the tree of Linux mounts the way the kernel walks a path:
///     from the top,
///     into the mount met first on the way down (the shortest mount point),
///     then on among the mounts standing in that one.
/// Why:
///     A mount made over a folder is met before anything that was mounted deeper under it,
///     and a mount made over another at the same place stands in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onTop(volumes: MountedVolume[], path: string): MountedVolume | undefined
/// ```
fn on_top<'volumes>(
    volumes: &'volumes [MountedVolume],
    path: &Path,
) -> Option<&'volumes MountedVolume> {
    let mut listed: HashSet<u64> = HashSet::new();
    for volume in volumes {
        // `if let Some((own, _))` runs for a record with numbers; `_` skips the parent's.
        if let Some((own, _)) = numbers(volume) {
            listed.insert(own);
        }
    }
    let mut reached: Option<&MountedVolume> = None;
    // Each step goes one mount further down, so there are no more steps than mounts.
    // `0..n` counts; `_` says the number itself is not used.
    for _ in 0..volumes.len() {
        // `and_then` asks only when a mount was reached; nothing stays nothing.
        let above: Option<u64> = reached.and_then(own_number);
        let mut next: Option<&MountedVolume> = None;
        for volume in volumes {
            if !path.starts_with(&volume.mount_point) || !stands_in(volume, above, &listed) {
                continue;
            }
            let shallower: bool = match next {
                Some(found) => depth(volume) <= depth(found),
                None => true,
            };
            if shallower {
                next = Some(volume);
            }
        }
        if next.is_none() {
            break;
        }
        reached = next;
    }
    return reached;
}

/// What:
///     The mounted volume that holds `path`,
///     or nothing when no mount point is above it.
///     `path` must be absolute and free of links,
///     as `std::fs::canonicalize` gives it;
///     on Windows without the `\\?\` in front.
///     Nothing on any drive is opened.
/// Why:
///     Several programs ask which drive a folder is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function volumeHolding(volumes: MountedVolume[], path: string): MountedVolume | undefined
/// ```
pub fn volume_holding<'volumes>(
    volumes: &'volumes [MountedVolume],
    path: &Path,
) -> Option<&'volumes MountedVolume> {
    // Linux says which mount stands in which; macOS and Windows list mounts without that.
    for volume in volumes {
        if numbers(volume).is_some() {
            return on_top(volumes, path);
        }
    }
    return longest(volumes, path);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "the_volume_holding_a_path_tests.rs"]
mod tests;
