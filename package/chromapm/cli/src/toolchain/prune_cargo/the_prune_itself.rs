//! What:
//! The cleanup itself:
//! the scan of the versions installed now,
//! the deletion of every version no known lock names,
//! the read of those locks taken again immediately before each deletion,
//! the link that names the newest version this run keeps,
//! and the same rule for a release archive of this repository.
//! Why:
//! Version-keyed installs let trees with different locks coexist,
//! so nothing removes a version when the last lock naming it moves on;
//! and a link is settled before anything is deleted,
//! so a run killed at any later point leaves a link that resolves or none at all.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pruneToolchain(scope: Scope, runner: Runner, extraLocks: string[], dryRun: boolean): string[];
//! function pruneArchives(scope: Scope, named: Map<string, NamedArchive>, dryRun: boolean, removed: string[]): void;
//! function removeCurrentLink(toolchainRoot: string, crateName: string, removals: [string, string, string][], unlinked: string[]): void;
//! function removeCrateDirectory(crateDir: string): void;
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the check that the other toolchain root runs the version about to be deleted.
use super::super::across_roots::other_root_forwards_to;
/// Imports the cargo namespace,
/// the link that names the version that runs,
/// and the writes to it.
use super::super::cargo_installs::{
    CARGO_NAMESPACE,
    current_link,
    point_current_at,
};
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `Runner` from `super::super::runner`.
use super::super::runner::Runner;
/// Imports the scope whose toolchain root this prune works on.
use super::super::scope::Scope;
/// Imports the directory names the toolchain root keeps for something that is no tool.
use super::super::segment::RESERVED_TOOL_DIRECTORIES;
/// Imports the locks the cleanup judges what it deletes by.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the locks this cleanup judges what it deletes by,
/// the reader of them,
/// and the record a run writes for a later run.
use super::super::worktrees::{
    KnownLocks,
    known_locks,
    record_that_this_run_read_the_machine_wide_lock,
};
/// Imports the prefix that marks a crate this repository publishes.
use crate::constants::OWN_CRATE_PREFIX;

/// The `current` link and the empty crate directory the prune removes.
mod the_current_link_and_the_empty_crate_directory;
/// The `current` links beside the versions that the prune settles before deleting any version.
mod the_current_links_that_must_not_dangle;
/// The hidden installs this prune removes,
/// and the ones it names and leaves.
mod the_hidden_installs_it_names;
/// The older versions of this repository's own release-archive tools.
mod the_release_archives;
/// The lines about the versions no order here places,
/// which the other routes and the `cargo` route both keep.
mod the_versions_no_order_places_it_says;

/// Imports the removal of a crate's dangling link and its empty directory.
use self::the_current_link_and_the_empty_crate_directory::{
    remove_crate_directory,
    remove_current_link,
};
/// Imports the settlement of the links beside the versions that must not dangle.
use self::the_current_links_that_must_not_dangle::settle_current_links;
/// Imports that pass,
/// which the prune runs after the versions and the release archives,
/// on the tool directories listed before any lock was read.
use self::the_hidden_installs_it_names::prune_hidden_siblings;
/// Imports the removal of the older release-archive versions of this repository's own tools.
use self::the_release_archives::prune_archives;

