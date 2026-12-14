//! What:
//! The version directories directly under the toolchain root,
//! which the `archive`,
//! `cargo-git`,
//! `go-install` and `android-sdk` routes install into,
//! and the removal of every copy no rule keeps.
//! Why:
//! Each of those routes installs one copy per version into `<toolchain root>/<tool id>/<version>`,
//! and a tree whose lock stops naming a version never removed the directory:
//! nothing deletes another tree's version,
//! and the walk over `<toolchain root>/cargo` and the newest-only rule for this repository's own release archives
//! never looked here,
//! so a tool a row left kept its bytes and its program for ever (issue 6695).
//! What stays in one of those tool directories is the rule the `cargo` route keeps by,
//! the one function `the_names_that_stay`:
//! the tool's two newest finished versions and every version a known lock pins,
//! which is the owner's answer of 2026-11-15 read for every tool,
//! "for every other tool the two newest finished versions and every pinned one",
//! at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8214 to 8218.
//! Before that reading reached this file the walk kept a copy only when a known lock named it,
//! so a tool's second-newest finished version went for want of a lock naming it.
//! Only a finished copy takes one of the two places,
//! so an unfinished name neither counts against a finished copy nor is kept for being newer.
//! A tool directory this repository publishes is judged by its own stricter rule and never here:
//! the newest finished copy alone stays,
//! which no older record lets the count loosen.
//! A copy is judged only when its own finish shows:
//! a copy still being written is another command's install,
//! and this walk would otherwise remove it before that install publishes it.
//! The `archive`,
//! `cargo-git` and `android-sdk` routes write the completion marker last,
//! the Android one after the package step it runs last;
//! a copy installed before that marker existed carries none and is kept.
//! Those copies are therefore listed before any lock is read,
//! so a version a concurrent install reaches after that listing is never judged at all,
//! and each copy's finish is read twice,
//! once at that listing and once when it is judged,
//! so a copy that only reached its finish between the two reads is kept as well.
//! A copy this run does delete is moved aside to a hidden name in one rename before anything in it is unlinked,
//! so a run killed at any instruction leaves a name the pass over hidden names judges.
//! A tool directory this repository publishes is not judged here at all:
//! its `current` link names the version that runs,
//! and `published_archive.rs` decides it by the newest-finished rule when a known lock names it.
//! A copy this walk keeps for want of a completion marker is named in one line on standard error,
//! before the first deletion of the run,
//! because a copy no known lock names that an earlier release left unmarked is otherwise kept in silence for
//! ever;
//! that line is keyed to the copy and deletes nothing,
//! while the line `the_tool_folders_no_known_lock_names.rs` prints is keyed to a folder no known lock names at
//! all.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ListedVersionDirectories = { name: string; directory: string; versions: ListedVersion[] };
//! type ListedVersion = { name: string; finish: WhatTheCopyShows };
//! function listedVersionDirectories(root: string): ListedVersionDirectories[];  // throws
//! export function pruneVersionDirectories(copies: ACopyTheWalkJudges[], dryRun: boolean, removed: string[]): void;
//! function theCopiesKeptForWantOfAMarker(copies: ACopyTheWalkJudges[]): string[];
//! function theKeptCopyLine(path: string): string;
//! function theCopyFinished(directory: string, showed: WhatTheCopyShows, bins: string[]): boolean;
//! function holdsOnlyTheGoBin(directory: string): boolean;
//! function executablesIn(directory: string): Set<string>;
//! ```

