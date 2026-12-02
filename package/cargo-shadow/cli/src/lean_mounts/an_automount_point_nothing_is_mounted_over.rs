//! What:
//! The mount points of a mount table whose own line is an automount trigger
//! and over which no second line of the table is mounted.
//! Why:
//! A trigger is itself a mount,
//! so the kernel answers that its point is the root of a mount
//! whether or not anything is mounted over it,
//! and when the daemon that answers for the trigger is gone,
//! the kernel answers `ENOENT` to every lookup below the point
//! while the table still names it (`fs/autofs/waitq.c`,
//! its catatonic mode).
//! An absence below such a point therefore reads exactly as one below a bare mount point does,
//! and a pass that read it as a workspace that is gone removed the tree
//! (L-1 of the second-pass read of `0.1.5-alpha.32`,
//! issue 6892).
//! The table tells that state from a trigger that did mount something
//! in the two fields the reader of its lines already keeps the neighbours of:
//! the mount point itself,
//! which a file system mounted over the trigger names a second time
//! (`proc_pid_mountinfo(5)`,
//! field (2):
//! a mount stacked on another has the one below it as its parent),
//! and the file system's type,
//! which is `autofs` for a trigger and is the field after the separator
//! (`proc_pid_mountinfo(5)`,
//! field (9)).
//! The type of no other file system is read here,
//! because no other type is a mount whose daemon answers for the folders below it.
//! It sits in a file of its own because `src/lean_mounts/a_reading_prepared_for_the_match.rs` holds the reading this is one answer of,
//! and `src/lean_mounts/absence.rs` has no code line left for it (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type AutomountPointsNothingIsMountedOver = { byPoint: Set<string> }
//! export const none = (): AutomountPointsNothingIsMountedOver => ({ byPoint: new Set() })
//! export const of = (lines: MountLine[]): AutomountPointsNothingIsMountedOver => ({ byPoint: new Set(lines.filter((l) => l.fileSystem === 'autofs' && lines.filter((o) => o.point === l.point).length === 1).map((l) => l.point)) })
//! export const names = (s: AutomountPointsNothingIsMountedOver, point: string): boolean => s.byPoint.has(point)
//! ```

/// What:
/// `use super::where_a_bind_mount_leads::MountLine;` imports one line of the mount table,
/// with its mount point and the type of the file system it is a mount of.
/// Why:
/// The two fields this file is the whole of are the two fields of that reader's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountLine } from './where_a_bind_mount_leads.ts'
/// ```
use super::where_a_bind_mount_leads::MountLine;
/// What:
/// `use std::collections::{HashMap, HashSet};` imports the hash table that counts the lines naming one mount point and the set that
/// answers one mount point's question.
/// Why:
/// The questions are asked of one folder at a time,
/// so both are lookups of a folder's bytes rather than walks over the table's lines,
/// and nothing iterates the set in an order that matters.
/// The siblings a reader might expect are `BTreeMap` and `BTreeSet`,
/// which keep their keys sorted and cost a comparison per level of every lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named: Map<string, number> = new Map()
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed path a mount point is asked about and the owned one the set keeps.
/// Why:
/// A lookup is asked about a folder a reading already holds,
/// and every answer outlives that question,
/// so the keys are owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `const AUTOMOUNT_FILE_SYSTEM: &str` is the type the kernel writes for the trigger of an automount point.
/// Why:
/// It is the one word this file matches a line's type against,
/// and `proc_pid_mountinfo(5)` names the field it stands in,
/// so a reader can check the word against the kernel's own table rather than against a list of types here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUTOMOUNT_FILE_SYSTEM = 'autofs'
/// ```
const AUTOMOUNT_FILE_SYSTEM: &str = "autofs";

/// What:
/// `pub(super) struct AutomountPointsNothingIsMountedOver` is the mount points of a table whose own line is an automount trigger and over
/// which no second line of the table is mounted.
/// Why:
/// A point in this set is a folder the kernel calls the root of a mount,
/// and the folders below it are ones its daemon answers for rather than folders of a file system that is mounted,
/// so an absence below one is no evidence that a workspace was deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AutomountPointsNothingIsMountedOver = { byPoint: Set<string> }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AutomountPointsNothingIsMountedOver {
    /// One entry per mount point of a trigger that no second line of the table names.
    by_point: HashSet<PathBuf>,
}