/// Imports the versions of one tool kept for want of an order,
/// and the one line this command says about each tool.
use self::the_versions_no_order_places_it_says::say_the_lines_about_the_versions_no_order_places;
/// Imports the downloads a finished install left directly inside `<toolchain root>/downloads`,
/// and the removal of every one of them that nothing is still writing.
use super::the_flat_downloads_a_finished_install_left::prune_flat_downloads;
/// Imports the read of the known locks taken again immediately before each deletion,
/// which keeps a version a lock names by then.
use super::the_known_locks_read_again::a_known_lock_names_this_now;
/// Imports the rule that picks the versions to delete,
/// and the versions of a crate it keeps only because its order cannot place them.
use super::the_rule_that_decides_what_goes::{
    PresentVersion,
    newest_finished,
    plan_prune,
    stays,
};
/// Imports the tool folders no known lock names,
/// and the line this command says about each before it deletes anything.
use super::the_tool_folders_no_known_lock_names::{
    the_line,
    the_tool_folders_no_known_lock_names,
};
/// Imports the removal of the version directories the other routes install into,
/// with the listing of them the walk judges,
/// the copies that walk judges,
/// the copies it keeps for want of a completion marker and the line about each,
/// and the line's words.
use super::the_version_directories_under_the_toolchain_root::{
    ListedVersionDirectories,
    WhatTheWalkJudges,
    listed_version_directories,
    prune_version_directories,
    the_copies_kept_for_want_of_a_marker,
    the_copies_the_walk_judges,
    the_kept_copy_line,
};
/// Imports the downloaded archives a finished install left under `downloads/<tool>/<version>/`,
/// and the removal of every one of them that no install is still writing.
use super::the_version_downloads_a_finished_install_left::prune_version_downloads;
/// Imports every version directory the scan found.
use super::the_versions_on_disk::present_versions;
/// Imports the words a failed run leaves behind.
use super::what_a_failed_run_says_it_removed::{
    after_removing_on,
    remove_a_version_directory,
};
/// Imports what the known locks name,
/// in the four shapes the passes below read them in,
/// with the name a lock holds one tool by and the version a deletion site is about.
use super::what_the_known_locks_name::{
    NamedByTheLocks,
    TheNameALockHoldsItBy,
    TheVersionADeletionWouldTake,
    named_by_known_locks,
};
/// Imports the read of this account's processes,
/// which keeps a version only on readable evidence that a process uses it.
use super::what_the_running_processes_hold::{
    WhatTheRunningProcessesHold,
    what_the_running_processes_hold,
};

/// Imports the removal of the marker an install leaves in this store,
/// which is this pass's first act.
use super::the_marker_the_pass_removes::remove_the_marker_first;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// What:
/// Every tool directory under the toolchain root,
/// with the tool id its name is,
/// in name order,
/// and the refusal of a root that cannot be listed.
/// Why:
/// A hidden install sits inside the directory of the tool it installs,
/// and a tool no lock names any more still leaves those names behind.
/// The removal of the version directories the other routes install into walks the same list,
/// so both passes judge the same directories,
/// listed once and before any lock is read;
/// `for_what` is the words the failure ends with,
/// so it names the pass that needed the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolDirectories(root: string, forWhat: string): [string, string][]  // throws
/// ```
pub(super) fn tool_directories(
    root: &Path,
    for_what: &str,
) -> Result<Vec<(String, PathBuf)>, ToolchainError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot list {} for {for_what}: {error}",
                shown_in_a_sentence(root)
            )));
        }
    };
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || RESERVED_TOOL_DIRECTORIES.contains(&name.as_str()) {
            continue;
        }
        let is_directory: bool = match entry.file_type() {
            Ok(kind) => kind.is_dir(),
            Err(_) => false,
        };
        if is_directory {
            found.push((name, entry.path()));
        }
    }
    found.sort();
    return Ok(found);
}

/// What:
/// What one cleanup pass removed,
/// and how many bytes the versions no known lock names still take because a running process uses them.
/// Why:
/// A pass that deleted nothing although versions no lock names are there must say how much room they take,
/// and the deletion sites are the only places that know which versions a process kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PruneReport = { removed: string[]; roomTheVersionsAProcessKeepsTake: number };
/// ```
pub(crate) struct PruneReport {
    /// The paths this run removed or would remove.
    pub(crate) removed: Vec<PathBuf>,
    /// The total bytes the versions no known lock names take because a running process uses them.
    pub(crate) room_the_versions_a_process_keeps_take: u64,
}

/// What:
/// Deletes (or,
/// with `dry_run`,
/// lists) the version directories no known lock names.
/// Why:
/// This is the cleanup the version-keyed layout needs.
/// It runs only when asked:
/// `install` never deletes another tree's version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneToolchain(scope: Scope, runner: Runner, extraLocks: string[], dryRun: boolean): string[]
/// ```
pub fn prune_toolchain(
    scope: &Scope,
    runner: &dyn Runner,
    extra_locks: &[PathBuf],
    dry_run: bool,
) -> Result<Vec<PathBuf>, ToolchainError> {
    return match prune_toolchain_report(scope, runner, extra_locks, dry_run) {
        Ok(report) => Ok(report.removed),
        Err(error) => Err(error),
    };
}