/// Imports the sorted collection the copies some known lock names are held in,
/// and the set of tool directory names no row of this build names.
use std::collections::BTreeSet;
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this file uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the question whether a copy carries the completion marker an archive install writes last,
/// the purpose a copy this run moves aside to delete is named with,
/// the hidden name that purpose is written into,
/// and the process that name records.
use super::super::archive_staging::{
    Owner,
    REMOVING_PURPOSE,
    has_complete_marker,
    hidden_sibling,
};
/// Imports the link name that says a tool directory is one this repository publishes.
use super::super::cargo_installs::CURRENT_LINK_NAME;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the name a tool id becomes as a directory under the toolchain root,
/// the directory name a Go install writes its executables into,
/// and the executable check its `bin` directory is read by.
use super::super::layout::{
    GO_BIN_DIRECTORY_NAME,
    install_dir_name,
    is_executable,
};
/// Imports the release-archive tools a known lock names,
/// the question whether an archive copy finished,
/// and every version directory one tool directory holds.
use super::super::published_archive::{
    is_finished,
    version_names,
};
/// Imports the known locks this run named,
/// which the read taken again before each deletion walks.
use super::super::worktrees::KnownLocks;
/// Imports the read taken again immediately before each deletion,
/// which keeps a copy a lock names by then.
use super::the_known_locks_read_again::a_known_lock_names_this_now;
/// Imports the versions one tool keeps for want of an order,
/// which the line beside them names.
use super::the_names_kept_for_want_of_an_order::AVersionKeptForWantOfAnOrder;
/// Imports one version directory of a tool,
/// with whether its install finished,
/// which is the shape the keep rule reads a tool's copies in.
use super::the_rule_that_decides_what_goes::PresentVersion;
/// Imports the keep rule the `cargo` route already keeps by:
/// a tool's two newest finished versions and every version a known lock pins,
/// with the names among them the rule cannot place.
use super::the_versions_the_pass_keeps::{
    TheNamesThatStay,
    the_names_that_stay,
};
/// Imports what a failed run says it removed,
/// and the sentence a removal that cannot finish leaves about the name it holds the copy at,
/// chosen by what this run can say about itself.
use super::what_a_failed_run_says_it_removed::{
    after_removing,
    what_a_later_prune_does_with_a_copy_it_moved_aside,
};
/// Imports what the known locks say about one tool's copies,
/// everything the passes of this command read them into,
/// and the name and version a deletion site asks about.
use super::what_the_known_locks_name::{
    NamedByTheLocks,
    NamedCopies,
    TheNameALockHoldsItBy,
    TheVersionADeletionWouldTake,
};
/// Imports the read of this account's processes,
/// which keeps a version a running process holds or may hold.
use super::what_the_running_processes_hold::WhatTheRunningProcessesHold;

/// Imports every tool directory under the toolchain root,
/// which the prune lists once for this walk and the one over hidden names.
use super::the_prune_itself::tool_directories;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What a listing of the toolchain root is made for,
/// in the words the failure of one ends with.
/// Why:
/// Two passes of this command list the same folder for two different reasons,
/// and a failure that named neither left its reader guessing which pass stopped (L-3 of the second-pass read of
/// `0.2.7-alpha.30`).
const WHAT_THE_LISTING_IS_FOR: &str = "the version directories the other routes install into";

/// What:
/// One tool directory under the toolchain root,
/// with the version directories it held when this run listed them.
/// Why:
/// The listing is taken before any lock is read,
/// so a version another install finishes in between is not in it and this run cannot delete it,
/// and each version carries what it showed about its own finish then,
/// because a copy an install was still writing reaches its finish later
/// (L-3 of the second-pass read of `0.2.7-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedVersionDirectories = { name: string; directory: string; versions: ListedVersion[] };
/// type ListedVersion = { name: string; finish: WhatTheCopyShows };
/// ```
pub(super) struct ListedVersionDirectories {
    /// The directory name the tool id becomes under the toolchain root.
    pub(super) name: String,
    /// The tool's own directory,
    /// `<toolchain root>/<name>`.
    pub(super) directory: PathBuf,
    /// Every version directory the listing found in it,
    /// newest name first.
    pub(super) versions: Vec<ListedVersion>,
}

/// What:
/// One version directory the listing found,
/// with what it showed about its own finish at that moment.
/// Why:
/// The two reads of a finish are taken at two moments,
/// and a copy an install is writing reaches its finish between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedVersion = { name: string; finish: WhatTheCopyShows };
/// ```
pub(super) struct ListedVersion {
    /// The version directory's own name,
    /// which is the version the lock pins.
    pub(super) name: String,
    /// What the copy showed about its finish when this run listed it.
    pub(super) finish: WhatTheCopyShows,
}