/// What:
/// `impl AutomountPointsNothingIsMountedOver` builds the set from one reading of the table and answers one folder's question.
/// Why:
/// The set is built once when the table is read and asked once for each absence a pass answers after the kernel says a file system is
/// mounted at the folder,
/// so building it there costs one walk of the lines rather than one per question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (s: AutomountPointsNothingIsMountedOver, point: string): boolean => s.byPoint.has(point)
/// ```
impl AutomountPointsNothingIsMountedOver {
    /// What:
    /// `pub(super) fn none() -> AutomountPointsNothingIsMountedOver` is the answer for a reading that is no mount table's lines:
    /// no folder of it is an automount point.
    /// Why:
    /// The register of mounts and this tool's own record name folders and never a line of the table,
    /// so neither of them can say that a folder is a trigger.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const none = (): AutomountPointsNothingIsMountedOver => ({ byPoint: new Set() })
    /// ```
    pub(super) fn none() -> AutomountPointsNothingIsMountedOver {
        // What: the empty set is the answer that no folder of this reading is a trigger with nothing mounted over it.
        // Why: every lookup of it then answers no, which is the reading of a file that is no mount table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { byPoint: new Set() }
        // ```
        return AutomountPointsNothingIsMountedOver {
            by_point: HashSet::new(),
        };
    }

    /// What:
    /// `pub(super) fn of(lines: &[MountLine]) -> AutomountPointsNothingIsMountedOver` is every point of a trigger line that no other line
    /// of the table names.
    /// Why:
    /// One walk of the lines counts how many of them name each point,
    /// and a trigger whose point is named once is a trigger nothing is mounted over,
    /// while a trigger a file system was mounted over has that file system's line at the same point as well.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const of = (lines: MountLine[]): AutomountPointsNothingIsMountedOver => { const named = new Map(); for (const line of lines) named.set(line.point, (named.get(line.point) ?? 0) + 1); return { byPoint: new Set(lines.filter((l) => l.fileSystem === 'autofs' && named.get(l.point) === 1).map((l) => l.point)) }; };
    /// ```
    pub(super) fn of(lines: &[MountLine]) -> AutomountPointsNothingIsMountedOver {
        // What: `named` is how many lines of the table name each mount point, which is the question whether something is mounted over a
        // trigger.
        // Why: a stacked mount's line and the line of the mount it was stacked on carry the same mount point,
        // so a point named once is a point nothing is mounted over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named: Map<string, number> = new Map()
        // ```
        let mut named: HashMap<&Path, usize> = HashMap::new();
        for line in lines {
            // What: `count` is this point's entry, made by the first line that names it.
            // Why: the answer is a count per point, and a point two lines name is one a file system is mounted over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const count = named.get(line.point) ?? 0
            // ```
            let count: &mut usize = named.entry(line.point.as_path()).or_default();
            *count += 1;
        }
        // What: `by_point` is the point of every trigger line the counter shows one line for.
        // Why: it is the whole of this file's answer, and a trigger line whose point the table names twice is a trigger that did mount
        // something, whose folders are a live file system's folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byPoint: Set<string> = new Set(lines.filter((l) => l.fileSystem === AUTOMOUNT_FILE_SYSTEM && named.get(l.point) === 1).map((l) => l.point))
        // ```
        let by_point: HashSet<PathBuf> = lines
            .iter()
            .filter(|line| {
                return line.file_system == AUTOMOUNT_FILE_SYSTEM;
            })
            .filter(|line| {
                let count: Option<usize> = named.get(line.point.as_path()).copied();
                return count == Some(1);
            })
            .map(|line| {
                return line.point.clone();
            })
            .collect();
        return AutomountPointsNothingIsMountedOver {
            by_point,
        };
    }

    /// What:
    /// `pub(super) fn names(&self, point: &Path) -> bool` says whether this point is a trigger with nothing mounted over it.
    /// Why:
    /// It is the one question the rule asks,
    /// and a lookup of a point's bytes is what a pass can afford for each absence it answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const names = (s: AutomountPointsNothingIsMountedOver, point: string): boolean => s.byPoint.has(point)
    /// ```
    pub(super) fn names(
        &self,
        point: &Path,
    ) -> bool {
        return self.by_point.contains(point);
    }
}
