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
//! A tool directory this repository publishes is not judged here at all:
//! its `current` link names the version that runs,
//! and `published_archive.rs` decides it by the newest-finished rule when a known lock names it.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pruneVersionDirectories(scope: Scope, names: Map<string, NamedCopies>, repositoryArchives: Map<string, NamedArchive>, dryRun: boolean, removed: string[]): void;
//! function theCopyFinished(directory: string, version: string, bins: string[]): boolean;
//! function anyExecutableIn(directory: string): boolean;
//! ```

/// Imports the sorted collection the copies some known lock names are held in.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this file uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the question whether a copy carries the completion marker an archive install writes last.
use super::super::archive_staging::has_complete_marker;
/// Imports the link name that says a tool directory is one this repository publishes.
use super::super::cargo_installs::CURRENT_LINK_NAME;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the name a tool id becomes as a directory under the toolchain root,
/// and the bounded search for one program below a directory.
use super::super::layout::{
    find_bin_under,
    install_dir_name,
    is_executable,
};
/// Imports the release-archive tools a known lock names,
/// the question whether an archive copy finished,
/// and the version directories one tool has.
use super::super::published_archive::{
    NamedArchive,
    is_finished,
    version_names,
};
/// Imports the scope whose toolchain root this walk reads.
use super::super::scope::Scope;
/// Imports what the known locks say about one tool's copies.
use super::what_the_known_locks_name::NamedCopies;
/// Imports what a failed run says it removed.
use super::what_a_failed_run_says_it_removed::partly_removed;

/// Imports every tool directory under the toolchain root,
/// which the prune lists once for this walk and the one over hidden names.
use super::the_prune_itself::tool_directories;

