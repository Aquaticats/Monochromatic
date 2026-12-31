//! What:
//! The read of every known lock:
//! the order the files are read in,
//! one lock's answer,
//! and the answer of every lock together.
//! Why:
//! The read the plan is made from and the read taken again before each deletion walk one list,
//! and the second asks one lock at a time whether it names the version about to go,
//! so one file holds the order,
//! the read of one lock and the fold of them all,
//! and neither read can come to walk another list.
//! A caller imports from `what_the_known_locks_name` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-read-of-every-known-lock.ts
//! export function theLocksInTheOrderThisRunReadsThem(discovered: string[], explicit: string[]): [string, boolean][];
//! export function whatOneLockNames(file: string, namedByTheCaller: boolean): NamedByTheLocks | undefined;  // throws
//! export function namedByAll(discovered: string[], explicit: string[]): NamedByTheLocks;  // throws
//! ```

/// Imports the sorted collections one lock's rows are gathered into.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a lock another run moved on from one this run may not read.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`:
/// the borrowed path one lock is read at,
/// and the owned paths the read is asked about.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports the name a tool id becomes as a directory under the toolchain root.
use super::super::super::layout::install_dir_name;
/// Imports the release archives one lock names,
/// which the pass over hidden names and the archive pass read.
use super::super::super::published_archive::{
    NamedArchive,
    every_archive_named,
    named_archives,
};
/// Imports what tells a lock that is not there from one that is there and cannot be read through,
/// and the shape of a lock the run could not read.
use super::super::super::worktrees::{
    KnownLocks,
    UnreadableLock,
    the_state_of_a_lock_that_is_there_and_cannot_be_read_through,
};
/// Imports the refusal a lock whose row this build cannot read earns,
/// which runs before any of the four readers below reads a row of the same text.
use super::super::a_row_of_a_lock_this_build_cannot_read::the_row_this_build_cannot_read;
/// Imports the crate versions one lock's text names.
use super::named_versions;
/// Imports the four shapes one lock's rows are read into,
/// and the copies one lock's rows of the routes that install one copy per version name.
use super::{
    NamedByTheLocks,
    NamedCopies,
    TheCopiesOneLockNames,
    named_copies,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The pairs of one known lock and whether the caller named it,
/// in the order this run reads them:
/// every lock of a recorded folder,
/// then each file given with `--lockfile`.
/// Why:
/// The read of the plan and the read taken again before each deletion both walk one list of files,
/// and a lock the caller named is the one list's entry whose absence may not be read as naming nothing,
/// so the order and the flag are built here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLocksInTheOrderThisRunReadsThem(discovered: string[], explicit: string[]): [string, boolean][] {
///   return [...discovered.map((file) => [file, false]), ...explicit.map((file) => [file, true])];
/// }
/// ```
pub(crate) fn the_locks_in_the_order_this_run_reads_them<'a>(
    discovered: &'a [PathBuf],
    explicit: &'a [PathBuf],
) -> Vec<(&'a PathBuf, bool)> {
    // What: one entry per lock of a recorded folder, which a caller did not name.
    // Why: a lock that is gone by the time it is read is one another run moved on, and it names none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locksToRead: [string, boolean][] = discovered.map((file) => [file, false]);
    // ```
    let mut locks_to_read: Vec<(&PathBuf, bool)> =
        discovered.iter().map(|file| return (file, false)).collect();
    // What: one entry per file the caller named with `--lockfile`, which may not be missing.
    // Why: a file that said what to keep cannot be read as keeping nothing, so the read refuses it instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // locksToRead.push(...explicit.map((file) => [file, true]));
    // ```
    locks_to_read.extend(explicit.iter().map(|file| return (file, true)));
    // What: every lock in the order this run reads them, which is what the caller walks.
    // Why: one order for both reads, so a person reading two logs of the same run can compare them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return locksToRead;
    // ```
    return locks_to_read;
}

