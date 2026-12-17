//! What:
//!  The words and size bounds the toolchain repair reads,
//!  starts and prints with:
//!  the launcher directory and the record beside each launcher,
//!  the lock file's name and the program's name,
//!  the keys that name a lock and a program in a record,
//!  the directory a worktree keeps its own link to the program in,
//!  the variable that names the worktree's root,
//!  the prefix an install's summary line starts with,
//!  the tag every line of this module's diagnostic log carries,
//!  the two byte bounds a lock and a record are read at,
//!  and the slots a control stands a concurrent writer or a kill in.
//! Why:
//!  `package_repair_toolchain.rs` would otherwise pass the file-size limit,
//!  and every other file of this module reads these names,
//!  so they live in the one file the rest may use without any file using it back.
//!  One program owns this repair's lock,
//!  and one name is that program's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const CHROMAPM_LOCK_FILE = 'chromapm.lock.json';
//! export const CHROMAPM_PROGRAM = 'chromapm';
//! ```

/// The bytes of one file of the launcher directory this repair reads,
///  past which the file at that name is no lock or record it can read.
/// Why:
///  Measured on this repository on 2026-11-13:
///  its lock is 63,625 bytes,
///  so this bound is sixteen times it,
///  and every path the kernel accepts is at most 4,096 bytes (`getconf PATH_MAX /`,
///  measured 2026-11-25),
///  so a record this release writes stays some hundred bytes.
///  The bound is written here rather than borrowed from the program's own file reader,
///  because a library the placement data lifts cannot name a file of the program
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  section "Verdict for each library").
///  A file past it is refused rather than read into memory,
///  and a refusal leaves the file alone,
///  which is what a lock or a record this release cannot read already gets.
const READING_BYTES_AT_MOST: u64 = 1 << 20;

/// The bytes of a toolchain lock (`chromapm.lock.json`) this repair reads,
///  past which the lock is no lock it can read.
///  Measured on this repository on 2026-11-13:
///  its lock is 63,625 bytes,
///  so this bound is sixteen times it,
/// and a lock that large would declare some three thousand tools.
///  A longer lock is refused rather than read,
/// and a refusal is the answer an unreadable lock already gets:
/// every launcher record stays counted.
pub(super) const LONGEST_LOCK: u64 = READING_BYTES_AT_MOST;

/// The bytes of a launcher record this release reads,
/// past which the file at that name is no record it can read.
///  A record is one JSON object holding a tool's name,
/// its scope and two paths,
/// and every path the kernel accepts is at most 4,096 bytes (`getconf PATH_MAX /`,
/// measured 2026-11-25),
/// so a record this release writes stays some hundred bytes
/// and the longest one a kernel can hand a writer stays under ten kilobytes.
///  The bound is `READING_BYTES_AT_MOST`,
/// the one the lock is read at,
/// because the record is read the way the lock is;
/// a file past it is refused rather than read into memory,
/// and a refusal leaves the record alone,
/// which is what a record this release cannot read already gets.
pub const LONGEST_RECORD: u64 = READING_BYTES_AT_MOST;

/// Tag used for diagnostics from this module.
pub(super) const TAG: &str = "packageRepairToolchain";

