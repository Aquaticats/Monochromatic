//! What:
//! The symbolic links that reach a launcher of a tool the lock no longer declares,
//! in every folder such a link can stand in,
//! and the removal of each.
//! Why:
//! A launcher is retired only when nothing reaches it.
//! The farm's own rebuild removes the links of names no row declares,
//! and the postinstall record is the only memory of the others,
//! so a link an install killed before it wrote the record left
//! (`doc/troubleshooting/`,
//! the retirement of a launcher) is a name no rule above finds:
//! it stands in a folder early on `PATH`,
//! it points at a launcher that is about to go,
//! and a `git commit` started through it then ends with status 2.
//! So this scan asks what each link points at rather than what a record says about it,
//! and removes the links that point at a launcher the lock does not declare.
//!
//! Which links stay,
//! and why:
//! a link standing at a path the lock declares is the lock's,
//! whatever it points at,
//! and the launcher it reaches is kept;
//! anything at such a name that is not a symbolic link is a person's,
//! and is never read for its target;
//! a link outside this scope's own checkout is not its to remove (the record a worktree starts with is
//! another checkout's,
//! and a repository scope retires only links inside its own checkout);
//! and a link that points anywhere but into this scope's launcher folder is not about a launcher at all.
//! A removal that fails is named,
//! and the launcher it reaches is kept:
//! deleting the launcher would leave that link pointing at nothing,
//! which is the state this scan exists to end.
//! A link another run removed in the instant before this one reaches it is no failure:
//! this run wanted it gone,
//! and the run that took it named it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-links-that-reach-a-launcher.ts
//! export function removeTheLinksThatReachAnUndeclaredLauncher(ctx, declared, recorded): { retired: string[]; kept: Set<string>; warnings: string[] };
//! ```

/// Imports the two collections the answers are held in.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports the link directory a row's postinstall link stands in.
use super::super::exposure::link_directory;
/// Imports the paths the lock's rows link.
use super::super::links_and_launchers::the_lock_as_it_stands_on_disk::{
    the_lock_keeps_link,
    the_paths_it_links,
};
/// Imports `Postinstall` from `super::super::model`.
use super::super::model::Postinstall;
/// Imports what the record read answered.
use super::super::postinstall_links::{
    is_own_link,
    resolved,
};
/// Imports `file_name_text` from `super::super::util`.
use super::super::util::file_name_text;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What the scan did:
/// the links it retired,
/// the launcher names a link of which still stands,
/// and the warnings about the links it could not remove.
/// Why:
/// A launcher whose name is in `kept` is left where it is,
/// because removing it would leave that link pointing at nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Swept = { retired: string[]; kept: Set<string>; warnings: string[] }
/// ```
#[derive(Debug, Default)]
pub(super) struct Swept {
    /// One sentence per link removed.
    pub(super) retired: Vec<String>,
    /// The launcher names a link still reaches.
    pub(super) kept: BTreeSet<String>,
    /// One sentence per link that could not be removed.
    pub(super) warnings: Vec<String>,
}

/// What:
/// Every folder a postinstall link of this scope can stand in:
/// the scope's own link folder,
/// the exposure folder,
/// the link folder of every row of the lock,
/// and the folder of every path the record names.
/// Why:
/// A link is found where it is,
/// not where the lock says one is now:
/// a row that moved its link left one in the old folder,
/// and an install killed before it wrote the record left one that only the folder scan knows.
/// The folders are a handful of small directories,
/// so reading every one of them on every install costs less than a record of names that can go stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFoldersALinkCanStandIn(ctx: Context, recorded: Map<string, string>): string[]
/// ```
fn the_folders_a_link_can_stand_in(
    ctx: &Context,
    recorded: &BTreeMap<PathBuf, PathBuf>,
) -> Vec<PathBuf> {
    let mut folders: BTreeSet<PathBuf> = BTreeSet::new();
    folders.insert(ctx.scope.link_dir.clone());
    folders.insert(ctx.scope.exposure_dir.clone());
    for tool in ctx.tools {
        if let Some(Postinstall::Link(link)) = &tool.declaration.options.postinstall {
            folders.insert(link_directory(ctx.scope, &link.link_dir));
        }
    }
    for path in recorded.keys() {
        if let Some(parent) = path.parent() {
            folders.insert(parent.to_path_buf());
        }
    }
    return folders.into_iter().collect();
}

