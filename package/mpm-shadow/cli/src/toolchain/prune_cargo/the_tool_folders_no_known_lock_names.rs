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
//! The line names the folder and the `--lock` flag,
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
//! function theLine(folder: string, dryRun: boolean): string;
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
/// which is where a crate's own folder sits.
use super::super::cargo_installs::CARGO_NAMESPACE;
/// Imports the link name that says a tool folder is one this repository publishes.
use super::super::cargo_installs::CURRENT_LINK_NAME;
/// Imports the name a tool id becomes as a folder under the toolchain root.
use super::super::layout::install_dir_name;
/// Imports one version directory the crate scan found.
use super::the_rule_that_decides_what_goes::PresentVersion;
/// Imports one tool folder the walk over the root listed.
use super::the_version_directories_under_the_toolchain_root::ListedVersionDirectories;
/// Imports everything the known locks name.
use super::what_the_known_locks_name::NamedByTheLocks;

/// What:
/// The folders under the toolchain root that hold at least one version directory,
/// that no known lock names at all,
/// and that this command's walk judges,
/// in name order.
/// Why:
/// Each of them is a folder where a copy another repository needs can sit unseen,
/// so each earns one line before this run deletes anything.
/// A folder holding no version directory is left out:
/// nothing can be deleted from it,
/// and the empty folder an earlier prune left stays until another install writes into it.
/// The version directories the crate scan and the walk over the root listed are read,
/// never the disk again,
/// so the line names the folders of the same listing the deletions are judged by,
/// and a folder another run created after that listing is neither judged nor named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theToolFoldersNoKnownLockNames(present, listed, named, toolchainRoot): string[] {
///   const found: string[] = [];
///   for (const [crate, versions] of present) {
///     if (versions.length === 0 || named.crates.has(crate)) continue;
///     found.push(join(toolchainRoot, 'cargo', crate));
///   }
///   for (const tool of listed) {
///     if (tool.versions.length === 0) continue;
///     if (named.namesTheToolFolder(tool.name)) continue;
///     // A name this build would rewrite is no folder this walk judges.
///     if (installDirName(tool.name) !== tool.name) continue;
///     // A folder whose `current` link an install wrote is judged by the newest-finished rule, never here.
///     if (existsSync(join(tool.directory, CURRENT_LINK_NAME))) continue;
///     found.push(tool.directory);
///   }
///   return found.sort();
/// }
/// ```
pub(super) fn the_tool_folders_no_known_lock_names(
    present: &BTreeMap<String, Vec<PresentVersion>>,
    listed: &[ListedVersionDirectories],
    named: &NamedByTheLocks,
    toolchain_root: &Path,
) -> Vec<PathBuf> {
    // What: the folders this run found, unsorted, one per tool.
    // Why: the two loops below walk two different listings, and a reader is owed one order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = [];
    // ```
    let mut found: Vec<PathBuf> = Vec::new();
    for (crate_name, versions) in present {
        // What: whether a known lock names this crate at all, in any version.
        // Why: a crate a lock names at another version keeps the versions it names, and its folder is one this
        //  command may judge; the folder of a crate no lock names is the one whose every copy goes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (versions.length === 0 || named.crates.has(crateName)) continue;
        // ```
        if versions.is_empty() || named.crates.contains_key(crate_name) {
            continue;
        }
        // What: the crate's own folder, `<toolchain root>/cargo/<crate>`, which holds its version directories.
        // Why: it is the folder a copy of `cargo-binstall` sits in, so it is the folder a line has to name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found.push(join(toolchainRoot, 'cargo', crateName));
        // ```
        found.push(toolchain_root.join(CARGO_NAMESPACE).join(crate_name));
    }
    for tool in listed {
        // What: the folder's own name, which is the name a lock's id becomes.
        // Why: the three questions below are asked of that name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = tool.name;
        // ```
        let name: &str = &tool.name;
        if tool.versions.is_empty() || named.names_the_tool_folder(name) {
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
        if tool.directory.join(CURRENT_LINK_NAME).symlink_metadata().is_ok() {
            continue;
        }
        found.push(tool.directory.clone());
    }
    found.sort();
    return found;
}

/// What:
/// The one line this command says about a tool folder no known lock names,
/// in the words a person reads before the deletion rather than after it.
/// Why:
/// It names the folder,
/// it says what happens to the copies there that no lock names,
/// and it names the flag that keeps them,
/// with the word a dry run owes its reader: nothing was deleted.
/// It says that no lock this run reads names the folder,
/// never that every copy in the folder goes:
/// a copy an install has not finished stays,
/// and this line is no promise about a particular copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLine(folder: string, dryRun: boolean): string {
///   const happens = dryRun ? 'would be deleted' : 'are deleted';
///   return `mpm-shadow: no lock this run reads names the tool folder ${folder}, so the copies in it that no lock names ${happens}; to keep them, pass \`--lock <the lock of the repository that needs them>\``;
/// }
/// ```
pub(super) fn the_line(
    folder: &Path,
    dry_run: bool,
) -> String {
    // What: the words for what this run does with those copies, which differ between a dry run and a real one.
    // Why: a dry run deletes nothing, and its reader must not be told that something went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const happens = dryRun ? 'would be deleted' : 'are deleted';
    // ```
    let happens: &str = if dry_run {
        "would be deleted"
    } else {
        "are deleted"
    };
    return format!(
        "mpm-shadow: no lock this run reads names the tool folder {}, so the copies in it that no lock names \
         {happens}; to keep them, pass `--lock <the lock of the repository that needs them>`",
        folder.display()
    );
}
