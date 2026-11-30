//! What:
//! Whether the absence of a path may be a file system that is not mounted, and never a path that is gone.
//! Why:
//! An unmounted file system leaves its mount point as an ordinary directory,
//! and every path below it answers `NotFound`,
//! so a workspace a ledger names,
//! a source a dependency file lists,
//! and a registered checkout on that file system all read as confirmed gone
//! and their trees went at the seven-day bar while the nightly their lock pins was retired
//! (Medium 2 of the second-pass read of `0.1.5-alpha.25`).
//! The rule a pass can keep is a rule about what it can tell apart:
//! a path whose nearest existing folder is an empty directory is not confirmed gone,
//! because a file system that is not mounted there answers exactly as a deleted path does;
//! a path whose folder is one of a file system that is mounted now is gone,
//! because nothing is missing at that mount point;
//! and a path whose folder holds anything at all is gone,
//! because the file system that holds that folder is mounted.
//! It is written in a file of its own,
//! with the two files it reads in `src/lean_mounts/declared_and_mounted.rs`,
//! because `src/lean_identity.rs` has no code line left to hold it (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; declared: boolean };
//! export const absenceOf = (path: string): Absence
//! export const confirmedGone = (path: string): boolean
//! ```

/// What:
/// `use std::sync::OnceLock;` imports the cell the mount table of one process is read into once.
/// Why:
/// The table cannot change under a process,
/// and every tree of a pass asks about it,
/// so it is read once rather than once per question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let table: MountTable | undefined
/// ```
use std::sync::OnceLock;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types a mount point and a missing path are.
/// Why:
/// Both the question and the answer name a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

/// The reading of the two files that say what is mounted and what is declared.
mod absence;
/// The file systems that are declared and those that are mounted.
mod declared_and_mounted;
/// Imports the three answers a path's absence has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Absence } from './lean_mounts/absence.ts'
/// ```
pub use self::absence::Absence;
/// Imports the two questions about the folder above a missing path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsNothing, nearestExistingDirectory } from './lean_mounts/absence.ts'
/// ```
use self::absence::{
    holds_nothing,
    nearest_existing_directory,
};
/// Imports the two answers those files give,
/// and re-exports what a caller outside this module hands in.
/// Why:
/// A table built from two readings is the one thing a test constructs,
/// so the kind of a reading is part of this module's own surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type DeclaredMounts = { kind: 'names'; names: string[] } | { kind: 'not-read'; why: string };
/// ```
pub use self::declared_and_mounted::DeclaredMounts;
/// Imports the reading of each of the two files.
/// Why:
/// `MountTable::real` is the one caller,
/// and the tests read the same two files through the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { declaredMounts, mountedMountPoints } from './declared_and_mounted.ts'
/// ```
use self::declared_and_mounted::{
    declared_mounts,
    mounted_mount_points,
};
/// Imports the answer the operating system gives about a path,
/// which is where every question here starts.
use crate::lean_identity::missing;

/// What:
/// `pub struct MountTable` is the file systems this process sees mounted,
/// and what a register says is declared there,
/// read once.
/// Why:
/// The two files are the only evidence a pass has about whether something is missing above a path,
/// and they are read together because one question needs both:
/// the table says a folder is a mount point now,
/// and the register says a folder was meant to be one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountTable = { mounted: Set<string>; declared: DeclaredMounts };
/// ```
#[derive(Clone, Debug)]
pub struct MountTable {
    /// The mount points of every file system mounted in this process's namespace,
    /// as the mount table spells them,
    /// or the reason the table could not be read.
    mounted: DeclaredMounts,
    /// The mount points a register declares,
    /// or the reason it could not be read.
    declared: DeclaredMounts,
}

/// What:
/// `impl MountTable` reads the two files and answers the one question a pass asks of them.
/// Why:
/// The reading and the rule are here,
/// so a test can hand in the answers a host without a writable `/etc/fstab` or a mount namespace cannot build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const real = (): MountTable => ({ mounted: new Set(readMounted(readFile('/proc/self/mountinfo')) ), declared: readDeclared(readFile('/etc/fstab')) });
/// ```
impl MountTable {
    /// What:
    /// `pub fn real() -> MountTable` reads this process's mount table and the register at `/etc/fstab`.
    /// Why:
    /// The mount table is the one file that says what is mounted,
    /// and it never says what is missing;
    /// `/etc/fstab` is the register a boot on this kind of machine reads,
    /// and a mount point it names and the table does not is a file system that is not mounted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const real = (): MountTable => ...;
    /// ```
    pub fn real() -> MountTable {
        return MountTable::from_parts(
            match std::fs::read_to_string(MOUNT_TABLE) {
                Ok(text) => mounted_mount_points(&text),
                Err(error) => DeclaredMounts::NotRead(format!("{MOUNT_TABLE}: {error}")),
            },
            match std::fs::read_to_string(REGISTER) {
                Ok(text) => declared_mounts(&text),
                Err(error) => DeclaredMounts::NotRead(format!("{REGISTER}: {error}")),
            },
        );
    }

    /// What:
    /// `pub fn from_parts(mounted: DeclaredMounts, declared: DeclaredMounts) -> MountTable` is the table two readings give.
    /// Why:
    /// It is the one constructor a test uses,
    /// so a host without a writable register and a mount namespace of its own can build every state of this rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fromParts = (mounted: DeclaredMounts, declared: DeclaredMounts): MountTable => ({ mounted: new Set(mounted.names ?? []), declared });
    /// ```
    pub fn from_parts(
        mounted: DeclaredMounts,
        declared: DeclaredMounts,
    ) -> MountTable {
        return MountTable {
            mounted,
            declared,
        };
    }