// What a control writes inside the removal pass, taken out when it runs so it runs once, and absent in a release build;
// and a control's own kill at the one instruction a record is out of its place.
#[cfg(any(test, feature = "test-only-switches"))]
thread_local! {
    /// The writer a control stands in the classification-to-removal window with.
    pub static WHEN_THE_REMOVAL_BEGINS: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    /// Whether this thread's removal stops once a record is aside,
    /// which no release build can do.
    pub static KILLED_AFTER_THE_RECORD_IS_ASIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The replacement a control makes in the window between a record's name being looked at and its open,
    /// which no release build has.
    pub static WHEN_THE_RECORD_IS_OPENED: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

/// Where the toolchain program keeps the launchers and their records,
/// relative to a worktree.
pub(super) const LAUNCHERS: &str = ".cache/chromapm-launchers";

/// The older name of the launcher folder,
/// kept as a symbolic link to the new folder by a release that moves the names.
/// Why:
/// A worktree made from an older commit carries the older folder only,
/// and the repair still has to read its launcher records beside a new checkout.
pub const LEGACY_LAUNCHERS: &str = ".cache/toolchain-launchers";

/// The record that sits beside a launcher,
/// named after it.
pub(super) const RECORD_EXTENSION: &str = "launch";

/// The toolchain lock a checkout holds,
/// relative to a worktree,
/// which is the one lock this repair reads.
pub const CHROMAPM_LOCK_FILE: &str = "chromapm.lock.json";

/// The key of a launcher record that names the lock file.
pub(super) const LOCK_KEY: &str = "lockFile";

/// The key of a launcher record that names the installed program the launcher runs.
pub(super) const PROGRAM_KEY: &str = "real";

/// The program this repair installs a toolchain with,
/// whose own links and launchers it writes.
pub const CHROMAPM_PROGRAM: &str = "chromapm";

/// Where a worktree keeps its own link to the program,
/// relative to the worktree,
/// which is where a search path does not provide one.
pub(super) const TOOLCHAIN_BIN: &str = ".cache/chromapm-bin";

/// The older name of the exposure folder,
/// kept as a symbolic link to the new folder by a release that moves the names.
/// Why:
/// A worktree made from an older commit has no new folder until its own older chromapm writes one,
/// so the repair asks both names.
pub const LEGACY_TOOLCHAIN_BIN: &str = ".cache/toolchain-bin";

/// The prefix an install's summary line starts with,
/// such as `chromapm install: 3 installed, 62 unchanged, 0 failed`.
pub(super) const SUMMARY_PREFIX: &str = "chromapm install: ";

/// The variable that names the worktree whose toolchain a command acts on.
pub(super) const ROOT_VARIABLE: &str = "MONOCHROMATIC_WORKTREE_ROOT";

/// What:
///  The launcher folder a worktree has,
///  the new name when that folder stands and the older name otherwise.
/// Why:
///  A worktree made from an older commit has only the older folder,
///  and one already changed by the new release has the new folder with the older name as a link;
///  asking the new name first reads each record once under the name this release owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchersDirectory(destination: string): string | undefined {
///   const next = join(destination, '.cache/chromapm-launchers')
///   if (isDirectory(next)) return next
///   const old = join(destination, '.cache/toolchain-launchers')
///   return isDirectory(old) ? old : undefined
/// }
/// ```
pub(super) fn launchers_directory(destination: &std::path::Path) -> Option<std::path::PathBuf> {
    // What: `is_dir()` follows links, so an older name that is a link to the new folder counts as a folder,
    //  and the new name is asked first so one worktree's records are read once.
    // Why: the repair must read records in either layout.
    // In TS: `if (statSync(next).isDirectory()) return next`
    let next: std::path::PathBuf = destination.join(LAUNCHERS);
    if next.is_dir() {
        return Some(next);
    }
    let old: std::path::PathBuf = destination.join(LEGACY_LAUNCHERS);
    if old.is_dir() {
        return Some(old);
    }
    return None;
}

/// What:
///  Where a worktree keeps its own link to the toolchain program,
///  as a path relative to the worktree,
///  the new folder when it holds the link and the older folder otherwise.
/// Why:
///  A search path that provides no program leaves the worktree's own link,
///  and a worktree made from an older commit has it only under the older folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWorktreesLinkToTheProgram(destination: string): string | undefined {
///   for (const dir of ['.cache/chromapm-bin', '.cache/toolchain-bin']) {
///     const link = join(destination, dir, 'chromapm')
///     if (isFile(link)) return link
///   }
///   return undefined
/// }
/// ```
pub(super) fn the_worktrees_link_to_the_program(
    destination: &std::path::Path,
) -> Option<std::path::PathBuf> {
    // What: `is_file()` follows links, and each candidate is tried in the new layout's order.
    // Why: the link names a program either layout can expose.
    // In TS: `if (isFile(next)) return next; if (isFile(old)) return old; return undefined`
    let next: std::path::PathBuf = destination.join(TOOLCHAIN_BIN).join(CHROMAPM_PROGRAM);
    if next.is_file() {
        return Some(next);
    }
    let old: std::path::PathBuf = destination.join(LEGACY_TOOLCHAIN_BIN).join(CHROMAPM_PROGRAM);
    if old.is_file() {
        return Some(old);
    }
    return None;
}

/// What:
///  The worktree's own link to one toolchain program,
///  for a caller that resolves the program by name such as `cargo`.
/// Why:
///  The prewarm job asks for Cargo without owning either folder name,
///  so it asks this function instead of spelling a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function toolchainLinkFor(destination: string, program: string): string | undefined {
///   for (const dir of ['.cache/chromapm-bin', '.cache/toolchain-bin']) {
///     const link = join(destination, dir, program)
///     if (isFile(link)) return link
///   }
///   return undefined
/// }
/// ```
pub fn toolchain_link_for(
    destination: &std::path::Path,
    program: &str,
) -> Option<std::path::PathBuf> {
    // What: the two folder names are read only in this module, and the caller names the program.
    // Why: a caller outside the repair asks by program name and gets the path that exists.
    // In TS: `if (isFile(next)) return next; if (isFile(old)) return old; return undefined`
    let next: std::path::PathBuf = destination.join(TOOLCHAIN_BIN).join(program);
    if next.is_file() {
        return Some(next);
    }
    let old: std::path::PathBuf = destination.join(LEGACY_TOOLCHAIN_BIN).join(program);
    if old.is_file() {
        return Some(old);
    }
    return None;
}
