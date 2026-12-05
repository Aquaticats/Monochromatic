//! What:
//! The hidden installs `prune --toolchain` removes,
//! and the ones it cannot judge and only names.
//! Why:
//! A hidden name holds bytes of a tool no version scan lists,
//! so a removal here can cost the only finished copy of a version;
//! the line it prints for a name it cannot judge therefore says what it read there
//! and what deleting that directory would cost.
//! What it read is a completion marker and a program found,
//! which say nothing about what a program does when it starts,
//! so no line concludes that a start of the version works.
//! It sits in a file of its own because the prune next to it is longer than a person reads at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-hidden-installs-it-names.ts
//! export function pruneHiddenSiblings(listed: ListedVersionDirectories[], namedByAllLocks: NamedByTheLocks, locks: KnownLocks, dryRun: boolean, removed: string[]): void;
//! ```

/// Imports the sorted collection the plan of deletions is held in.
use std::collections::BTreeMap;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the hidden names this tool leaves,
/// the question whether their installer ended,
/// the marker that says whether a copy can be published,
/// what a hidden name holds,
/// and why this run can conclude nothing about the run that made one.
use super::super::super::archive_staging::{
    Holds,
    Liveness,
    WhyItCannotBeJudged,
    has_vouched_marker,
    hidden_siblings,
};
/// Imports `ToolchainError` from the toolchain error module.
use super::super::super::error::ToolchainError;
/// Imports the release-archive tools a lock names.
use super::super::super::published_archive::{
    NamedArchive,
    is_finished,
};
/// Imports the known locks this run named,
/// which the read taken again before each deletion walks.
use super::super::super::worktrees::KnownLocks;
/// Imports the read taken again immediately before each deletion,
/// which keeps a hidden copy a lock names by then.
use super::super::the_known_locks_read_again::a_known_lock_names_this_now;
/// Imports the listing type the prune above hands this pass.
use super::super::the_version_directories_under_the_toolchain_root::ListedVersionDirectories;
/// Imports what a failed run leaves behind,
/// the sentence about a copy a prune moved aside,
/// and the listing of the tool directories the prune above took before it read any lock.
use super::super::what_a_failed_run_says_it_removed::{
    after_removing,
    what_a_later_prune_does_with_a_copy_it_moved_aside,
};
/// Imports what the known locks name,
/// in the four shapes this command reads them in,
/// and the name a lock holds one tool by.
use super::super::what_the_known_locks_name::{
    NamedByTheLocks,
    TheNameALockHoldsItBy,
    TheVersionADeletionWouldTake,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What a `prune --toolchain` run read at a hidden name whose installer it cannot judge:
/// no finished copy at all,
/// no completion marker where no program name is known,
/// a completion marker where no program name is known,
/// a finished copy where the version stands finished at its own name,
/// or a finished copy that is the version's only one here.
/// Why:
/// The line says which of these it read,
/// because a marker alone is not a working tool,
/// a version whose own name reads as finished by the same test already holds a copy there,
/// and only the last of them is a copy the version has nowhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatItRead = 'no-finished-copy' | 'no-completion-marker' | 'a-completion-marker-only' | 'a-second-finished-copy' | 'the-versions-only-finished-copy';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WhatItRead {
    /// The directory holds no finished copy,
    /// and a program name is known to look for.
    NoFinishedCopy,
    /// The directory holds no completion marker,
    /// and no known lock names a program to look for.
    NoCompletionMarker,
    /// The directory holds a completion marker,
    /// and no known lock names the program that would finish the copy.
    ACompletionMarkerOnly,
    /// The directory holds a finished copy of the version,
    /// and the version stands finished at its own name.
    ASecondFinishedCopy,
    /// The directory holds a finished copy of the version,
    /// and no finished copy of the version is at its own name.
    TheVersionsOnlyFinishedCopy,
}