/// What:
/// Whether `directory` holds an executable file directly,
/// which is what a route that writes one program per version leaves in the directory it was given.
/// Why:
/// A Go install names no program in a lock an earlier build wrote,
/// and an Android copy's program name is the lock's to say;
/// where no lock names one,
/// an executable in the directory the install was given is the proof that the install wrote something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyExecutableIn(directory: string): boolean {
///   for (const entry of readDir(directory)) if (isExecutable(entry)) return true;
///   return false;
/// }
/// ```
fn any_executable_in(directory: &Path) -> bool {
    let Ok(entries) = fs::read_dir(directory) else {
        return false;
    };
    for entry in entries.flatten() {
        // What: one entry's path, asked whether it is an executable file.
        // Why: the route's programs are executables, and a directory or a data file of the same name is not one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isExecutable(entry.path())) return true;
        // ```
        if is_executable(&entry.path()) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether the copy at `directory` is one an install finished,
/// judged by the shape that install left:
/// a release archive or a build from a Git source writes the completion marker last,
/// an Android install publishes `cmdline-tools/<version>` before it runs the package step,
/// and a Go install is finished when its `bin` directory holds the programs `go` wrote there.
/// Why:
/// A copy whose install is still running belongs to that install,
/// so a walk that removed it would take the bytes another command is publishing;
/// and each route's finish is written by a different last step,
/// because none of them can write an archive's marker.
/// A copy that matches no shape is kept:
/// nothing here can tell it from one an older release left half-written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCopyFinished(directory: string, version: string, bins: string[]): boolean
/// ```
fn the_copy_finished(
    directory: &Path,
    version: &str,
    bins: &[String],
) -> bool {
    // What: the archive route's question, which is the marker plus the first program the tool declares.
    // Why: the marker is written after the unpacking succeeded and the program was found, and a copy with no marker
    //  is one an earlier release unpacked in place or one that was cut short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hasCompleteMarker(directory)) return isFinished(directory, bins[0] ?? '');
    // ```
    if has_complete_marker(directory) {
        let first_bin: &str = match bins.first() {
            Some(name) => name.as_str(),
            None => "",
        };
        return is_finished(directory, first_bin);
    }
    // What: the directory the Android route moves the command-line tools into, named for the version.
    // Why: the unpacking finishes before `android sdk install` runs the packages, so a version directory that
    //  holds this directory is one whose package step may still be running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theCommandLineTools = join(directory, 'cmdline-tools', version);
    // ```
    let the_command_line_tools: PathBuf = directory.join("cmdline-tools").join(version);
    if the_command_line_tools.is_dir() {
        if bins.is_empty() {
            return any_executable_in(&the_command_line_tools.join("bin"));
        }
        for name in bins {
            if find_bin_under(directory, name).is_none() {
                return false;
            }
        }
        return true;
    }
    // What: the directory this route gives `go install` as `GOBIN`.
    // Why: a Go install writes no marker and no record anywhere, so those executables are the whole proof that the
    //  version's install finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theGoBin = join(directory, 'bin');
    // ```
    let the_go_bin: PathBuf = directory.join("bin");
    if the_go_bin.is_dir() {
        if bins.is_empty() {
            return any_executable_in(&the_go_bin);
        }
        for name in bins {
            if !is_executable(&the_go_bin.join(name)) {
                return false;
            }
        }
        return true;
    }
    return false;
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
/// export function pruneVersionDirectories(scope: Scope, names: Map<string, NamedCopies>, repositoryArchives: Map<string, NamedArchive>, dryRun: boolean, removed: string[]): void
/// ```
pub(super) fn prune_version_directories(
    scope: &Scope,
    names: &BTreeMap<String, NamedCopies>,
    repository_archives: &BTreeMap<String, NamedArchive>,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
) -> Result<(), ToolchainError> {
    // What: the directory names of the release archives of this repository some known lock names.
    // Why: those are judged by the newest-finished rule in `prune_archives`, and a version no lock names must not be
    //  taken from them here, where the rule that keeps their newest copy does not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const publishedHere = new Set([...repositoryArchives.keys()].map(installDirName));
    // ```
    let published_here: BTreeSet<String> = repository_archives
        .keys()
        .map(|id| return install_dir_name(id))
        .collect();
    let mut directories: Vec<(String, PathBuf)> = tool_directories(&scope.toolchain_root)?;
    directories.sort();
    for (name, directory) in directories {
        if published_here.contains(&name) {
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
        // if (lstatSync(join(directory, CURRENT_LINK_NAME), { throwIfNoEntry: false })) continue;
        // ```
        if directory.join(CURRENT_LINK_NAME).symlink_metadata().is_ok() {
            continue;
        }
        // What: a directory name that some known lock reaches through an id spelled differently.
        // Why: two ids that are not the same text can become one directory name
        //  (`install_dir_name` turns `:`, `/` and `@` into `-`), so such a directory could be either tool's,
        //  and a version it holds may be one of them; this walk judges no such directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (copies?.ids.some((id) => id !== name)) continue;
        // ```
        let copies: Option<&NamedCopies> = names.get(&name);
        if copies.is_some_and(|found| return found.ids.iter().any(|id| return id != &name)) {
            continue;
        }
        // What: a directory name this build would rewrite, which is no directory name an install of this build made.
        // Why: nothing here can tell what such a name holds, and the version listing below builds paths from names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (installDirName(name) !== name) continue;
        // ```
        if install_dir_name(&name) != name {
            continue;
        }
        for version in version_names(&scope.toolchain_root, &name) {
            // What: whether some known lock names this version of this tool.
            // Why: another tree may run it, and this command deletes what no lock names, never what one does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (copies?.versions.has(version)) continue;
            // ```
            if copies.is_some_and(|found| return found.versions.contains(&version)) {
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
            // const path = join(directory, version);
            // if (!theCopyFinished(path, version, bins)) continue;
            // ```
            let path: PathBuf = directory.join(&version);
            if !the_copy_finished(&path, &version, bins) {
                continue;
            }
            if !dry_run && let Err(error) = fs::remove_dir_all(&path) {
                return Err(partly_removed(&path, &error, removed));
            }
            removed.push(path);
        }
    }
    return Ok(());
}