/// What:
/// What one known lock names,
/// in the four shapes the cleanup reads,
/// or nothing when a lock no caller named is not there,
/// or the refusal of a lock this run cannot read.
/// Why:
/// The two lists differ in what an absent file means.
/// A lock of a recorded folder may be gone by the time it is read (another run moved it on),
/// so a missing one names none.
/// A lock the caller named with `--lockfile` may not be missing:
/// reading it as naming nothing would let this deletion command delete the version it names,
/// so the refusal is raised where the file is read,
/// never by a check that runs before the read,
/// which a concurrent rename can outrun.
/// The read of the plan folds every lock's answer together and the read taken again before a deletion asks one
/// lock at a time whether it names the version,
/// so one function answers both and the second read cannot come to read a lock the first did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatOneLockNames(file: string, namedByTheCaller: boolean): NamedByTheLocks | undefined  // throws
/// ```
pub(crate) fn what_one_lock_names(
    file: &Path,
    named_by_the_caller: bool,
) -> Result<Option<NamedByTheLocks>, ToolchainError> {
    // What: this lock's text, or nothing when a lock no caller named is not there, or the refusal it earns.
    // Why: every reader below reads this one text, and a file that is gone names no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readTheLock(file, namedByTheCaller);
    // ```
    let text: String = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound && !named_by_the_caller => {
            // What: the same answer for a path that is not there and for a path that is there and cannot be read
            //  through, which is a lock behind a symbolic link whose target is missing.
            // Why: this command deletes directories, and a lock that is there may name the version it would
            //  delete, so the second state refuses the run and says which file it is and why, where the first
            //  one names nothing (the second-pass read of `0.2.7-alpha.28`, M1).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = theStateOfALockThatIsThereAndCannotBeReadThrough(file, error);
            // if (!state) continue;
            // throw new Error(`the lock ${file} ${state}; nothing was deleted`);
            // ```
            let Some(state) =
                the_state_of_a_lock_that_is_there_and_cannot_be_read_through(file, &error)
            else {
                // What: a lock that is not there at all names nothing, which is the answer this read gives.
                // Why: another run moved that lock on, so nothing here may be deleted on its silence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return Ok(None);
            };
            // What: the same refusal a lock the folder record could not name prints: the file, what is wrong with
            //  it, that nothing was deleted, and what a person does about it.
            // Why: one state read one way in two places is a sentence a person learns once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(theUnreadableLockRefusal({ file, state, remedy: '...' }));
            // ```
            let refusal: UnreadableLock = UnreadableLock {
                    file: file.to_path_buf(),
                    state,
                    remedy: "check where the link points and put its target back, or replace the link with the lock \
                             itself"
                        .to_string(),
                };
            return Err(ToolchainError::failure(refusal.refusal()));
        }
        Err(error) if named_by_the_caller => {
            return Err(ToolchainError::failure(format!(
                "the --lockfile file {} cannot be read: {error}; nothing was deleted",
                shown_in_a_sentence(file)
            )));
        }
        Err(error) => {
            // What: the refusal for a lock whose bytes this run may not read, with the remedy that fits its state.
            // Why: a folder where the lock belongs, a loop of links and a file this account may not read ask three
            //  different things of a person, and a refusal that named none of them left its reader with nothing to
            //  do (F4 of the second-pass read of `0.2.7-alpha.29`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`cannot read the lock ${file}: ${error}; nothing was deleted; ${theRemedyForALockThatCannotBeRead(error)}`);
            // ```
            return Err(ToolchainError::failure(format!(
                "cannot read the lock {}: {error}; nothing was deleted; {}",
                shown_in_a_sentence(file),
                super::super::super::manager_installs::the_remedy_for_a_lock_that_cannot_be_read(
                    &error
                )
            )));
        }
    };
    return Ok(Some(what_a_locks_text_names(&text, file)?));
}