/// What:
/// Every tool directory under the toolchain root,
/// with the version directories each of them holds and what each showed about its finish,
/// listed once.
/// Why:
/// This walk runs before any lock is read,
/// so a version a concurrent install arrives at or finishes inside that window is missing from this listing and
/// therefore never in the plan:
/// read after the locks,
/// such a copy would look like one no lock names,
/// which is exactly what gets deleted
/// (M-1 of the second-pass read of `0.2.7-alpha.30`),
/// and a copy that only finishes inside that window would be read as finished here
/// (L-3 of the second-pass read of `0.2.7-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedVersionDirectories(root: string): ListedVersionDirectories[]  // throws
/// ```
pub(super) fn listed_version_directories(
    root: &Path
) -> Result<Vec<ListedVersionDirectories>, ToolchainError> {
    let mut listed: Vec<ListedVersionDirectories> = Vec::new();
    for (name, directory) in tool_directories(root, WHAT_THE_LISTING_IS_FOR)? {
        let mut versions: Vec<ListedVersion> = Vec::new();
        for version in version_names(root, &name) {
            // What: the version directory itself, which is the path both finish reads stand at.
            // Why: the name came from this run's own listing of the tool's directory, so it is one plain name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(directory, version);
            // ```
            let path: PathBuf = directory.join(&version);
            versions.push(ListedVersion {
                finish: what_the_copy_shows(&path),
                name: version,
            });
        }
        listed.push(ListedVersionDirectories {
            name,
            directory,
            versions,
        });
    }
    listed.sort_by(|left, right| return left.name.cmp(&right.name));
    return Ok(listed);
}

/// What:
/// The names of the executable files directly inside `directory`.
/// Why:
/// A Go install writes one program per declared bin into the directory it was given,
/// so the names it wrote are the proof that its install finished,
/// and a read of them at one moment can be compared with a read at another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function executablesIn(directory: string): Set<string> {
///   const names = new Set<string>();
///   for (const entry of readDir(directory)) if (isExecutable(entry.path())) names.add(entry.name);
///   return names;
/// }
/// ```
fn executables_in(directory: &Path) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    let Ok(entries) = fs::read_dir(directory) else {
        return names;
    };
    for entry in entries.flatten() {
        // What: one entry's path, asked whether it is an executable file.
        // Why: the route's programs are executables, and a directory or a data file of the same name is not one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isExecutable(entry.path())) names.add(entry.fileName());
        // ```
        if is_executable(&entry.path()) {
            names.insert(entry.file_name().to_string_lossy().to_string());
        }
    }
    return names;
}

/// What:
/// Whether the version directory at `directory` holds nothing but the `bin` directory a Go install writes into,
/// which is the whole of what that route leaves there.
/// Why:
/// A completion marker is what the archive and Git routes write before a copy reaches its version's name,
/// so a copy with no marker and entries beside its `bin` directory is a tree an earlier release unpacked in place,
/// possibly with an installer still writing it;
/// nothing here can tell that copy from a finished one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsOnlyTheGoBin(directory: string): boolean {
///   let sawBin = false;
///   for (const entry of readDir(directory)) {
///     if (entry.name === GO_BIN_DIRECTORY_NAME) { sawBin = true; continue; }
///     return false;
///   }
///   return sawBin;
/// }
/// ```
fn holds_only_the_go_bin(directory: &Path) -> bool {
    let Ok(entries) = fs::read_dir(directory) else {
        return false;
    };
    let mut saw_the_go_bin: bool = false;
    for entry in entries.flatten() {
        // What: one entry's name, asked whether it is the directory the Go route's `GOBIN` names.
        // Why: an entry of any other name is what a marker-less archive copy carries, and this shape judges no such copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.fileName() !== GO_BIN_DIRECTORY_NAME) return false;
        // ```
        if entry.file_name() != GO_BIN_DIRECTORY_NAME {
            return false;
        }
        saw_the_go_bin = true;
    }
    return saw_the_go_bin;
}

/// What:
/// What one version directory showed about its own finish when this run listed it.
/// Why:
/// The listing is taken before any lock is read and the judgement after,
/// so a copy an install was still writing can reach its finish between the two moments;
/// a copy judged by a read taken later is a copy that arrived inside that window,
/// which this command promises never to touch (L-3 of the second-pass read of `0.2.7-alpha.31`).
/// The three reads are the ones every route's finish is written by,
/// and each is read once,
/// here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCopyShows = {
///   theCommandLineTools: boolean;
///   hasCompletionMarker: boolean;
///   holdsOnlyTheGoBin: boolean;
///   executablesInTheGoBin: Set<string>;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct WhatTheCopyShows {
    /// Whether the completion marker the archive,
    /// Git and Android routes write last was there.
    pub(super) has_completion_marker: bool,
    /// Whether the copy held nothing but the `bin` directory a Go install writes into.
    pub(super) holds_only_the_go_bin: bool,
    /// The names of the executable files the Go route's `bin` directory held.
    pub(super) executables_in_the_go_bin: BTreeSet<String>,
}