    /// What:
    /// `pub fn unread_reason(&self) -> Option<&str>` is why no mount is read as confirmed gone on a path whose folder is empty,
    /// when a file the answer rests on could not be read.
    /// Why:
    /// A register that could not be read is a silence,
    /// and a silence reads as though the pass had looked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const unreadReason = (t: MountTable): string | undefined => [t.mountedReading, t.declared].find((r) => r.kind === 'not-read')?.why;
    /// ```
    pub fn unread_reason(&self) -> Option<&str> {
        for reading in [
            &self.mounted,
            &self.declared,
        ] {
            if let DeclaredMounts::NotRead(why) = reading {
                return Some(why);
            }
        }
        return None;
    }

    /// What:
    /// `pub fn absence_of(&self, path: &Path) -> Absence` is this table's answer about one path.
    /// Why:
    /// The rule is one rule with three answers,
    /// and every caller that removes reads this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const absenceOf = (t: MountTable, path: string): Absence => { if (!missing(path)) return present; const folder = nearestExistingDirectory(path); if (folder === undefined) return gone; if (!holdsNothing(folder)) return gone; if (t.mounted.has(folder)) return gone; return maybeNotMounted(folder, t.declaredHas(folder)); };
    /// ```
    pub fn absence_of(
        &self,
        path: &Path,
    ) -> Absence {
        if !missing(path) {
            return Absence::Present;
        }
        // What: `nearest_existing_directory(path)` is the deepest folder above the path that is there, which is the folder a file
        // system that is not mounted would have to be mounted at.
        // Why: everything below such a mount point answers `NotFound`, and the mount point itself is an ordinary directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = nearestExistingDirectory(path); if (folder === undefined) return { kind: 'gone' };
        // ```
        let Some(folder) = nearest_existing_directory(path) else {
            return Absence::Gone;
        };
        if !holds_nothing(&folder) {
            return Absence::Gone;
        }
        // What: a folder that is a mount point of a file system mounted now is a file system that is there, so an absence below it
        // is an absence.
        // Why: a file system that is mounted and empty answers the same as one that is not mounted, and only the table tells the
        // two apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (t.mounted.kind === 'names' && t.mounted.names.includes(folder)) return { kind: 'gone' };
        // ```
        if let DeclaredMounts::Names(names) = &self.mounted
            && names.contains(&folder)
        {
            return Absence::Gone;
        }
        return Absence::MaybeNotMounted {
            declared: match &self.declared {
                DeclaredMounts::Names(names) => names.contains(&folder),
                DeclaredMounts::NotRead(_) => false,
            },
            folder,
        };
    }
}

/// The file that lists every file system mounted in this process's namespace.
const MOUNT_TABLE: &str = "/proc/self/mountinfo";
/// The register a machine of this kind mounts what it boots from,
/// and a mount point it names that the table does not is a file system that is not mounted.
const REGISTER: &str = "/etc/fstab";

/// What:
/// `static TABLE: OnceLock<MountTable>` is the one table this process reads.
/// Why:
/// A mount table cannot change while a process asks about trees,
/// and a pass asks about thousands of paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let table: MountTable | undefined
/// ```
static TABLE: OnceLock<MountTable> = OnceLock::new();

/// What:
/// `pub fn table() -> &'static MountTable` is the mount table every absence in this process is read with.
/// Why:
/// Reading `/proc/self/mountinfo` and `/etc/fstab` once is the difference between a pass that stays cheap and one that does not,
/// and one place holds the reading so no caller reads its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = (): MountTable => (table ??= real());
/// ```
pub fn table() -> &'static MountTable {
    return TABLE.get_or_init(MountTable::real);
}

/// What:
/// `pub fn absence_of(path: &Path) -> Absence` is this process's answer about one path.
/// Why:
/// It is the reading a pass asks of the file system around a path,
/// and it is named for what it answers rather than for what it reads,
/// so a caller reads as "may this be removed".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absenceOf = (path: string): Absence => table().absenceOf(path);
/// ```
pub fn absence_of(path: &Path) -> Absence {
    return table().absence_of(path);
}

/// What:
/// `pub fn confirmed_gone(path: &Path) -> bool` says whether a path's absence is one a removal may rest on.
/// Why:
/// Most callers ask only this,
/// and the two answers that are not absence both keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const confirmedGone = (path: string): boolean => absenceOf(path).kind === 'gone';
/// ```
pub fn confirmed_gone(path: &Path) -> bool {
    return matches!(
        absence_of(path),
        Absence::Gone
    );
}

/// What:
/// `pub fn install(found: MountTable)` makes `found` the table this process reads,
/// for a test that builds a state a host cannot.
/// Why:
/// A test cannot write `/etc/fstab` and cannot mount anything,
/// and this crate already hands a control its own answer through `crate::failpoints`:
/// the tests run one per process under nextest,
/// so one table per process is one table per test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const install = (found: MountTable): void => { if (!table().set(found)) throw new Error('the mount table of this process is already read'); };
/// ```
#[cfg(test)]
pub fn install(found: MountTable) {
    assert!(
        TABLE.set(found).is_ok(),
        "the mount table of this process is already read, and a test cannot replace it"
    );
}

/// The tests of the rule and of the two files it reads.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_mounts_tests.rs"]
mod lean_mounts_tests;