/// What:
/// What a lock's text names in the four shapes the cleanup reads.
/// Why:
/// A recorded lock snapshot names versions without a file on disk,
/// and the text reader is the one place that parses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatALocksTextNames(text: string, file: string): NamedByTheLocks
/// ```
pub(crate) fn what_a_locks_text_names(
    text: &str,
    file: &Path,
) -> Result<NamedByTheLocks, ToolchainError> {
    let mut named: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut archives: BTreeMap<String, NamedArchive> = BTreeMap::new();
    let mut every_archive: BTreeMap<String, NamedArchive> = BTreeMap::new();
    let mut copies: BTreeMap<String, NamedCopies> = BTreeMap::new();
    let mut unknown_route_directories: BTreeSet<String> = BTreeSet::new();
    // What: the refusal a lock whose row this build cannot read earns, raised before any of the four readers
    //  below reads a row of it.
    // Why: each of those readers asks a row for its `route`, gets nothing back from a row that is not an object
    //  and skips it, so the tool it installs is judged as a tool no lock names and the walk over the toolchain
    //  root removes every finished copy of it, the version the lock asks for among them; the owner answered on
    //  2026-11-15 that a damaged row makes the whole file unreadable and is named
    //  (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`, lines 30 to 32), and this
    //  command deletes directories, so one read of the rows stops the run before it judges anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unreadable = theRowThisBuildCannotRead(text, file);
    // if (unreadable) throw new Error(`${unreadable.message}; nothing was deleted; ${theRemedyForALockThatIsNotALock(file)}`);
    // ```
    if let Err(refusal) = the_row_this_build_cannot_read(text, &file.display().to_string()) {
        return Err(ToolchainError::failure(format!(
            "{}; nothing was deleted; {}",
            refusal.text(),
            super::super::super::manager_installs::the_remedy_for_a_lock_that_is_not_a_lock(file)
        )));
    }
    // What: the crate versions this lock's text names, or the refusal a text this release cannot read earns.
    // Why: a lock caught between create and write, a folder where the file belongs and a text of merge markers are
    //  all states a person repairs, and a refusal that named none of them left its reader with a sentence that said
    //  nothing was deleted and no way to mend it (F4 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let versions; try { versions = namedVersions(text, file); } catch (error) { throw new Error(`${error.message}; nothing was deleted; ${theRemedyForALockThatIsNotALock(file)}`); }
    // ```
    let versions_of_each_crate: BTreeMap<String, BTreeSet<String>> =
        match named_versions(text, &file.display().to_string()) {
            Ok(versions) => versions,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "{}; nothing was deleted; {}",
                    error.text(),
                    super::super::super::manager_installs::the_remedy_for_a_lock_that_is_not_a_lock(
                        file
                    )
                )));
            }
        };
    for (crate_name, versions) in versions_of_each_crate {
        named.entry(crate_name).or_default().extend(versions);
    }
    // What: the release archives this lock's text names, with the same refusal and remedy for a text that is not a
    //  lock.
    // Why: the same file is read by the same command, so one state earns the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let namedArchiveTools; try { namedArchiveTools = namedArchives(text, file); } catch (error) { throw new Error(`${error.message}; nothing was deleted; ${remedy}`); }
    // ```
    let named_archive_tools: BTreeMap<String, NamedArchive> =
        match named_archives(text, &file.display().to_string()) {
            Ok(found) => found,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "{}; nothing was deleted; {}",
                    error.text(),
                    super::super::super::manager_installs::the_remedy_for_a_lock_that_is_not_a_lock(
                        file
                    )
                )));
            }
        };
    for (id, archive) in named_archive_tools {
        let slot: &mut NamedArchive = archives.entry(id).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
    }
    for (id, archive) in every_archive_named(text) {
        // What: the slot of the directory the id becomes, which is the name the pass over hidden names looks up.
        // Why: that pass stands at `<toolchain root>/<install dir name>` and asks this map about that name,
        //  so a slot keyed by the lock's spelling answers nothing for every id `install_dir_name` rewrites
        //  (L-5 of the second-pass read of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = everyArchive.get(installDirName(id)) ?? new NamedArchive();
        // ```
        let slot: &mut NamedArchive = every_archive.entry(install_dir_name(&id)).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
        // What: the spelling this lock writes, carried beside the directory name the slot is keyed by.
        // Why: a line about that directory prints an id a person can look up in a plan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slot.ids = new Set([...slot.ids, ...archive.ids]);
        // ```
        slot.ids.extend(archive.ids);
    }
    // What: the copies this lock's text names, and the directory names its rows of a route this build does not
    //  know name.
    // Why: a row of an unknown route is no row this cleanup may judge, so the folder it names is kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = namedCopies(text, file);
    // for (const [directoryName, found] of read.copies) { ... }
    // unknownRouteDirectories.add(...read.unknownRouteDirectories);
    // ```
    let read: TheCopiesOneLockNames = named_copies(text, &file.display().to_string())?;
    for (directory_name, found) in read.copies {
        let slot: &mut NamedCopies = copies.entry(directory_name).or_default();
        // What: every id this lock spells the directory name through, kept as written.
        // Why: two ids that are not the same text can become one directory name, and a directory reached that way
        //  is no single tool's to judge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slot.ids.add(...found.ids);
        // ```
        slot.ids.extend(found.ids);
        slot.versions.extend(found.versions);
        for bin in found.bins {
            if !slot.bins.contains(&bin) {
                slot.bins.push(bin);
            }
        }
    }
    unknown_route_directories.extend(read.unknown_route_directories);
    // What: what this one lock names, in the four shapes the cleanup asks about.
    // Why: the caller folds it into the answer of every other lock, or asks it whether it names one version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { crates: named, repositoryArchives: archives, everyArchive, copies, unknownRouteDirectories };
    // ```
    return Ok(NamedByTheLocks {
        crates: named,
        repository_archives: archives,
        every_archive,
        copies,
        unknown_route_directories,
        ..NamedByTheLocks::default()
    });
}