/// What:
/// What the version directory at `directory` shows about its own finish,
/// read once.
/// Why:
/// Every judgement of a copy's finish is made from this one read,
/// so no route's copy can be judged by a state it reached after the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheCopyShows(directory: string): WhatTheCopyShows {
///   return {
///     hasCompletionMarker: hasCompleteMarker(directory),
///     holdsOnlyTheGoBin: holdsOnlyTheGoBin(directory),
///     executablesInTheGoBin: executablesIn(join(directory, 'bin')),
///   };
/// }
/// ```
pub(super) fn what_the_copy_shows(directory: &Path) -> WhatTheCopyShows {
    // What: the marker the archive, Git and Android routes write last, inside the copy they publish.
    // Why: the marker is written after the unpacking or the build finished, so a copy with no marker is one an earlier
    //  release unpacked in place or one that was cut short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasCompletionMarker = hasCompleteMarker(directory);
    // ```
    let has_completion_marker: bool = has_complete_marker(directory);
    // What: the directory this route gives `go install` as `GOBIN`.
    // Why: a Go install writes no marker and no record anywhere, so those executables are the whole proof that the
    //  version's install finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theGoBin = join(directory, GO_BIN_DIRECTORY_NAME);
    // ```
    let the_go_bin: PathBuf = directory.join(GO_BIN_DIRECTORY_NAME);
    return WhatTheCopyShows {
        has_completion_marker,
        holds_only_the_go_bin: holds_only_the_go_bin(directory),
        executables_in_the_go_bin: executables_in(&the_go_bin),
    };
}

/// What:
/// Whether the copy at `directory` is one an install finished,
/// judged by the shape that install showed when this run listed it:
/// a release archive,
/// a build from a Git source and an Android install write the completion marker last,
/// and a Go install is finished when its `bin` directory holds the programs `go` wrote there.
/// Why:
/// A copy whose install is still running belongs to that install,
/// so a walk that removed it would take the bytes another command is publishing;
/// and each route's finish is written by a different last step,
/// while the marker is the one every route that can write a file writes after that step.
/// A copy that matches no shape is kept:
/// nothing here can tell it from one an older release left half-written,
/// or from one an install of this build wrote before the marker existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCopyFinished(directory: string, showed: WhatTheCopyShows, bins: string[]): boolean
/// ```
pub(super) fn the_copy_finished(
    directory: &Path,
    showed: &WhatTheCopyShows,
    bins: &[String],
) -> bool {
    // What: the marker the archive, Git and Android routes write last, read at the listing.
    // Why: the marker is written after the unpacking, the build or the package step finished, so a copy with no
    //  marker is one an earlier release unpacked in place, one that was cut short, or one the Android route installed
    //  before it wrote one; and a marker that appeared after the listing and before this judgement belongs to an
    //  install that finished inside that window, whose copy this command promises never to judge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (showed.hasCompletionMarker) return isFinished(directory, bins[0] ?? '');
    // ```
    if showed.has_completion_marker {
        let first_bin: &str = match bins.first() {
            Some(name) => name.as_str(),
            None => "",
        };
        return is_finished(directory, first_bin);
    }
    // What: whether this copy showed the shape the Go route leaves and no other: its `bin` directory alone.
    // Why: that route writes no marker and no record anywhere, so the executables `go` wrote are its whole proof;
    //  a copy with anything beside its `bin` directory is what an archive an earlier release unpacked in place looks
    //  like, and it is judged by its marker instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!showed.holdsOnlyTheGoBin) return false;
    // ```
    if !showed.holds_only_the_go_bin {
        return false;
    }
    // What: whether the executables `go` wrote were there at the listing.
    // Why: with no program named by a lock, any executable the directory held then is the proof that the install
    //  wrote something, and a `bin` directory that only gained one later belongs to an install still running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bins.length === 0) return showed.executablesInTheGoBin.size > 0;
    // ```
    if bins.is_empty() {
        return !showed.executables_in_the_go_bin.is_empty();
    }
    for name in bins {
        if !showed.executables_in_the_go_bin.contains(name) {
            return false;
        }
    }
    return true;
}

