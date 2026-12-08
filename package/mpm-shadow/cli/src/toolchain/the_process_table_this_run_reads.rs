//! What:
//! The directory this run reads as this account's process table,
//! and the one a build made for controls takes from a variable of its own.
//! Why:
//! A real run reads `/proc`,
//! and it is the only table this machine gives:
//! a process that hides what it runs is made by that process alone
//! (`prctl(PR_SET_DUMPABLE, 0)`,
//! which needs no privilege),
//! and a process whose start record cannot be read is a `hidepid` mount that is this machine's to decide,
//! so a control that drives the built program can pose neither state here.
//! Such a control names a directory of its own instead,
//! whose entries are the processes it wants the walk to see,
//! and both readers of a process's record take that directory:
//! the walk (`prune_cargo/what_the_running_processes_hold/the_walk_over_the_process_table.rs`)
//! and the start it reads for a process it cannot describe
//! (`archive_staging/the_owner_of_a_hidden_sibling.rs`).
//! A build the release ships reads no variable at all:
//! every read below is compiled out of a build without the `test-seams` feature,
//! the shape `doc/decision/cli-git-test-only-switches-compiled-out-of-release.md` chose for the git wrapper's switches,
//! and the tests' own task builds with the feature on
//! (`package/mpm-shadow/cli/mise.toml`,
//! the `test` task).
//! The feature decides what is compiled,
//! never a check after the read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-process-table-this-run-reads.ts
//! const THE_MACHINES_OWN_TABLE = '/proc';
//! const A_TABLE_A_CONTROL_NAMES = 'MPM_SHADOW_TEST_PROCESS_TABLE';
//! function aTableAControlNamed(): string | undefined;  // undefined in a release build
//! function theProcessTable(): string { return aTableAControlNamed() ?? THE_MACHINES_OWN_TABLE; }
//! ```

/// Imports the owned-path type this file answers with.
/// Why:
/// The path travels from a variable or from this file's own constant to the two readers,
/// so each of them hands the other an owned value rather than a borrowed view of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::PathBuf;

/// What:
/// The directory the kernel keeps one entry per process in,
/// which is the table a real run reads.
/// Why:
/// It is the operating system's own answer,
/// and a build without the seam below reads nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MACHINES_OWN_TABLE = '/proc';
/// ```
const THE_MACHINES_OWN_TABLE: &str = "/proc";

/// What:
/// The variable a build made for controls takes the table's directory from.
/// Why:
/// It is the only channel a control of the built program has,
/// because the table is read inside a process the control started rather than in its own.
/// It is compiled out of every other build,
/// so no exported variable of a person's and no unit's `Environment=` line can move the table a real run reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TABLE_A_CONTROL_NAMES = 'MPM_SHADOW_TEST_PROCESS_TABLE';
/// ```
#[cfg(feature = "test-seams")]
pub(in crate::toolchain) const A_TABLE_A_CONTROL_NAMES: &str = "MPM_SHADOW_TEST_PROCESS_TABLE";

/// What:
/// The table a control named for this run,
/// or nothing when this build reads this machine's own.
/// Why:
/// Two readers take it:
/// the walk lists it,
/// and the start of a process that hides what it runs is read below it,
/// so one read answers both and the two can never name different directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aTableAControlNamed(): string | undefined { return process.env[A_TABLE_A_CONTROL_NAMES]; }
/// ```
#[cfg(feature = "test-seams")]
pub(in crate::toolchain) fn a_table_a_control_named() -> Option<PathBuf> {
    // What: the value the variable holds as operating-system text, or nothing when nothing set it.
    // Why: `std::env::var_os` takes the bytes, so a directory whose name is not valid UTF-8 is still a directory.
    let named: Option<std::ffi::OsString> = std::env::var_os(A_TABLE_A_CONTROL_NAMES);
    // What: that value as the owned path a reader lists, or nothing.
    // Why: `.map` is where the one conversion happens, and a variable set to an empty value names the empty path,
    //  which is no directory this run can list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return named === undefined ? undefined : named;
    // ```
    return named.map(PathBuf::from);
}

/// What:
/// The same question in a build made without the feature,
/// which answers that no control named a table and reads no variable.
/// Why:
/// The release must hold no read of this variable,
/// and a function that is not compiled is a read that does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aTableAControlNamed(): undefined { return undefined; }
/// ```
#[cfg(not(feature = "test-seams"))]
pub(in crate::toolchain) fn a_table_a_control_named() -> Option<PathBuf> {
    return None;
}

/// What:
/// The directory this run reads as this account's process table.
/// Why:
/// The walk lists one directory and the start read opens one path below it,
/// so both ask this one function and a run can read no other table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessTable(): string { return aTableAControlNamed() ?? THE_MACHINES_OWN_TABLE; }
/// ```
pub(in crate::toolchain) fn the_process_table() -> PathBuf {
    // What: the table a control named, when this build carries the seam and a control set it.
    // Why: a control's run is the only case that answers with a directory of its own.
    if let Some(named) = a_table_a_control_named() {
        return named;
    }
    // What: this machine's own table, as an owned path the caller may keep.
    // Why: a real run reads this one, and the answer outlives the call that made it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return THE_MACHINES_OWN_TABLE;
    // ```
    return PathBuf::from(THE_MACHINES_OWN_TABLE);
}