/// What:
/// What this run read at the hidden name at `path`,
/// which belongs to `version` of the tool at `directory`.
/// Why:
/// The two questions differ by what the run could read:
/// a program is looked for only when a known lock names one,
/// and the version's own name is read only when the hidden name holds a finished copy,
/// because only then does the answer decide what a deletion costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatItRead(directory: string, path: string, version: string, firstBin: string): WhatItRead {
///   const finished = isFinished(path, firstBin);
///   if (firstBin === '') return finished ? 'a-completion-marker-only' : 'no-completion-marker';
///   if (!finished) return 'no-finished-copy';
///   return isFinished(join(directory, version), firstBin) ? 'a-second-finished-copy' : 'the-versions-only-finished-copy';
/// }
/// ```
fn what_it_read(
    directory: &Path,
    path: &Path,
    version: &str,
    first_bin: &str,
) -> WhatItRead {
    // What: the question that tells a finished install from an unfinished one, asked of the hidden name.
    // Why: with no program name it reads the completion marker alone, which is all any read of that name can say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = isFinished(path, firstBin);
    // ```
    let finished: bool = is_finished(path, first_bin);
    if first_bin.is_empty() {
        // What: no known lock names a program, so the marker is the whole read.
        // Why: the line then says `a completion marker`, never `a finished copy`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return finished ? 'a-completion-marker-only' : 'no-completion-marker';
        // ```
        return if finished {
            WhatItRead::ACompletionMarkerOnly
        } else {
            WhatItRead::NoCompletionMarker
        };
    }
    if !finished {
        // What: no finished copy under the hidden name, which the line says as today.
        // Why: nothing is lost with a directory that holds no finished copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'no-finished-copy';
        // ```
        return WhatItRead::NoFinishedCopy;
    }
    // What: whether the version's own name holds a finished copy, read beside the hidden one.
    // Why: a version that is finished at its name does not need what a deletion would take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isFinished(join(directory, version), firstBin) ? 'a-second-finished-copy' : 'the-versions-only-finished-copy';
    // ```
    return if is_finished(&directory.join(version), first_bin) {
        WhatItRead::ASecondFinishedCopy
    } else {
        WhatItRead::TheVersionsOnlyFinishedCopy
    };
}

/// What:
/// The line `prune --toolchain` prints for a hidden name whose installer it cannot judge,
/// for each of the things that run can have read there.
/// Why:
/// Deleting such a directory by hand is the only way a person clears it,
/// and the line has to say what the deletion costs without claiming a read the run did not make:
/// a marker is not a finished copy,
/// a copy beside a name that holds one too is a second copy of that version,
/// and whether either copy works when it is started is something no line here read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineForANameItCannotJudge(id: string, version: string, path: string, read: WhatItRead): string {
///   const start = `left ${path}: the installer that made it cannot be judged, so it is not removed`;
///   switch (read) {
///     case 'no-finished-copy': return `${start}; it holds no finished copy, so deleting it by hand loses no finished copy, once no install uses it`;
///     case 'no-completion-marker': return `${start}; it holds no completion marker, so deleting it by hand loses no finished copy, once no install uses it`;
///     case 'a-completion-marker-only': return `${start}; it holds a completion marker, but no known lock names the program that would finish a copy of ${id} ${version}, so deleting it by hand loses whatever that name holds, which nothing publishes while its installer cannot be judged`;
///     case 'a-second-finished-copy': return `${start}; it holds a second finished copy of ${id} ${version}, because ${version} holds its completion marker and its program at its name, and deleting it by hand loses that second copy`;
///     case 'the-versions-only-finished-copy': return `${start}; it holds a finished copy of ${id} ${version}, and deleting it by hand loses that copy, which nothing publishes while its installer cannot be judged`;
///   }
/// }
/// ```
fn the_line_for_a_name_it_cannot_judge(
    id: &str,
    version: &str,
    path: &Path,
    read: WhatItRead,
) -> String {
    // What: the two clauses every one of these lines shares.
    // Why: the name, why it stays, and the version differ per line, so only this much is common.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = `left ${path}: the installer that made it cannot be judged, so it is not removed`;
    // ```
    let start: String = format!(
        "left {}: the installer that made it cannot be judged, so it is not removed",
        shown_in_a_sentence(path)
    );
    // What: `match` on the five answers, each of which is a different read of the same directory.
    // Why: a sentence that names a copy the run did not read is the fault this wording exists to avoid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (read) { ... }
    // ```
    return match read {
        WhatItRead::NoFinishedCopy => format!(
            "{start}; it holds no finished copy, so deleting it by hand loses no finished copy, once no install uses it"
        ),
        WhatItRead::NoCompletionMarker => format!(
            "{start}; it holds no completion marker, so deleting it by hand loses no finished copy, once no install uses it"
        ),
        WhatItRead::ACompletionMarkerOnly => format!(
            "{start}; it holds a completion marker, but no known lock names the program that would finish a copy of {id} {version}, so deleting it by hand loses whatever that name holds, which nothing publishes while its installer cannot be judged"
        ),
        WhatItRead::ASecondFinishedCopy => format!(
            "{start}; it holds a second finished copy of {id} {version}, because {version} holds its completion marker and its program at its name, and deleting it by hand loses that second copy"
        ),
        WhatItRead::TheVersionsOnlyFinishedCopy => format!(
            "{start}; it holds a finished copy of {id} {version}, and deleting it by hand loses that copy, which nothing publishes while its installer cannot be judged"
        ),
    };
}