/// What:
/// One version directory this walk judges,
/// with what it showed about its own finish when this run listed it,
/// and the programs a known lock declares for its tool.
/// Why:
/// The deletion and the line about a copy kept for want of a completion marker read one list,
/// so a copy the walk does not judge can be neither deleted nor named,
/// and a copy it judges is either deleted or kept with a line saying so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ACopyTheWalkJudges = { path: string; name: string; version: string; finish: WhatTheCopyShows; bins: string[] };
/// ```
pub(super) struct ACopyTheWalkJudges {
    /// The version directory itself,
    /// which is the path a removal takes and a line names.
    pub(super) path: PathBuf,
    /// The tool directory's own name,
    /// which is the name a known lock's rows for this tool are keyed by.
    /// Why:
    /// The read taken again before the removal asks the locks about this tool at this version,
    /// and the version directory's path is the only other thing the copy carries.
    pub(super) name: String,
    /// The version directory's own name,
    /// which is the version a known lock pins.
    pub(super) version: String,
    /// What the copy showed about its own finish at the listing.
    pub(super) finish: WhatTheCopyShows,
    /// The programs a known lock declares for this tool,
    /// empty when no known lock names the tool at all.
    pub(super) bins: Vec<String>,
}

/// What:
/// The version names of one tool directory that stay:
/// its two newest finished versions,
/// every version a known lock pins,
/// and every name the order cannot place against those;
/// with the names of the last kind held apart for the one line a run says.
/// Why:
/// This is the whole keep rule of one tool directory,
/// and it is the one function the `cargo` route already keeps by,
/// so two kinds of version directory cannot come to keep different amounts of a tool.
/// The count is over the finished copies alone,
/// because a name an install is still writing is no version of the tool yet:
/// counting it would let one leftover of a killed install take a place from the copy a tree runs.
/// The answer is read once per directory,
/// so the copies the walk judges are exactly the names this set does not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamesThatStayInOneToolDirectory(tool: ListedVersionDirectories, bins: string[], pinned: Set<string> | undefined): TheNamesThatStay {
///   const present = tool.versions.map((version) => ({ version: version.name, finished: theCopyFinished(join(tool.directory, version.name), version.finish, bins) }));
///   return theNamesThatStay(present, pinned);
/// }
/// ```
fn the_names_that_stay_in_one_tool_directory(
    tool: &ListedVersionDirectories,
    bins: &[String],
    pinned: Option<&BTreeSet<String>>,
) -> TheNamesThatStay {
    // What: one entry per version directory the listing found, with whether its install finished.
    // Why: the keep rule counts finished copies and keeps pinned ones, so it reads exactly these two facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present: PresentVersion[] = [];
    // ```
    let mut present: Vec<PresentVersion> = Vec::new();
    for version in &tool.versions {
        // What: the version directory itself, which is the path the finish question stands at.
        // Why: the programs a lock declares are found below it, so the question is asked of the directory and not of
        //  the name alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(tool.directory, version.name);
        // ```
        let path: PathBuf = tool.directory.join(&version.name);
        // What: whether this copy is one an install finished, read the way the removal reads it.
        // Why: a copy whose finish does not show is no version of the tool, so it takes no place and is judged below
        //  exactly as it was before this rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = theCopyFinished(path, version.finish, bins);
        // ```
        let finished: bool = the_copy_finished(&path, &version.finish, bins);
        present.push(PresentVersion {
            version: version.name.clone(),
            finished,
        });
    }
    // What: the names those copies keep, which is the answer this whole directory is judged by.
    // Why: the caller judges every name this set does not hold, and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theNamesThatStay(present, pinned);
    // ```
    return the_names_that_stay(&present, pinned);
}

/// What:
/// Every version directory under the toolchain root that this walk judges,
/// in the order the walk takes them:
/// tool directories in name order,
/// and each tool's versions newest name first,
/// and the versions of each tool that stay only because the keep rule cannot place them.
/// Why:
/// The tool-level questions below are asked once,
/// here,
/// so the deletions and the two lines about a copy kept for want of a marker and about a name kept for want of an
/// order cannot come to disagree about which copies they are about;
/// and a copy the tool's keep rule leaves out is the only kind any of them is about:
/// a version a known lock pins,
/// one of the tool's two newest finished versions,
/// and a name the order cannot place,
/// stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheWalkJudges = { copies: ACopyTheWalkJudges[]; keptForWantOfAnOrder: AVersionKeptForWantOfAnOrder[] };
/// function theCopiesTheWalkJudges(listed: ListedVersionDirectories[], named: NamedByTheLocks): WhatTheWalkJudges
/// ```
pub(super) struct WhatTheWalkJudges {
    /// The copies this run judges,
    /// in the order the walk takes them,
    /// which the deletion and the line about a copy kept for want of a marker both walk.
    pub(super) copies: Vec<ACopyTheWalkJudges>,
    /// The versions of each tool that stay only because the keep rule cannot place them,
    /// which the line about such a version names and which the deletion never takes.
    pub(super) kept_for_want_of_an_order: Vec<AVersionKeptForWantOfAnOrder>,
}