/// What:
/// `from`'s rows added to `into`'s.
/// Why:
/// The read of the plan is the answer of every lock together,
/// so each lock's answer is folded into one as it is read;
/// the two fields that are one value per tool rather than a set take the later lock's answer,
/// which is what one read of the whole list gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeWhatOneLockNames(into: NamedByTheLocks, from: NamedByTheLocks): void {
///   for (const [crate, versions] of from.crates) for (const version of versions) into.crates.get(crate)?.add(version) ?? into.crates.set(crate, new Set(versions));
///   for (const [id, archive] of from.repositoryArchives) { const slot = into.repositoryArchives.get(id) ?? { versions: new Set(), firstBin: '', ids: new Set() }; for (const version of archive.versions) slot.versions.add(version); slot.firstBin = archive.firstBin; into.repositoryArchives.set(id, slot); }
///   for (const [name, archive] of from.everyArchive) { const slot = into.everyArchive.get(name) ?? { versions: new Set(), firstBin: '', ids: new Set() }; for (const version of archive.versions) slot.versions.add(version); slot.firstBin = archive.firstBin; for (const id of archive.ids) slot.ids.add(id); into.everyArchive.set(name, slot); }
///   for (const [name, found] of from.copies) { const slot = into.copies.get(name) ?? { ids: new Set(), versions: new Set(), bins: [] }; for (const id of found.ids) slot.ids.add(id); for (const version of found.versions) slot.versions.add(version); for (const bin of found.bins) if (!slot.bins.includes(bin)) slot.bins.push(bin); into.copies.set(name, slot); }
///   for (const name of from.unknownRouteDirectories) into.unknownRouteDirectories.add(name);
/// }
/// ```
fn merge_what_one_lock_names(
    into: &mut NamedByTheLocks,
    from: NamedByTheLocks,
) {
    for (crate_name, versions) in from.crates {
        into.crates.entry(crate_name).or_default().extend(versions);
    }
    for (id, archive) in from.repository_archives {
        let slot: &mut NamedArchive = into.repository_archives.entry(id).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
    }
    for (name, archive) in from.every_archive {
        let slot: &mut NamedArchive = into.every_archive.entry(name).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
        slot.ids.extend(archive.ids);
    }
    for (directory_name, found) in from.copies {
        let slot: &mut NamedCopies = into.copies.entry(directory_name).or_default();
        slot.ids.extend(found.ids);
        slot.versions.extend(found.versions);
        for bin in found.bins {
            if !slot.bins.contains(&bin) {
                slot.bins.push(bin);
            }
        }
    }
    into.unknown_route_directories
        .extend(from.unknown_route_directories);
}

/// What:
/// The cargo versions and the release-archive tools every lock the two lists give names.
/// Why:
/// The version cleanup and the retirement of a manager install judge an install by one list of locks,
/// so a version one of them keeps and the other deletes cannot be the drift that makes one run undo another's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedByAll(discovered: string[], explicit: string[]): NamedByTheLocks  // throws
/// ```
pub(crate) fn named_by_all(
    discovered: &[PathBuf],
    explicit: &[PathBuf],
) -> Result<NamedByTheLocks, ToolchainError> {
    // What: the answer every lock together gives, which each lock's own answer is folded into.
    // Why: the passes below read one map per route, and a lock that names nothing leaves the maps as they were.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named: NamedByTheLocks = { crates: new Map(), repositoryArchives: new Map(), everyArchive: new Map(), copies: new Map(), unknownRouteDirectories: new Set() };
    // ```
    let mut named: NamedByTheLocks = NamedByTheLocks::default();
    for (file, named_by_the_caller) in
        the_locks_in_the_order_this_run_reads_them(discovered, explicit)
    {
        // What: what this lock names, or nothing for a lock another run moved on, or the refusal it earns.
        // Why: one lock that cannot be read stops the whole read, because this command deletes directories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = whatOneLockNames(file, namedByTheCaller);
        // if (read === undefined) continue;
        // ```
        let Some(read): Option<NamedByTheLocks> = what_one_lock_names(file, named_by_the_caller)?
        else {
            continue;
        };
        merge_what_one_lock_names(&mut named, read);
    }
    // What: every lock's answer together, which is what the passes of this command judge by.
    // Why: the caller asks one map per route, and this is the one place the maps are complete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return named;
    // ```
    return Ok(named);
}

/// What:
/// The answer every known lock of `locks` gives,
/// including the recorded rows of folders whose own lock cannot be read.
/// Why:
/// One list of locks decides both version cleanup and manager retirement,
/// and a missing folder's recorded versions come from the record rather than a file.
///
pub(crate) fn named_by_known_locks(locks: &KnownLocks) -> Result<NamedByTheLocks, ToolchainError> {
    let mut named: NamedByTheLocks = named_by_all(&locks.discovered, &locks.explicit)?;
    for recorded in &locks.recorded {
        let read: NamedByTheLocks = what_a_locks_text_names(&recorded.text, &recorded.file)?;
        merge_what_one_lock_names(&mut named, read);
    }
    return Ok(named);
}