/// What:
/// The line `prune --toolchain` prints for a copy it moved aside to delete when the run that moved it cannot be judged.
/// Why:
/// The copy is the one thing a kill inside a removal can leave,
/// and a name of another process namespace,
/// a name no run can place,
/// or one an earlier shape wrote,
/// is never judged,
/// so a person has to be told which run removes it and what deleting it by hand loses,
/// and that answer is the one the reason this run concluded nothing supports.
/// It is one line,
/// because a person reads it beside the paths the run did delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineForACopyAPruneMovedAside(path: string, why: WhyItCannotBeJudged): string {
///   return `left ${path}: the run that moved it aside to remove it cannot be judged, so it is not removed; ${whatALaterPruneDoesWithACopyItMovedAside({ unknown: why })}`;
/// }
/// ```
fn the_line_for_a_copy_a_prune_moved_aside(
    path: &Path,
    why: WhyItCannotBeJudged,
) -> String {
    return format!(
        "left {}: the run that moved it aside to remove it cannot be judged, so it is not removed; {}",
        shown_in_a_sentence(path),
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(why))
    );
}

/// What:
/// Removes (or,
/// with `dry_run`,
/// lists) every hidden install whose installer has provably ended,
/// except a finished copy whose marker records a digest,
/// for a version some known lock names,
/// and names the ones it cannot judge.
/// Why:
/// A finished copy of a version a lock names can still be published by that version's own install,
/// while an unfinished copy,
/// one whose marker records no digest,
/// or one of a version no lock names will never be used;
/// leaving it would keep a whole tool's bytes for ever.
/// A name whose installer cannot be judged is never removed,
/// and the person is told which path it is,
/// what the run read there,
/// and what deleting it would cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pruneHiddenSiblings(listed: ListedVersionDirectories[], namedByAllLocks: NamedByTheLocks, locks: KnownLocks, dryRun: boolean, removed: string[]): void
/// ```
pub(super) fn prune_hidden_siblings(
    listed: &[ListedVersionDirectories],
    named_by_all_locks: &NamedByTheLocks,
    locks: &KnownLocks,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
) -> Result<(), ToolchainError> {
    // What: every archive row some known lock names, by the directory name the tool id becomes.
    // Why: this pass stands at a directory of that name and asks which rows name the tool there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const every = namedByAllLocks.everyArchive;
    // ```
    let every: &BTreeMap<String, NamedArchive> = &named_by_all_locks.every_archive;
    // What: the tool directories the prune above this file listed before it read any lock,
    //  paired with their names, which is what the pass below reads them as.
    // Why: this pass removes directories for a tool, and a tool directory created after the listing held no hidden name
    //  when the run looked, so the same listing answers both passes and neither lists a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tool of listed) { const id = tool.name; const directory = tool.directory; ... }
    // ```
    for tool in listed {
        // What: the directory's own name, which is the key the pass over hidden names looks a lock up by.
        // Why: a lock spells a rewritten id with characters a directory name cannot hold,
        //  so the directory name and the lock's spelling differ and only this name stands at the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = tool.name;
        // ```
        let id: &str = &tool.name;
        let directory: &Path = &tool.directory;
        let siblings =
            hidden_siblings(directory).map_err(|error| return after_removing(error, removed))?;
        for sibling in siblings {
            // What: what the known locks say about this directory, which is keyed by the directory's own name.
            // Why: a lookup keyed by the lock's spelling missed every id `install_dir_name` rewrites,
            //  so a finished copy of a version a lock names was removed (L-5 of the second-pass read of
            //  `0.2.7-alpha.31`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const archive = every.get(id);
            // ```
            let archive: Option<&NamedArchive> = every.get(id);
            // What: the tool id a line about this directory prints.
            // Why: the directory name is no id, and a line that named it as one would send a person looking for
            //  a plan row that cannot exist; a directory no known lock names prints its own name instead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const namedId = archive?.ids.values().next().value ?? id;
            // ```
            let named_id: &str = match archive.and_then(|named| return named.ids.iter().next()) {
                Some(spelled) => spelled.as_str(),
                None => id,
            };
            let named_version: bool = archive.is_some_and(|named| {
                return named.versions.contains(&sibling.version);
            });
            let first_bin: &str = archive
                .map(|named| return named.first_bin.as_str())
                .unwrap_or("");
            // What: whether this name holds a copy a prune moved aside to delete.
            // Why: that copy was already decided against,
            //  so it is removed once its remover has ended whatever the known locks say,
            //  and a run killed while it removed one leaves nothing that no later run judges
            //  (L-2 of the second-pass read of `0.2.7-alpha.31`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const aCopyAPruneMovedAside = sibling.holds === Holds.Removing;
            // ```
            let a_copy_a_prune_moved_aside: bool = sibling.holds == Holds::Removing;
            match sibling.liveness() {
                Liveness::Running => continue,
                Liveness::Unknown(why) => {
                    // What: what this run read at the name, from the hidden directory and the version's own name.
                    // Why: the line says what was read, and a tool no known lock names gives no program to look for.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const read = whatItRead(directory, sibling.path, sibling.version, firstBin);
                    // ```
                    let read: WhatItRead =
                        what_it_read(directory, &sibling.path, &sibling.version, first_bin);
                    // What: the line about the name this run leaves, which differs for a copy a prune moved aside.
                    // Why: a name a prune wrote says nothing about an installer,
                    //  and a person reading it needs to know which run removes it and what deleting it by hand costs.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const line = aCopyAPruneMovedAside ? theLineForACopyAPruneMovedAside(path, why) : theLineForANameItCannotJudge(namedId, version, path, read);
                    // ```
                    let line: String = if a_copy_a_prune_moved_aside {
                        the_line_for_a_copy_a_prune_moved_aside(&sibling.path, why)
                    } else {
                        the_line_for_a_name_it_cannot_judge(
                            named_id,
                            &sibling.version,
                            &sibling.path,
                            read,
                        )
                    };
                    // What: the crate's notice writer says the line about the name this run leaves
                    //  and drops a write the stream refuses.
                    // Why: the prune goes on to the next name and ends 0, so this line is a notice about
                    //  what stays and must not end the command.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // say(`mpm-shadow: ${line}`);
                    // ```
                    crate::notices::say(&format!("mpm-shadow: {line}"));
                    continue;
                }
                Liveness::Gone => {}
            }
            // What: whether this run leaves the copy for that version's own install to publish or remove.
            // Why: a copy a prune moved aside is no such copy: it was decided against, and a lock that names its version
            //  afterwards is what a later install acts on, not what keeps bytes this run was told to delete.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const keep = !aCopyAPruneMovedAside && namedVersion && isFinished(path, firstBin) && hasVouchedMarker(path);
            // ```
            let keep: bool = !a_copy_a_prune_moved_aside
                && named_version
                && is_finished(&sibling.path, first_bin)
                && has_vouched_marker(&sibling.path);
            if keep {
                continue;
            }
            // What: the deletion this site is about, in the directory name a known lock's archive rows are keyed by.
            // Why: the row's own spelling of the id is not the directory's name wherever a character is rewritten, so
            //  the question is asked by the name that stands at the path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const about = { path: sibling.path, name: { of: 'the-archive-directorys-name', name: id }, version: sibling.version };
            // ```
            let about: TheVersionADeletionWouldTake = TheVersionADeletionWouldTake {
                path: sibling.path.clone(),
                name: TheNameALockHoldsItBy::ArchiveDirectoryName {
                    name: id.to_string(),
                },
                version: sibling.version.clone(),
            };
            // What: whether a known lock names this copy now, which keeps it.
            // Why: a lock whose row arrives after the read this pass's plan was made from names a copy nothing
            //  decided against, and this pass deletes directories.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (aKnownLockNamesThisNow(locks, namedByAllLocks, about)) continue;
            // ```
            if a_known_lock_names_this_now(locks, named_by_all_locks, &about) {
                continue;
            }
            if !dry_run {
                let result: std::io::Result<()> = if sibling.path.is_dir() {
                    fs::remove_dir_all(&sibling.path)
                } else {
                    fs::remove_file(&sibling.path)
                };
                match result {
                    Ok(()) => {}
                    Err(error) if error.kind() == ErrorKind::NotFound => {}
                    Err(error) => {
                        return Err(after_removing(
                            ToolchainError::failure(format!(
                                "cannot remove the hidden install at {}: {error}",
                                shown_in_a_sentence(&sibling.path)
                            )),
                            removed,
                        ));
                    }
                }
            }
            removed.push(sibling.path);
        }
    }
    return Ok(());
}