/// What:
/// The copies this walk judges,
/// and the versions of each tool it keeps only because the keep rule cannot place them.
/// Why:
/// One listing and one set of locks decide both answers,
/// so no line can name a version the same run deletes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCopiesTheWalkJudges(listed: ListedVersionDirectories[], named: NamedByTheLocks): WhatTheWalkJudges
/// ```
pub(super) fn the_copies_the_walk_judges(
    listed: &[ListedVersionDirectories],
    named: &NamedByTheLocks,
) -> WhatTheWalkJudges {
    // What: the copies the walk judges, in the order the walk takes them.
    // Why: the deletion and the line both walk this list, so one order serves both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const judged: ACopyTheWalkJudges[] = [];
    // ```
    let mut judged: Vec<ACopyTheWalkJudges> = Vec::new();
    // What: the versions of each tool that stay only because the keep rule cannot place them.
    // Why: those are kept anyway, so this list changes no decision; it is what the one line a run says is built from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keptForWantOfAnOrder: AVersionKeptForWantOfAnOrder[] = [];
    // ```
    let mut kept_for_want_of_an_order: Vec<AVersionKeptForWantOfAnOrder> = Vec::new();
    // What: the directory names of the release archives of this repository some known lock names.
    // Why: those are judged by the newest-finished rule in `prune_archives`, and a version no lock names must not be
    //  taken from them here, where the rule that keeps their newest copy does not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const publishedHere = new Set([...named.repositoryArchives.keys()].map(installDirName));
    // ```
    let published_here: BTreeSet<String> = named
        .repository_archives
        .keys()
        .map(|id| return install_dir_name(id))
        .collect();
    for tool in listed {
        let name: &str = &tool.name;
        if published_here.contains(name) {
            continue;
        }
        // What: whether a row of a route this build does not know names this directory.
        // Why: a route a newer release added may install a copy per version at the same place, and this build cannot
        //  read that row as naming no copy without risking the versions it installs
        //  (L-4 of the second-pass read of `0.2.7-alpha.30`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (named.unknownRouteDirectories.has(name)) continue;
        // ```
        if named.unknown_route_directories.contains(name) {
            continue;
        }
        // What: whether the tool directory holds a `current` link, which is what an install of a tool this
        //  repository publishes points at the version that runs.
        // Why: such a directory belongs to `prune_archives` and its oldest-copy rule, and a directory no lock names
        //  cannot be judged by that rule, so removing all of its versions would take the one `current` names and
        //  leave the link pointing at a directory that is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lstatSync(join(tool.directory, CURRENT_LINK_NAME), { throwIfNoEntry: false })) continue;
        // ```
        if tool
            .directory
            .join(CURRENT_LINK_NAME)
            .symlink_metadata()
            .is_ok()
        {
            continue;
        }
        // What: a directory name that more than one tool id becomes.
        // Why: two ids that are not the same text can become one directory name
        //  (`install_dir_name` turns `:`, `/` and `@` into `-`), so such a directory could be either tool's,
        //  and a version it holds may be one of them; this walk judges no such directory.
        //  One id that is spelled differently but becomes this name is that tool's, so the copy is judged
        //  (L-1 of the second-pass read of `0.2.7-alpha.30`).
        //  What that leaves open is a directory this build attributes to the one id a known lock spells,
        //  while a tool whose own id is that spelling, and whose row has left every known lock, owns the copies in it;
        //  the command's own answer for a tree no known lock can see is the `--lockfile` file, and the cost here is one
        //  reinstall.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (copies !== undefined && copies.ids.size > 1) continue;
        // ```
        let copies: Option<&NamedCopies> = named.copies.get(name);
        if copies.is_some_and(|found| return found.ids.len() > 1) {
            continue;
        }
        // What: a directory name this build would rewrite, which is no directory name an install of this build made.
        // Why: nothing here can tell what such a name holds, and the version paths below are built from names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (installDirName(name) !== name) continue;
        // ```
        if install_dir_name(name) != name {
            continue;
        }
        // What: the programs a known lock declares for this tool, which the finish question reads.
        // Why: a copy that no longer holds one of them is not finished, so it takes no place among the two newest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bins = copies?.bins ?? [];
        // ```
        let bins: &[String] = match copies {
            Some(found) => found.bins.as_slice(),
            None => &[],
        };
        // What: the versions a known lock pins for this tool, or nothing when no lock names the tool at all.
        // Why: a pinned version stays whatever its age, so the set is read from the same lock read the walk already
        //  made and handed to the rule beside the finished copies. A tool no lock names passes nothing rather than an
        //  empty set, which keeps the same two names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pinned = copies?.versions;
        // ```
        let pinned: Option<&BTreeSet<String>> = match copies {
            Some(found) => Some(&found.versions),
            None => None,
        };
        // What: the version names of this tool that stay, decided once for the whole directory.
        // Why: the copies judged below are exactly the names this set does not hold, so one answer here is the whole
        //  keep rule of the directory and the deletions cannot disagree with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stay = theNamesThatStayInOneToolDirectory(tool, bins, pinned);
        // ```
        let stay: TheNamesThatStay = the_names_that_stay_in_one_tool_directory(tool, bins, pinned);
        // What: whether this tool keeps any name the order cannot place, which the run says one line about.
        // Why: such a name is a folder a person can only remove by hand, and the line is the only thing that says so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stay.cannotOrder.size > 0) keptForWantOfAnOrder.push({ tool: name, versions: stay.cannotOrder });
        // ```
        if !stay.cannot_order.is_empty() {
            kept_for_want_of_an_order.push(AVersionKeptForWantOfAnOrder {
                tool: name.to_string(),
                versions: stay.cannot_order.clone(),
            });
        }
        for version in &tool.versions {
            // What: whether this version is one of the names the tool keeps.
            // Why: a version another tree pins, and one of the tool's two newest finished versions,
            //  are both outside this walk's judgement; only a copy that is neither is judged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (stay.has(version.name)) continue;
            // ```
            if stay.names.contains(&version.name) {
                continue;
            }
            // What: the version directory itself, which is what the removal takes and what a line names.
            // Why: a copy whose install did not finish is kept, because it may be an install running now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(tool.directory, version.name);
            // ```
            let path: PathBuf = tool.directory.join(&version.name);
            judged.push(ACopyTheWalkJudges {
                finish: version.finish.clone(),
                name: name.to_string(),
                version: version.name.clone(),
                path,
                bins: bins.to_vec(),
            });
        }
    }
    return WhatTheWalkJudges {
        copies: judged,
        kept_for_want_of_an_order,
    };
}

