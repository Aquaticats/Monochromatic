//! What:
//! The pnpm relink of a copied folder in the background worker:
//! it asks the copied-folder repair library whether the folder needs a relink,
//! and runs the library's pnpm relink when a link under `node_modules` still leaves the folder
//! for a place that is neither the folder itself nor pnpm's store.
//! Why:
//! A copied checkout keeps pnpm's links to the source checkout,
//! and pnpm's frozen offline install rewrites them for the new folder.
//! The repair library owns the command,
//! its bounds and its online retry;
//! chromapm asks only its own folder and the links themselves,
//! because chromapm knows no Git worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const needed = theFolderNeedsRelinking(folder, home, env);
//! const cause = needed ? relinkTheCopiedPackages(folder, home, env) : undefined;
//! ```

/// Imports the borrowed and owned path types and path components.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Imports the look at the copied folder's virtual store record.
/// Why:
/// A copy made file by file keeps right direct links into pnpm's store
/// while its `.modules.yaml` still names the old place's relative virtual store.
use super::the_virtual_store_a_copied_folder_names::the_copy_names_a_moved_virtual_store;
/// Imports the pnpm home directory rule,
/// whose store links are the valid links that leave the folder.
use crate::toolchain::layout::pnpm_home_dir;
/// Imports the environment map,
/// which carries the worker's `PATH` and home folder variables.
use crate::toolchain::scope::EnvMap;

/// What:
/// Whether the repair library sees work for pnpm in a folder,
/// and the library's relink of that folder.
/// Why:
/// The rest of this file names no type of the library,
/// so it compiles where the library does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LibraryRelink = [hasWork: (folder: string, env: Env) => boolean, relink: (folder: string, env: Env) => string | undefined];
/// ```
type LibraryRelink = (
    fn(&Path, &EnvMap) -> bool,
    fn(&Path, &EnvMap) -> Result<(), String>,
);

/// What:
/// The library's two answers on Linux,
/// and an empty list on every other system.
/// Why:
/// The library starts and watches pnpm with calls only Linux has,
/// and chromapm is also built for the Mac,
/// where a copied folder is relinked by an ordinary `pnpm install`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY: readonly LibraryRelink[] = process.platform === 'linux' ? [[hasWork, relink]] : [];
/// ```
const THE_LIBRARY: &[LibraryRelink] = &[
    #[cfg(target_os = "linux")]
    (
        super::background_package_relink_library::the_library_sees_work,
        super::background_package_relink_library::relink_with_the_library,
    ),
];

/// The folder pnpm keeps inside a project's `node_modules`.
const MODULES: &str = "node_modules";

/// What:
/// A path with its `.` and `..` components folded without asking the file system.
/// Why:
/// A link whose target does not exist cannot be canonicalized,
/// and a copied link that climbs out of the folder must still be seen outside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folded = (path: string): string => { const parts = []; for (const part of path.split('/')) { if (part === '..') parts.pop(); else if (part && part !== '.') parts.push(part); } return '/' + parts.join('/'); };
/// ```
pub(super) fn folded_path(path: &Path) -> PathBuf {
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    let mut absolute: bool = false;
    for component in path.components() {
        match component {
            Component::RootDir => absolute = true,
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(name) => parts.push(name.to_os_string()),
            Component::Prefix(_) => {}
        }
    }
    let mut folded: PathBuf = if absolute {
        PathBuf::from("/")
    } else {
        PathBuf::new()
    };
    for part in parts {
        folded.push(part);
    }
    return folded;
}

/// What:
/// The folded target of a symbolic link at `link`,
/// read without following any other link.
/// Why:
/// The folder,
/// pnpm's store and a source folder are compared by their folded spellings,
/// so checking every copied link costs one read of the link and no path resolution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targetOf = (link: string): string => { const target = readlink(link); return folded(isAbsolute(target) ? target : join(dirname(link), target)); };
/// ```
fn resolved_link_target(link: &Path) -> Option<PathBuf> {
    let target: PathBuf = std::fs::read_link(link).ok()?;
    let joined: PathBuf = if target.is_absolute() {
        target
    } else {
        link.parent()?.join(target)
    };
    return Some(folded_path(&joined));
}

