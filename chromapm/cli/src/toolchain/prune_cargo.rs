//! What:
//! The cleanup step for the installs that keep one version per directory:
//! `chromapm store prune` removes every version of a crate under `<toolchain root>/cargo` that is neither one
//! of the crate's two newest finished versions nor a version a known lock pins,
//! and for a crate this repository publishes keeps only the newest installed version;
//! the same holds for a release archive of this repository that a lock names (`published_archive.rs`),
//! and the version directories the `archive`,
//! `cargo-git`,
//! `go-install` and `android-sdk` routes install into directly under the toolchain root keep the tool's two newest
//! finished versions and every version a known lock pins
//! (`the_version_directories_under_the_toolchain_root.rs`).
//! Why:
//! Version-keyed installs let trees with different locks coexist,
//! so nothing removes a version when the last lock naming it moves on.
//! The known locks are this scope's own lock,
//! the lock of every folder chromapm recorded as installed for,
//! and any file given with `--lockfile`;
//! the command refuses to delete anything when a recorded folder's lock cannot be read,
//! because an unreadable lock might name a version that is about to be deleted,
//! and a file given with `--lockfile` names versions or refuses the command:
//! it may not be absent,
//! since a file that said what to keep cannot be read as keeping nothing.
//! A crate directory the scan cannot read refuses the command too:
//! reading it as empty would remove the whole directory,
//! including a version a lock names.
//! The work is one file per step,
//! named for what it holds:
//! the rule that decides what goes (`the_rule_that_decides_what_goes`),
//! what the known locks name (`what_the_known_locks_name`),
//! the versions on disk (`the_versions_on_disk`),
//! the version directories the other routes install into,
//! and the copies among them kept for want of a completion marker,
//! with the line about each
//! (`the_version_directories_under_the_toolchain_root`),
//! what a failed run says it removed (`what_a_failed_run_says_it_removed`),
//! the one read of this account's processes that keeps a version a running process holds
//! (`what_the_running_processes_hold`),
//! the known locks read again immediately before each deletion,
//! and the line about a version that read keeps
//! (`the_known_locks_read_again`),
//! the tool folders no known lock names and the line about each (`the_tool_folders_no_known_lock_names`),
//! the flat downloads a finished install left directly inside `<toolchain root>/downloads`
//! (`the_flat_downloads_a_finished_install_left`),
//! the prune itself (`the_prune_itself`),
//! and the command a person runs (`the_prune_command`).
//! A caller imports from this file and never from a part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prune-cargo.ts
//! export function planPrune(present: Map<string, Present[]>, named: Map<string, Set<string>>): Removal[]
//! export function namedVersions(lockText: string): Map<string, Set<string>>
//! export function pruneToolchain(scope: Scope, runner: Runner, extraLocks: string[], dryRun: boolean): string[]
//! export * from './prune_cargo/the_rule_that_decides_what_goes.ts';
//! export * from './prune_cargo/what_the_known_locks_name.ts';
//! export * from './prune_cargo/the_versions_on_disk.ts';
//! export * from './prune_cargo/the_version_directories_under_the_toolchain_root.ts';
//! export * from './prune_cargo/what_a_failed_run_says_it_removed.ts';
//! export * from './prune_cargo/what_the_running_processes_hold.ts';
//! export * from './prune_cargo/the_known_locks_read_again.ts';
//! export * from './prune_cargo/the_tool_folders_no_known_lock_names.ts';
//! export * from './prune_cargo/the_flat_downloads_a_finished_install_left.ts';
//! export * from './prune_cargo/the_prune_itself.ts';
//! export * from './prune_cargo/the_prune_command.ts';
//! ```

