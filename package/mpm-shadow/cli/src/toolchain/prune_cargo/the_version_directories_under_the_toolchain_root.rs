//! What:
//! The version directories directly under the toolchain root,
//! which the `archive`,
//! `cargo-git`,
//! `go-install` and `android-sdk` routes install into,
//! and the removal of every one of them no known lock names.
//! Why:
//! Each of those routes installs one copy per version into `<toolchain root>/<tool id>/<version>`,
//! and a tree whose lock stops naming a version never removed the directory:
//! nothing deletes another tree's version,
//! and the walk over `<toolchain root>/cargo` and the newest-only rule for this repository's own release archives
//! never looked here,
//! so a tool a row left kept its bytes and its program for ever (issue 6695).
//! The rule is the one this command already owns:
//! a version any known lock names stays,
//! and the rest goes,
//! which is why no per-scope record is kept anywhere.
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
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ListedVersionDirectories = { name: string; directory: string; versions: ListedVersion[] };
//! type ListedVersion = { name: string; finish: WhatTheCopyShows };
//! function listedVersionDirectories(root: string): ListedVersionDirectories[];  // throws
//! export function pruneVersionDirectories(listed: ListedVersionDirectories[], named: NamedByTheLocks, dryRun: boolean, removed: string[]): void;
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
/// Imports what the known locks say about one tool's copies,
/// and everything the passes of this command read them into.
use super::what_the_known_locks_name::{
    NamedByTheLocks,
    NamedCopies,
};
/// Imports what a failed run says it removed,
/// and the sentence a removal that cannot finish leaves about the name it holds the copy at,
/// chosen by what this run can say about itself.
use super::what_a_failed_run_says_it_removed::{
    after_removing,
    what_a_later_prune_does_with_a_copy_it_moved_aside,
};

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
pub(super) fn what_the_copy_shows(
    directory: &Path,
) -> WhatTheCopyShows {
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
/// Removes (or,
/// with `dry_run`,
/// lists) every version directory under the toolchain root that no known lock names,
/// for the routes that install one copy per version there.
/// Why:
/// This is the cleanup the version-keyed layout needs for those routes as much as for `cargo-binstall`,
/// and the rule is the one this command already owns:
/// a version any known lock names stays,
/// because that lock may be another tree's and that tree may run it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneVersionDirectories(listed: ListedVersionDirectories[], names: NamedByTheLocks, dryRun: boolean, removed: string[]): void
/// ```
pub(super) fn prune_version_directories(
    listed: &[ListedVersionDirectories],
    named: &NamedByTheLocks,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
) -> Result<(), ToolchainError> {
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
        if tool.directory.join(CURRENT_LINK_NAME).symlink_metadata().is_ok() {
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
        //  the command's own answer for a tree no known lock can see is the `--lock` file, and the cost here is one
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
        for version in &tool.versions {
            // What: whether some known lock names this version of this tool.
            // Why: another tree may run it, and this command deletes what no lock names, never what one does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (copies?.versions.has(version.name)) continue;
            // ```
            if copies.is_some_and(|found| return found.versions.contains(&version.name)) {
                continue;
            }
            let bins: &[String] = match copies {
                Some(found) => found.bins.as_slice(),
                None => &[],
            };
            // What: the version directory itself, which is what the removal takes.
            // Why: a copy whose install did not finish is kept, because it may be an install running now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(tool.directory, version.name);
            // ```
            let path: PathBuf = tool.directory.join(&version.name);
            // What: whether the copy showed a finished install twice: when this run listed it and now.
            // Why: a copy whose finish showed only now is one an install finished after the listing,
            //  which this command promises never to judge,
            //  and a copy whose finish showed only then is one an install is replacing,
            //  which belongs to that install (L-3 of the second-pass read of `0.2.7-alpha.31`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!(version.finish.theCopyFinished(path, bins) && whatTheCopyShows(path, version.name).theCopyFinished(path, bins))) continue;
            // ```
            if !the_copy_finished(&path, &version.finish, bins)
                || !the_copy_finished(&path, &what_the_copy_shows(&path), bins)
            {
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
    }
    return Ok(());
}