/// What:
/// Whether two spellings name one folder,
/// which the same text answers at once and two resolved paths answer otherwise.
/// Why:
/// The farm's links are the many entries this sweep reads,
/// and every one whose target is not a launcher must be passed over cheaply:
/// resolving a path is one call per component,
/// so a sweep that resolved each entry's folder cost more than the whole install it runs in.
/// The last components are compared first,
/// because a link into a program's own folder (`.../bin`) and one into the launcher folder
/// name different last components and need no resolution at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSameFolder(first: string, second: string): boolean {
///   if (first === second) return true;
///   if (basename(first) !== basename(second)) return false;
///   return resolve(first) === resolve(second);
/// }
/// ```
fn the_same_folder(
    first: &Path,
    second: &Path,
) -> bool {
    if first == second {
        return true;
    }
    if first.file_name() != second.file_name() {
        return false;
    }
    return resolved(first) == resolved(second);
}

/// What:
/// The launcher name a link at `link` points at,
/// when it points into this scope's launcher folder.
/// Why:
/// This is the one question that says whether a link is about a launcher:
/// a link into another folder is a link to a program,
/// and no launcher of this scope is involved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLauncherItReaches(ctx: Context, link: string): string | undefined
/// ```
fn the_launcher_it_reaches(
    ctx: &Context,
    link: &Path,
) -> Option<String> {
    let target: PathBuf = fs::read_link(link).ok()?;
    let parent: &Path = target.parent()?;
    if !the_same_folder(parent, &ctx.scope.launcher_dir) {
        return None;
    }
    return Some(file_name_text(&target));
}

/// What:
/// Removes every symbolic link in the folders a link can stand in
/// that points at a launcher of a tool the lock no longer declares,
/// and answers the sentences it made and the launcher names it could not clear.
/// Why:
/// A launcher is retired only after this ran,
/// and a link that could not go is why one launcher stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeTheLinksThatReachAnUndeclaredLauncher(ctx, declared, recorded): Swept
/// ```
pub(super) fn remove_the_links_that_reach_an_undeclared_launcher(
    ctx: &Context,
    declared: &BTreeSet<String>,
    recorded: &BTreeMap<PathBuf, PathBuf>,
) -> Swept {
    let mut swept: Swept = Swept::default();
    let declared_paths: BTreeSet<PathBuf> = the_paths_it_links(ctx, ctx.tools);
    for folder in the_folders_a_link_can_stand_in(ctx, recorded) {
        let entries: fs::ReadDir = match fs::read_dir(&folder) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                swept.warnings.push(format!(
                    "cannot read {}, so a postinstall link there is not retired: {error}",
                    shown_in_a_sentence(&folder)
                ));
                continue;
            }
        };
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            let link_metadata: fs::Metadata = match fs::symlink_metadata(&path) {
                Ok(found) => found,
                Err(_) => continue,
            };
            if !link_metadata.file_type().is_symlink() {
                continue;
            }
            let Some(name) = the_launcher_it_reaches(ctx, &path) else {
                continue;
            };
            if declared.contains(&name) {
                continue;
            }
            if !is_own_link(ctx, &path) {
                continue;
            }
            if declared_paths.contains(&path) {
                swept.kept.insert(name);
                continue;
            }
            let target: PathBuf = fs::read_link(&path).unwrap_or_default();
            // A link the latest lock declares still needs its launcher and record.
            // A failed read gives no reason to discard any of the three.
            match the_lock_keeps_link(ctx, &path, Some(&name)) {
                Ok(false) => {}
                Ok(true) => {
                    swept.kept.insert(name);
                    continue;
                }
                Err(why) => {
                    swept.kept.insert(name);
                    swept.warnings.push(why);
                    continue;
                }
            }
            match fs::remove_file(&path) {
                Ok(()) => swept.retired.push(format!(
                    "retired the postinstall link {} (it pointed at the launcher {}, and the lock declares neither)",
                    shown_in_a_sentence(&path),
                    shown_in_a_sentence(&target)
                )),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    swept.kept.insert(name.clone());
                    swept.warnings.push(format!(
                        "cannot remove the postinstall link {}, which points at the launcher {}: {error}; \
                         the launcher stays until that link is gone, so remove the link by hand or run install again",
                        shown_in_a_sentence(&path),
                        shown_in_a_sentence(&target)
                    ));
                }
            }
        }
    }
    return swept;
}