/// What:
/// Whether a symbolic link under the folder's `node_modules` still leads somewhere
/// other than the folder itself or pnpm's store.
/// Why:
/// A link into the folder itself needs no relink,
/// and pnpm's own store link is the normal shape a folder that was never copied has;
/// only a link to another place,
/// such as the source checkout it came from,
/// is the copied state the relink repairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLinkLeavesTheFolder(folder, home, env) {
///   const root = realpath(folder);
///   const pnpmHome = folded(pnpmHomeDir(env, home));
///   for (const entry of readdirSync(join(folder, 'node_modules'), {withFileTypes: true})) {
///     if (!entry.isSymbolicLink()) continue;
///     const target = targetOf(join(folder, 'node_modules', entry.name));
///     if (!target.startsWith(root) && !target.startsWith(pnpmHome)) return true;
///   }
///   return false;
/// }
/// ```
fn a_link_leaves_the_folder(
    folder: &Path,
    root: &Path,
    home: &Path,
    env_map: &EnvMap,
) -> bool {
    let spelled_root: PathBuf = folded_path(folder);
    let store: PathBuf = folded_path(pnpm_home_dir(env_map, home).as_path());
    let modules: PathBuf = folder.join(MODULES);
    let entries = match std::fs::read_dir(&modules) {
        Ok(found) => found,
        Err(_unreadable) => return false,
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !kind.is_symlink() {
            continue;
        }
        let Some(target) = resolved_link_target(entry.path().as_path()) else {
            continue;
        };
        if !target.starts_with(root)
            && !target.starts_with(&spelled_root)
            && !target.starts_with(&store)
        {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether a background install should relink the folder's copied pnpm state.
/// Why:
/// The decision is read before the worker starts so a folder with no pnpm layout
/// or with links already inside itself writes no record and starts no worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFolderNeedsRelinking(folder, home, env) {
///   const need = needOf(folder, repairEnvironment(env));
///   if (need === 'nothing') return false;
///   return aLinkLeavesTheFolder(folder, home, env);
/// }
/// ```
pub(super) fn the_folder_needs_relinking(
    folder: &Path,
    home: &Path,
    env_map: &EnvMap,
) -> bool {
    for (sees_work, _relink) in THE_LIBRARY {
        if !sees_work(folder, env_map) {
            continue;
        }
        let Ok(root) = std::fs::canonicalize(folder) else {
            return false;
        };
        let store: PathBuf = folded_path(pnpm_home_dir(env_map, home).as_path());
        return a_link_leaves_the_folder(folder, root.as_path(), home, env_map)
            || the_copy_names_a_moved_virtual_store(folder, root.as_path(), store.as_path());
    }
    return false;
}

/// What:
/// Relink the folder's copied pnpm state and answer why it failed,
/// or nothing when the folder needs no relink or the relink succeeded.
/// Why:
/// The worker records this cause in its fetch record and keeps the work for the next install;
/// the library owns the pnpm command and its bounds,
/// and this function only maps its finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relinkTheCopiedPackages(folder, home, env) {
///   if (!theFolderNeedsRelinking(folder, home, env)) return undefined;
///   const finding = repairPnpm(folder, repairEnvironment(env));
///   return finding?.outcome.kind === 'failed' ? `${finding.outcome.reason}; run ${finding.outcome.runInstead}` : undefined;
/// }
/// ```
pub(super) fn relink_the_copied_packages(
    folder: &Path,
    home: &Path,
    env_map: &EnvMap,
) -> Result<(), String> {
    if !the_folder_needs_relinking(folder, home, env_map) {
        return Ok(());
    }
    return match THE_LIBRARY.first() {
        Some((_sees_work, relink)) => relink(folder, env_map),
        None => Ok(()),
    };
}