/// The row of a lock this build cannot read,
/// which one read refuses,
/// with the file and the row named,
/// before any reader of the same text runs.
mod a_row_of_a_lock_this_build_cannot_read;
/// Unit tests of the line about a copy this command keeps for want of a completion marker.
#[cfg(test)]
mod kept_copies_no_known_lock_names_tests;
/// The effect a control makes at the folder record read of a prune.
#[cfg(test)]
mod the_effect_a_control_makes_at_the_folder_record_read;
/// The downloads a finished install left directly inside `<toolchain root>/downloads`,
/// and the removal of every one of them that no install is still writing and no process holds.
mod the_flat_downloads_a_finished_install_left;
/// The known locks read again immediately before each version directory is deleted,
/// and the line this command says when that read keeps a version.
mod the_known_locks_read_again;
/// Unit tests of the two lines a version kept by that read earns,
/// held as their exact text.
#[cfg(test)]
mod the_known_locks_read_again_tests;
/// The lock a control rewrites while a prune runs,
/// in the window between the read the plan was made from and the deletion.
#[cfg(test)]
mod the_lock_a_control_rewrites_while_the_prune_runs;
/// The marker an install left in the store,
/// taken away before the pass deletes anything.
mod the_marker_the_pass_removes;
/// The versions of one tool kept only because the cleanup cannot tell which of two names is newer,
/// and the one line this command says about each such tool.
mod the_names_kept_for_want_of_an_order;
/// Unit tests of that line,
/// held as its exact text.
#[cfg(test)]
mod the_names_kept_for_want_of_an_order_tests;
/// The `store prune` command itself.
mod the_prune_command;
/// The deletion of the versions no lock names.
mod the_prune_itself;
/// The rule that decides which versions go,
/// and which version of one crate the link may keep.
mod the_rule_that_decides_what_goes;
/// The tool folders no known lock names,
/// and the line this command says about each before it deletes anything.
mod the_tool_folders_no_known_lock_names;
/// Unit tests of the folders that line names,
/// against a listing and a crate scan,
/// plus the locks a test writes itself.
#[cfg(test)]
mod the_tool_folders_no_known_lock_names_tests;
/// The removal of the version directories the routes that keep one copy per version install into.
mod the_version_directories_under_the_toolchain_root;
/// The downloaded archives a finished install left under `downloads/<tool>/<version>/`,
/// and the removal of every one of them that no install is still writing.
mod the_version_downloads_a_finished_install_left;
/// The versions installed on disk now.
mod the_versions_on_disk;
/// The rule the owner set for how much of one tool the pass keeps:
/// its two newest finished versions and every version a lock pins.
pub(crate) mod the_versions_the_pass_keeps;
/// What a failed run says it has already removed.
mod what_a_failed_run_says_it_removed;
/// The cargo versions and release-archive tools the known locks name.
mod what_the_known_locks_name;
/// The one read of this account's own processes a pass makes,
/// and what it keeps a version for.
mod what_the_running_processes_hold;

/// Re-exports the hook a control poses a folder record read effect with.
#[cfg(test)]
pub(in crate::toolchain) use self::the_effect_a_control_makes_at_the_folder_record_read::the_effect_a_control_makes_at_the_folder_record_read;
/// Re-exports the flat-download removal,
/// which a control of that step drives without touching version download directories.
#[cfg(test)]
pub(in crate::toolchain) use self::the_flat_downloads_a_finished_install_left::prune_flat_downloads;
/// Re-exports the two lines this command says when the read taken again before a deletion keeps a version,
/// which the controls hold as their exact text.
#[cfg(test)]
pub(in crate::toolchain) use self::the_known_locks_read_again::{
    the_line_about_a_lock_this_run_cannot_read,
    the_line_about_a_version_a_lock_names_now,
};
/// Re-exports the hook a control poses a lock rewritten during a run with,
/// which the read taken again before a deletion runs first.
#[cfg(test)]
pub(in crate::toolchain) use self::the_lock_a_control_rewrites_while_the_prune_runs::the_lock_a_control_rewrites_while_the_prune_runs;
/// Re-exports the command `cli.rs` hands the parsed arguments to.
pub use self::the_prune_command::run_prune_command;
/// Re-exports the cleanup of the version directories no lock names.
pub use self::the_prune_itself::prune_toolchain;
/// Re-exports the versions one crate has installed,
/// and the rule that decides which of them go.
pub use self::the_rule_that_decides_what_goes::{
    PresentVersion,
    plan_prune,
};
/// Re-exports the scan of the versions installed now,
/// which the prune runs again after its deletions.
#[cfg(test)]
pub(crate) use self::the_versions_on_disk::present_versions;
/// Re-exports the restatement of a failure that follows a removal,
/// and the sentence about who removes a copy a prune moved aside,
/// which the controls of both hold against each state of that name.
#[cfg(test)]
pub(crate) use self::what_a_failed_run_says_it_removed::{
    after_removing,
    what_a_later_prune_does_with_a_copy_it_moved_aside,
};
/// Re-exports what every known lock names,
/// which a locked folder lost to another run is allowed to be missing from.
#[cfg(test)]
pub(crate) use self::what_the_known_locks_name::named_by_all;
/// Re-exports what one lock's text names.
pub use self::what_the_known_locks_name::named_versions;
/// Re-exports the read of this account's processes,
/// the answer a control names instead of this machine's table,
/// the answer of a scan that holds nothing,
/// the lock a control names as held on a fixture's file,
/// and the guard that arms the answer,
/// which the controls of a version a running process holds drive a pass through.
#[cfg(test)]
pub(in crate::toolchain) use self::what_the_running_processes_hold::{
    a_lock_on,
    a_scan_a_control_named,
    a_scan_that_holds_nothing,
    read_the_table_as,
};
