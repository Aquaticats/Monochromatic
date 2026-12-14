//! What:
//!  The words and size bounds the toolchain repair reads,
//!  starts and prints with:
//!  the launcher directory and the record beside each launcher,
//!  the two lock file names and the two program names,
//!  the key that names a lock in a record,
//!  the directory a worktree keeps its own link to the program in,
//!  the variable that names the worktree's root,
//!  both prefixes an install's summary line starts with,
//!  the tag every line of this module's diagnostic log carries,
//!  the two byte bounds a lock and a record are read at,
//!  and the slots a control stands a concurrent writer or a kill in.
//! Why:
//!  `package_repair_toolchain.rs` would otherwise pass the file-size limit,
//!  and every other file of this module reads these names,
//!  so they live in the one file the rest may use without any file using it back.
//!  A checkout keeps one of two layouts,
//!  and neither name is the worktree's own by itself:
//!  which one a worktree holds,
//!  and so which program installs from it,
//!  is asked of the worktree in `package_repair_toolchain_layout.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const CHROMAPM_LOCK_FILE = 'chromapm.lock.json';
//! export const EARLIER_LOCK_FILE = 'toolchain.lock.json';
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

/// The bytes of a toolchain lock (`chromapm.lock.json`,
/// or `toolchain.lock.json` in a checkout older than the rename)
/// this repair reads,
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
pub(super) const LAUNCHERS: &str = ".cache/toolchain-launchers";

/// The record that sits beside a launcher,
/// named after it.
pub(super) const RECORD_EXTENSION: &str = "launch";

/// The toolchain lock a checkout of this release holds,
/// relative to a worktree.
pub const CHROMAPM_LOCK_FILE: &str = "chromapm.lock.json";

/// The toolchain lock a checkout older than the rename holds,
/// relative to a worktree.
pub const EARLIER_LOCK_FILE: &str = "toolchain.lock.json";

/// Both lock names,
/// this release's first,
/// which is the order a worktree is asked about them in and the order they are named in.
pub(super) const LOCK_FILES: &[&str] = &[CHROMAPM_LOCK_FILE, EARLIER_LOCK_FILE];

/// The key of a launcher record that names the lock file.
pub(super) const LOCK_KEY: &str = "lockFile";

/// The program this release installs a toolchain with,
/// whose own links and launchers it writes.
pub const CHROMAPM_PROGRAM: &str = "chromapm";

/// The program a checkout older than the rename installs a toolchain with.
pub const EARLIER_PROGRAM: &str = "mpm-shadow";

/// Where a worktree keeps its own link to each program,
/// relative to the worktree,
/// which is where a search path does not provide one.
pub(super) const TOOLCHAIN_BIN: &str = ".cache/toolchain-bin";

/// Both prefixes an install's summary line starts with,
/// this release's first:
/// `chromapm install: 3 installed, 62 unchanged, 0 failed`,
/// and the one a program older than the rename prints,
/// `toolchain install: 3 installed, 62 unchanged, 0 failed`.
pub(super) const SUMMARY_PREFIXES: &[&str] = &["chromapm install: ", "toolchain install: "];

/// The variable that names the worktree whose toolchain a command acts on.
pub(super) const ROOT_VARIABLE: &str = "MONOCHROMATIC_WORKTREE_ROOT";