/// What:
/// Runs one cleanup pass and answers with its removed paths and the room its process-kept versions take.
/// Why:
/// The command builds its report from the room as well as the paths,
/// while the other callers ask only what went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneToolchainReport(scope: Scope, runner: Runner, extraLocks: string[], dryRun: boolean): PruneReport
/// ```
pub(crate) fn prune_toolchain_report(
    scope: &Scope,
    runner: &dyn Runner,
    extra_locks: &[PathBuf],
    dry_run: bool,
) -> Result<PruneReport, ToolchainError> {
    // What:
    // the removals this run reports,
    // which begin with the marker an install left in this store.
    // Why:
    // the owner's answer says "The pass removes the file first, then cleans"
    // (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    // line 8315),
    // so the file goes before this run reads anything the cleanup judges,
    // and the list is kept from here to the report because the failure sentences restate what already went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed: string[] = []; removeTheMarkerFirst(scope, dryRun, removed)
    // ```
    let mut removed: Vec<PathBuf> = Vec::new();
    // What: the room the candidate versions a running process keeps take, summed as each site skips one.
    // Why: a pass that deleted nothing although versions no lock names are there says how much room they take.
    let mut held_back_room: u64 = 0;
    remove_the_marker_first(scope, dry_run, &mut removed)?;
    // What: the versions installed now are listed before any lock is read.
    // Why: a version that finishes installing after this point is not in this list, so this run cannot delete it.
    // Read after the locks, such a version would look like one no lock names, which is exactly what gets deleted.
    let present = after_removing_on(present_versions(&scope.toolchain_root), &removed)?;
    // What: the one read of this account's own processes that this pass makes,
    //  taken before any lock is read and before anything is deleted, and handed to every deletion site below.
    // Why: a kernel answers no question from a version directory to the processes holding it, and reading the table
    //  again at each site would read the same answer once per candidate;
    //  a version a running process holds stays, so a tool being used is not pulled out from under it
    //  (`what_the_running_processes_hold.rs` carries the records this rule is the owner's).
    //  What the read leaves open is the window between it and the deletions: a process that opens a version after
    //  it is not seen, which is the same window the listing below leaves for a version that arrives late.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = whatTheRunningProcessesHold(scope.toolchainRoot);  // before any lock is read
    // ```
    let running: WhatTheRunningProcessesHold =
        what_the_running_processes_hold(&scope.toolchain_root);
    // What: every tool directory under the toolchain root, and every version directory each of them holds, listed
    //  here, before any lock is read, and handed to the two passes that judge them.
    // Why: those passes delete version directories, and a version that finishes installing after a listing taken
    //  inside either pass would look like one no lock names;
    //  the listing is also the first read that can fail after this run has established what is installed, so a
    //  failure here can still say that nothing was deleted, and its words name both passes (M-1 and L-3 of the
    //  second-pass read of `0.2.7-alpha.30`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = listedVersionDirectories(scope.toolchainRoot);  // before any lock is read
    // ```
    let listed: Vec<ListedVersionDirectories> =
        after_removing_on(listed_version_directories(&scope.toolchain_root), &removed)?;
    // What: the folder record is seeded and stale entries are dropped before any lock is read.
    // Why: a run that may write is the one that settles a folder provably gone;
    //  a dry run reads the same evidence and changes nothing.
    let _: super::super::installed_folders::FolderEvidence =
        super::super::installed_folders::evidence_of(scope, !dry_run)?;
    #[cfg(test)]
    super::the_effect_a_control_makes_at_the_folder_record_read::the_effect_a_control_armed_now();
    // What: every lock this decision reads, from one place, so the version cleanup and the manager retirement
    //  cannot come to read different sets of locks,
    //  and the read taken again before each deletion walks this same list.
    // Why: a version one of them keeps and the other deletes is the drift that makes one run undo another's work,
    //  and a second read over another list could keep a version on a lock the plan never read.
    let locks: KnownLocks = known_locks(
        scope,
        runner,
        extra_locks,
        &the_command(scope.kind, "store prune", ""),
    )?;
    // What: that this run read the machine-wide lock, when it did and when this run writes at all.
    // Why: the record of locks read or written is the only witness a later run has for a machine-wide lock behind a
    //  folder it
    //  cannot reach, and a run that removed a version on that lock's answer is the run that has to write it down
    //  (F1 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordLine = recordThatThisRunReadTheMachineWideLock(scope, !dryRun);
    // if (recordLine) say(`chromapm: ${recordLine}`);
    // ```
    if let Some(line) = record_that_this_run_read_the_machine_wide_lock(
        scope,
        !dry_run,
        &the_command(scope.kind, "store prune", ""),
    ) {
        crate::notices::say(&format!("chromapm: {line}"));
    }
    // What: a known lock this run could not read stops the deletion, with the words and the remedy for that state.
    // Why: a lock read as naming nothing is a lock that protects nothing, and this command deletes directories;
    //  a person at a terminal typed this command, so a refusal is a remedy they can act on
    //  (the manager retirement carries the same state as a line and goes on, because a night must not fail for it).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (locks.unreadable.length > 0) throw new Error(locks.unreadable[0].refusal());
    // ```
    if let Some(first) = locks.unreadable.first() {
        return Err(ToolchainError::failure(first.refusal()));
    }
    // What: whether this scope's own lock is there at all, which its absence is not a lock that names nothing.
    // Why: `install`, `list` and `prune` refuse a checkout whose lock is missing, and this command deletes
    //  version directories: reading a missing checkout lock as naming nothing deleted the versions it names, in
    //  silence, while the other verbs refused the same state with the words a person can act on
    //  (F5 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(scope.lockFile)) throw theMissingLockRefusal(scope.lockFile);
    // ```
    if scope.lock_file.symlink_metadata().is_err() {
        return Err(super::super::load::the_missing_lock_refusal(
            scope.kind,
            &scope.lock_file,
        ));
    }
    let mut names: NamedByTheLocks = named_by_known_locks(&locks)?;
    let held_versions: Vec<PathBuf> = super::super::installed_folders::held_version_paths(scope);
    for held in &held_versions {
        names.held_paths.insert(held.clone());
        let Ok(relative) = held.strip_prefix(&scope.toolchain_root) else {
            continue;
        };
        let parts: Vec<String> = relative
            .components()
            .filter_map(|part| match part {
                std::path::Component::Normal(name) => return name.to_str().map(str::to_string),
                _ => return None,
            })
            .collect();
        if parts.len() == 3 && parts[0] == "cargo" {
            names
                .crates
                .entry(parts[1].clone())
                .or_default()
                .insert(parts[2].clone());
        } else if parts.len() == 2 {
            names
                .copies
                .entry(parts[0].clone())
                .or_default()
                .versions
                .insert(parts[1].clone());
        }
    }
    for held in &held_versions {
        if held.is_dir() {
            crate::notices::say(&super::super::installed_folders::first_run_hold_line(
                &super::super::installed_folders::held_path_subject(held),
            ));
        }
    }
    // What: one line on standard error for each tool folder under this account's root that no lock this run reads
    //  names at all, said before the first deletion of this run.
    // Why: the root is one per account, so a repository whose lock is none of the files this run reads installs into
    //  the same folder this checkout prunes, and its finished copies went with no word before them; the line is the
    //  answer this command already has for a tree git does not list, the `--lockfile` file, and it changes no decision
    //  (L-7 of the second-pass read of `0.2.7-alpha.31`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of theToolFoldersNoKnownLockNames(present, listed, names, scope.toolchainRoot)) say(theLine(folder));
    // ```
    for folder in
        the_tool_folders_no_known_lock_names(&present, &listed, &names, &scope.toolchain_root)
    {
        crate::notices::say(&the_line(&folder));
    }
    // What: the copies the walk over the root judges, and the ones it keeps because none of them carries the
    //  completion marker an install writes last.
    // Why: such a copy is one an earlier release installed or one an install was killed before marking, and this
    //  command keeps it for ever with no word about it, so a person never learns the folder is theirs to remove;
    //  the list is the one the deletions below are decided from, so no line names a copy this run may delete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copiesTheWalkJudges = theCopiesTheWalkJudges(listed, names);
    // const keptCopies = theCopiesKeptForWantOfAMarker(copiesTheWalkJudges);
    // ```
    let what_the_walk_judges: WhatTheWalkJudges = the_copies_the_walk_judges(&listed, &names);
    let kept_copies: Vec<PathBuf> =
        the_copies_kept_for_want_of_a_marker(&what_the_walk_judges.copies);
    // What: one line on standard error for each of those copies, said before the first deletion of this run.
    // Why: a copy kept without a word is the silence this line ends, and it changes no decision:
    //  what this command deletes is what it deleted before the line existed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const copy of keptCopies) say(theKeptCopyLine(copy));
    // ```
    for copy in &kept_copies {
        crate::notices::say(&the_kept_copy_line(copy));
    }
    // What: one line on standard error for each tool whose versions this rule keeps only because its order cannot place
    //  them, and for each crate of the `cargo` route in that state, said before the first deletion of this run.
    // Why: such a version is kept instead of deleted, and it stays for ever without a word unless this line names it;
    //  naming it changes no decision, because the rule already keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sayTheLinesAboutTheVersionsNoOrderPlaces(whatTheWalkJudges, present, names);
    // ```
    say_the_lines_about_the_versions_no_order_places(&what_the_walk_judges, &present, &names);
    // What: the deletions this run will make, with the versions the other toolchain root forwards to left out.
    // Why: the link decision below has to know which versions really stay, and that forward is one way one stays.
    let mut planned: Vec<(String, String, PathBuf)> = Vec::new();
    for (crate_name, version) in plan_prune(&present, &names.crates) {
        let directory: PathBuf = scope
            .toolchain_root
            .join(CARGO_NAMESPACE)
            .join(&crate_name)
            .join(&version);
        // A version the other toolchain root's `current` forwards to is the one that root runs: never pruned from here.
        if other_root_forwards_to(
            &current_link(&scope.other_toolchain_root, &crate_name),
            &directory,
        ) {
            continue;
        }
        // What: whether a running process holds this version.
        // Why: the files a running program reads are unlinked under it by a removal, so a version a process holds is no
        //  version this pass deletes.
        //  It leaves the plan here rather than at the removal, because everything after this point asks the plan which
        //  versions stay: the `current` link must not be moved from a version that stays, and the crate's directory
        //  must not be removed while a version of it is still there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (running.keeps(directory)) continue;
        // ```
        if running.keeps_and_counts(&directory, &mut held_back_room) {
            continue;
        }
        planned.push((crate_name, version, directory));
    }
    if !dry_run {
        // What: every tool's `current` link beside its versions is settled before anything is deleted.
        // Why: an account's environment names these links, so a link must keep leading to the version it names
        //  or be repaired to a kept finished version, and never be left leading nowhere.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // settleCurrentLinks(listed, names, planned);
        // ```
        settle_current_links(&listed, &names, &planned)?;
        // What: every repository-published crate's `current` is settled before anything is deleted.
        // Why: the version chosen below is the newest finished one among the versions the plan keeps,
        // so it is never one of the deletions, and the link is moved to it;
        // a crate that keeps none loses the link, because every version the link could name is about to go,
        // which is the state a crate no lock names reaches.
        // Either way a run killed at any later point leaves a link that resolves or none at all.
        // What: the links this pass removed, so a failure on a later crate says what already went.
        // Why: no version directory has been removed yet, and the failure must not claim that nothing was.
        let mut unlinked: Vec<PathBuf> = Vec::new();
        for crate_name in present.keys() {
            if !crate_name.starts_with(OWN_CRATE_PREFIX) || present[crate_name].is_empty() {
                // A crate with no version here holds only a link forwarding to the other toolchain root's newer
                // copy (see `managed_losers.rs`): nothing is pruned from it, so its link is not this run's to move.
                continue;
            }
            // What: the candidates are the versions of this crate the plan keeps, not every installed version.
            // Why: the newest installed one may be one this run deletes, because the other toolchain root forwards
            // to an older one instead (see `across_roots.rs`), and a prune that succeeds must not leave `current`
            // naming a directory it removed.
            let mut kept: Vec<&PresentVersion> = Vec::new();
            for candidate in &present[crate_name] {
                if stays(crate_name, candidate, &planned) {
                    kept.push(candidate);
                }
            }
            // What: the versions of this crate the plan deletes, which the link must never be left on.
            // Why: a link naming one of them would dangle once the deletions run, so the guard that leaves a newer
            // link alone does not apply to them.
            let mut deleted_here: Vec<&str> = Vec::new();
            for (crate_of_removal, version, _directory) in &planned {
                if crate_of_removal == crate_name {
                    deleted_here.push(version.as_str());
                }
            }
            match newest_finished(&kept) {
                Some(newest) => {
                    // What: a repoint that fails is restated with the links this pass already removed.
                    // Why: the links are gone whether or not the new one lands, and the report is the only place a
                    // person learns it.
                    let pointed: bool = after_removing_on(
                        point_current_at(&scope.toolchain_root, crate_name, &newest, &deleted_here),
                        &unlinked,
                    )?;
                    if !pointed {
                        // The version this run keeps is not there any more, so the link was left alone:
                        // it must then not go on naming a version this run deletes.
                        remove_current_link(
                            &scope.toolchain_root,
                            crate_name,
                            &planned,
                            &mut unlinked,
                        )?;
                    }
                }
                // What: with no finished version that stays, the link is kept only when what it names stays too.
                // Why: an unfinished install is not something `current` may name,
                // and a link left naming a version this run deletes dangles once the deletions run.
                None => {
                    remove_current_link(&scope.toolchain_root, crate_name, &planned, &mut unlinked)?
                }
            }
        }
    }
    for (crate_name, version, directory) in planned {
        // What: the deletion this site is about, in the name a known lock holds the crate by.
        // Why: the read below asks one question of the same locks for every site, and this is this site's share of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const about = { path: directory, name: { of: 'the-crates-own-name', name: crateName }, version };
        // ```
        let about: TheVersionADeletionWouldTake = TheVersionADeletionWouldTake {
            path: directory.clone(),
            name: TheNameALockHoldsItBy::CrateName {
                name: crate_name,
            },
            version,
        };
        // What: whether a known lock names this version now, which keeps it.
        // Why: the plan was made from a read taken before this work, so a lock written since then is not in it, and
        //  the version it names is a working tool no rule ever decided against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (aKnownLockNamesThisNow(locks, names, about)) continue;
        // ```
        if a_known_lock_names_this_now(&locks, &names, &about) {
            continue;
        }
        // What: whether this run unlinked the copy, which is false when another prune took it first.
        // Why: a copy another run removed is no failure and no deletion of this run, and the remaining versions are
        //  still this run's work (L-1 of the second-pass read of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!dryRun && removeAVersionDirectory(directory, removed)) removed.push(directory);
        // ```
        if !dry_run && !remove_a_version_directory(&directory, &removed)? {
            continue;
        }
        removed.push(directory);
    }
    if !dry_run {
        let after = after_removing_on(present_versions(&scope.toolchain_root), &removed)?;
        for crate_name in present.keys() {
            let crate_dir: PathBuf = scope.toolchain_root.join(CARGO_NAMESPACE).join(crate_name);
            let remaining: bool = match after.get(crate_name) {
                Some(versions) => !versions.is_empty(),
                None => false,
            };
            let had_versions: bool = match present.get(crate_name) {
                Some(versions) => !versions.is_empty(),
                None => false,
            };
            // Only a crate that held versions and has none left is removed with its directory:
            // a crate that keeps one already has its `current` link repointed above,
            // and a directory that held no version before holds only a `current` link forwarding to the other
            // toolchain root's newer copy (see `managed_losers.rs`), which this run never pruned.
            // `remove_dir` is what keeps a version installed after the scan above: an empty directory goes,
            // and a directory that is no longer empty stays with whatever another run put there.
            if !remaining && had_versions {
                after_removing_on(remove_crate_directory(&crate_dir), &removed)?;
            }
        }
    }
    prune_archives(
        scope,
        &names,
        &locks,
        dry_run,
        &mut removed,
        &running,
        &mut held_back_room,
    )?;
    prune_version_directories(
        &what_the_walk_judges.copies,
        &names,
        &locks,
        dry_run,
        &mut removed,
        &running,
        &mut held_back_room,
    )?;
    prune_hidden_siblings(&listed, &names, &locks, dry_run, &mut removed)?;
    // What: the downloaded archives under `downloads/<tool>/<version>/`,
    //  removed (or listed) whatever processes there are.
    // Why: an archive that was downloaded and unpacked is no copy a program can be using.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pruneVersionDownloads(scope.toolchainRoot, dryRun, removed);
    // ```
    prune_version_downloads(&scope.toolchain_root, dry_run, &mut removed, &running)?;
    // What: the flat downloads a finished install left directly inside `<toolchain root>/downloads`,
    //  removed (or listed) last, so the report names each file this run took.
    // Why: the owner chose to reclaim completed flat downloads even when a later install might reuse them,
    //  whatever processes there are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pruneFlatDownloads(scope.toolchainRoot, dryRun, removed);
    // ```
    prune_flat_downloads(&scope.toolchain_root, dry_run, &mut removed, &running)?;
    return Ok(PruneReport {
        removed,
        room_the_versions_a_process_keeps_take: held_back_room,
    });
}