/// What:
/// Removes (or,
/// with `dry_run`,
/// lists) every copy `the_copies_the_walk_judges` answers with whose finish shows here and showed at the listing,
/// and that no running process holds.
/// Why:
/// This is the cleanup the version-keyed layout needs for those routes as much as for `cargo-binstall`,
/// and the rule is the one this command already owns:
/// a version any known lock names stays,
/// because that lock may be another tree's and that tree may run it.
/// A version a running process holds stays for the same reason a lock's does:
/// removing it unlinks the files that program is reading.
/// The known locks are read once more immediately before each removal,
/// because a lock written after the read this walk's plan was made from names a copy nothing decided against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneVersionDirectories(copies: ACopyTheWalkJudges[], namedByAllLocks: NamedByTheLocks, locks: KnownLocks, dryRun: boolean, removed: string[], running: WhatTheRunningProcessesHold): void
/// ```
pub(super) fn prune_version_directories(
    copies: &[ACopyTheWalkJudges],
    named_by_all_locks: &NamedByTheLocks,
    locks: &KnownLocks,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
    running: &WhatTheRunningProcessesHold,
) -> Result<(), ToolchainError> {
    for copy in copies {
        // What: the version directory itself, which is what the removal takes.
        // Why: the walk answered it, so nothing about the tool directory is asked again here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = copy.path;
        // ```
        let path: PathBuf = copy.path.clone();
        // What: whether a running process holds this copy.
        // Why: a removal takes the files a running program is reading,
        //  so a copy a process holds is no copy this walk removes, and the next pass judges it again.
        //  The question is asked before the finish questions because a copy that is skipped here is never moved
        //  aside, and moving a copy a process holds aside is the loss this rule prevents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (running.keeps(path)) continue;
        // ```
        if running.keeps(&path) {
            continue;
        }
        // What: the programs a known lock declares for this tool, which the finish question reads.
        // Why: a copy that no longer holds one of them is not finished, so it stays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bins = copy.bins;
        // ```
        let bins: &[String] = &copy.bins;
        // What: whether the copy showed a finished install twice: when this run listed it and now.
        // Why: a copy whose finish showed only now is one an install finished after the listing,
        //  which this command promises never to judge,
        //  and a copy whose finish showed only then is one an install is replacing,
        //  which belongs to that install (L-3 of the second-pass read of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!(copy.finish.theCopyFinished(path, bins) && whatTheCopyShows(path).theCopyFinished(path, bins))) continue;
        // ```
        if !the_copy_finished(&path, &copy.finish, bins)
            || !the_copy_finished(&path, &what_the_copy_shows(&path), bins)
        {
            continue;
        }
        // What: the deletion this site is about, in the name a known lock holds this tool by.
        // Why: the copies a lock's rows name are keyed by the directory's own name, and this version's directory is
        //  what the read below asks about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const about = { path, name: { of: 'the-copy-directorys-name', name: copy.name }, version: copy.version };
        // ```
        let about: TheVersionADeletionWouldTake = TheVersionADeletionWouldTake {
            path: path.clone(),
            name: TheNameALockHoldsItBy::CopyDirectoryName {
                name: copy.name.clone(),
            },
            version: copy.version.clone(),
        };
        // What: whether a known lock names this copy now, which keeps it.
        // Why: the walk judged it by a read taken before this work, and a version a lock names by then is one a tree
        //  may run at any moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (aKnownLockNamesThisNow(locks, namedByAllLocks, about)) continue;
        // ```
        if a_known_lock_names_this_now(locks, named_by_all_locks, &about) {
            continue;
        }
        // What: the facts this run writes into the hidden name it moves the copy aside to.
        // Why: the name is the record of the run, so the sentence about who removes it later is chosen from the
        //  same facts, and this run is its own remover.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remover = here();
        // ```
        let remover: Owner = Owner::here();
        // What: the hidden name this run moves the copy aside to before it unlinks anything inside it.
        // Why: a rename is one step, so a run killed at any instruction leaves that name and not a version
        //  directory part of whose tree is already gone, which no later run judges (L-2 of the second-pass read
        //  of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const takenAside = hiddenSibling(path, REMOVING_PURPOSE, remover);
        // ```
        let taken_aside: PathBuf = hidden_sibling(&path, REMOVING_PURPOSE, remover.clone());
        if !dry_run {
            // What: the one step that takes the copy out of the versions the next scan lists.
            // Why: a copy another prune took first is gone, which is no failure and no deletion of this run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { renameSync(path, takenAside); } catch (error) { if (error.code === 'ENOENT') continue; throw error; }
            // ```
            match fs::rename(&path, &taken_aside) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(after_removing(
                        ToolchainError::failure(format!(
                            "cannot move {} aside to remove it: {error}",
                            shown_in_a_sentence(&path)
                        )),
                        removed,
                    ));
                }
            }
            // What: the removal itself, which may unlink part of the tree before it stops.
            // Why: the copy is under a hidden name now, so a run killed here leaves a name the pass over hidden
            //  names judges, and a removal that fails says what it left and who removes it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { rmSync(takenAside, { recursive: true }); } catch (error) { throw new Error(`cannot remove the copy at ${takenAside} that this run moved aside from ${path}: ${error}; ${whatALaterPruneDoesWithACopyItMovedAside(remover.liveness())}`); }
            // ```
            if let Err(error) = fs::remove_dir_all(&taken_aside) {
                return Err(after_removing(
                    ToolchainError::failure(format!(
                        "cannot remove the copy at {} that this run moved aside from {}: {error}; {}",
                        shown_in_a_sentence(&taken_aside),
                        shown_in_a_sentence(&path),
                        what_a_later_prune_does_with_a_copy_it_moved_aside(remover.liveness())
                    )),
                    removed,
                ));
            }
        }
        removed.push(path);
    }
    return Ok(());
}

/// The copies kept for want of a completion marker,
/// and the one line this command says about each.
mod the_copies_kept_for_want_of_a_marker;

/// Re-exports the copies this walk keeps for want of a marker,
/// which the prune says one line about before it deletes anything.
pub(super) use self::the_copies_kept_for_want_of_a_marker::the_copies_kept_for_want_of_a_marker;
/// Re-exports the line about one of those copies.
pub(super) use self::the_copies_kept_for_want_of_a_marker::the_kept_copy_line;
