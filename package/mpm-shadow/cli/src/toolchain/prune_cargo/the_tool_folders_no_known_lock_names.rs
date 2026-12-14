//! What:
//! The tool folders under this account's toolchain root that no known lock names at all,
//! and the one line this command says about each of them before it deletes anything.
//! Why:
//! The toolchain root is one per account,
//! so a repository whose lock is none of the locks a run reads can install finished copies into the same folder a
//! checkout it never sees prunes,
//! and that run deletes them in silence:
//! a dry run's paths are its only word,
//! and a real run prints the paths it deleted and nothing before them.
//! A person who is not watching the dry run therefore learns what went only after it went.
//! The line names the folder and the `--lockfile` flag,
//! which is the answer this command already has for a tree git does not list,
//! and it is keyed to the folder rather than to a copy:
//! a copy that sits in a folder some lock names at another version is not named by it,
//! which the README says in plain words beside the verb.
//! It changes no decision:
//! what this command deletes is what it deleted before this file existed.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function theToolFoldersNoKnownLockNames(present: Map<string, PresentVersion[]>, listed: ListedVersionDirectories[], named: NamedByTheLocks, toolchainRoot: string): string[];
//! function theLine(folder: string): string;
//! ```

/// Imports the sorted collection the cargo namespace is scanned into.
use std::collections::BTreeMap;
/// Imports what this file uses from `std::path`:
/// the folder it names,
/// and the toolchain root it builds a cargo folder from.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the name of the folder the `cargo-binstall` route installs into,
/// which is where a crate's own folder sits,
/// and the link name that says a tool folder is one this repository publishes.
use super::super::cargo_installs::{
    CARGO_NAMESPACE,
    CURRENT_LINK_NAME,
};
/// Imports the name a tool id becomes as a folder under the toolchain root.
use super::super::layout::install_dir_name;
/// Imports one version directory the crate scan found.
use super::the_rule_that_decides_what_goes::PresentVersion;
/// Imports one tool folder the walk over the root listed,
/// and the question whether a copy in it is one an install finished.
use super::the_version_directories_under_the_toolchain_root::{
    ListedVersionDirectories,
    the_copy_finished,
    what_the_copy_shows,
};
/// Imports everything the known locks name,
/// whose `copies` map holds the programs a tool's own copy has to carry.
use super::what_the_known_locks_name::NamedByTheLocks;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The folders under the toolchain root that hold a copy this command judges finished,
/// that no known lock names at all,
/// and that this command's walk judges,
/// the crate folders first and then the tool folders,
/// each of the two in name order.
/// Why:
/// Each of them is a folder where a copy another repository needs can sit unseen,
/// so each earns one line before this run deletes anything,
/// and the line says a copy there can be lost:
/// a folder holding no copy this run judges finished is left out,
/// because the line would be false about it.
/// The crate scan and the listing of the root are read,
/// never the disk again beyond the two questions the walk itself asks of a copy's finish,
/// so the line names the folders of the same listing the deletions are judged by,
/// and a folder another run created after that listing is neither judged nor named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theToolFoldersNoKnownLockNames(present, listed, named, toolchainRoot): string[] {
///   const fromTheCrateScan: string[] = [];
///   const fromTheListing: string[] = [];
///   for (const [crate, versions] of present) {
///     if (!versions.some((version) => version.finished) || named.crates.has(crate)) continue;
///     fromTheCrateScan.push(join(toolchainRoot, 'cargo', crate));
///   }
///   for (const tool of listed) {
///     const bins = named.copies.get(tool.name)?.bins ?? [];
///     const anyFinished = tool.versions.some((version) => theCopyIsFinished(join(tool.directory, version.name), version.finish, bins));
///     if (!anyFinished || named.namesTheToolFolder(tool.name)) continue;
///     // A name this build would rewrite is no folder this walk judges.
///     if (installDirName(tool.name) !== tool.name) continue;
///     // A folder whose `current` link an install wrote is judged by the newest-finished rule, never here.
///     if (existsSync(join(tool.directory, CURRENT_LOCK_NAME))) continue;
///     fromTheListing.push(tool.directory);
///   }
///   return [...fromTheCrateScan.sort(), ...fromTheListing.sort()];
/// }
/// ```
pub(super) fn the_tool_folders_no_known_lock_names(
    present: &BTreeMap<String, Vec<PresentVersion>>,
    listed: &[ListedVersionDirectories],
    named: &NamedByTheLocks,
    toolchain_root: &Path,
) -> Vec<PathBuf> {
    // What: the crate folders this run found, unsorted, one per crate.
    // Why: the crate scan and the listing of the root are two walks, and a reader is owed one order per walk rather
    //  than a sort that mixes them: the crate versions are deleted before the version directories are, so the lines
    //  follow the order the work happens in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromTheCrateScan: string[] = [];
    // ```
    let mut from_the_crate_scan: Vec<PathBuf> = Vec::new();
    // What: the tool folders the listing of the root found, unsorted, one per folder.
    // Why: the second half of the same order, sorted and put after the crate folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromTheListing: string[] = [];
    // ```
    let mut from_the_listing: Vec<PathBuf> = Vec::new();
    for (crate_name, versions) in present {
        // What: whether any version of this crate read as finished when the crate scan listed it.
        // Why: the crate scan removes every version of a crate no lock names, but the line's own words are about a
        //  copy that can be lost, and a crate whose only version is a copy an install has not finished has none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!versions.some((version) => version.finished)) continue;
        // ```
        if !versions.iter().any(|version| return version.finished) {
            continue;
        }
        // What: whether a known lock names this crate at all, in any version.
        // Why: a crate a lock names at another version keeps the versions it names, and its folder is one this
        //  command may judge; the folder of a crate no lock names is the one whose every copy goes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (named.crates.has(crateName)) continue;
        // ```
        if named.crates.contains_key(crate_name) {
            continue;
        }
        // What: the crate's own folder, `<toolchain root>/cargo/<crate>`, which holds its version directories.
        // Why: it is the folder a copy of `cargo-binstall` sits in, so it is the folder a line has to name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found.push(join(toolchainRoot, 'cargo', crateName));
        // ```
        from_the_crate_scan.push(toolchain_root.join(CARGO_NAMESPACE).join(crate_name));
    }
    for tool in listed {
        // What: the folder's own name, which is the name a lock's id becomes.
        // Why: the questions below are asked of that name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = tool.name;
        // ```
        let name: &str = &tool.name;
        // What: whether any known lock names this folder at all, in any version and through any row.
        // Why: a folder a lock names is one this run may keep copies in, and the line is for the folders no lock
        //  speaks for; asking this first also spares the two reads of a copy's finish for every named folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (named.namesTheToolFolder(name)) continue;
        // ```
        if named.names_the_tool_folder(name) {
            continue;
        }
        // What: whether this build would spell the folder's name differently from an id it maps.
        // Why: the walk judges no such folder, because it cannot tell which tool owns the copies in it, so nothing
        //  is deleted from it and no line is owed for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (installDirName(name) !== name) continue;
        // ```
        if install_dir_name(name) != name {
            continue;
        }
        // What: whether the folder holds the `current` link an install of a tool this repository publishes writes.
        // Why: the walk judges no copy in such a folder, so nothing is deleted from it and no line is owed for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (existsSync(join(tool.directory, CURRENT_LINK_NAME))) continue;
        // ```
        if tool
            .directory
            .join(CURRENT_LINK_NAME)
            .symlink_metadata()
            .is_ok()
        {
            continue;
        }
        // What: the programs a known lock declares for this tool, which one question above a copy's finish reads.
        // Why: the walk keeps a copy that does not hold the program a lock names, so a folder holding only such a copy
        //  is no folder this run deletes anything from. It is empty here, because no lock named this folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bins: string[] = named.copies.get(name)?.bins ?? [];
        // ```
        let bins: &[String] = match named.copies.get(name) {
            Some(found) => found.bins.as_slice(),
            None => &[],
        };
        // What: whether the copy showed its own finish the same way twice,
        //  once when this run listed the folder and once now.
        // Why: the walk reads a copy's finish at both moments and deletes only a copy that showed it at both, so a
        //  copy that reached its finish after the listing is one this run may not judge, and the line must not claim
        //  that it can be lost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const anyFinished = tool.versions.some((version) => { const path = join(tool.directory, version.name); return theCopyFinished(path, version.finish, bins) && theCopyFinished(path, whatTheCopyShows(path), bins); });
        // ```
        let any_finished: bool = tool.versions.iter().any(|version| {
            // What: the copy's own path, which both finish reads stand at.
            // Why: the walk builds it the same way, so the two questions are asked of one directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(tool.directory, version.name);
            // ```
            let path: PathBuf = tool.directory.join(&version.name);
            return the_copy_finished(&path, &version.finish, bins)
                && the_copy_finished(&path, &what_the_copy_shows(&path), bins);
        });
        if !any_finished {
            continue;
        }
        from_the_listing.push(tool.directory.clone());
    }
    // What: each half in name order, the crate folders before the tool folders.
    // Why: one order a person can read, and the order the deletions happen in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fromTheCrateScan.sort(); fromTheListing.sort(); return [...fromTheCrateScan, ...fromTheListing];
    // ```
    from_the_crate_scan.sort();
    from_the_listing.sort();
    // What: the two halves as one list, which is what this function answers with.
    // Why: the caller says one line per folder in the order it is given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...fromTheCrateScan, ...fromTheListing];
    // ```
    let mut found: Vec<PathBuf> = from_the_crate_scan;
    found.extend(from_the_listing);
    return found;
}

/// What:
/// The one line this command says about a tool folder no known lock names,
/// in the words a person reads before the deletion rather than after it.
/// Why:
/// It names the folder,
/// it says what that state puts at risk,
/// and it names the flag that answers it.
/// It says a copy there can be deleted and never that every copy there goes,
/// because this line is keyed to the folder and not to a copy:
/// a copy that an install has not finished stays,
/// and a copy in a folder some lock names at another version is not covered by this line at all.
/// A real run and a dry run say the same words,
/// because the state they report is the same one,
/// and a dry run's own `would delete` lines are what says nothing went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLine(folder: string): string {
///   return `chromapm: no lock this run reads names the tool folder ${folder}, so a copy in it that only another repository's lock names can be deleted; \`--lockfile <the lock of that repository>\` keeps it`;
/// }
/// ```
pub(super) fn the_line(folder: &Path) -> String {
    return format!(
        "chromapm: no lock this run reads names the tool folder {}, so a copy in it that only another \
         repository's lock names can be deleted; `--lockfile <the lock of that repository>` keeps it",
        shown_in_a_sentence(folder)
    );
}
