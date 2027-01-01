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

/// Imports the library's answer whether pnpm must relink the folder,
/// the look that gives it and the relink itself.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_pnpm::{
    PnpmNeed,
    need_of,
    repair_pnpm,
};
/// Imports how one repair ended,
/// which says whether a cause must be recorded.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Outcome;
/// Imports the environment a repair reads and the library's own bounds for the tool it starts.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    REPAIR_TOOL_CEILING,
    RepairEnvironment,
    TOOL_QUIET_WINDOW,
    workers_for,
};

/// Imports the pnpm home directory rule,
/// whose store links are the valid links that leave the folder.
use crate::toolchain::layout::pnpm_home_dir;
/// Imports the environment map,
/// which carries the worker's `PATH` and home folder variables.
use crate::toolchain::scope::EnvMap;

/// The folder pnpm keeps inside a project's `node_modules`.
const MODULES: &str = "node_modules";

/// What:
/// The environment the repair library reads for one pnpm relink.
/// Why:
/// The worker's search path and starting directory decide which pnpm runs,
/// and the library's own quiet window and ceiling bound it as the Git wrapper's add does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { searchPath: env.pathVariable(), quietWindow: TOOL_QUIET_WINDOW, ... };
/// ```
fn repair_environment(env_map: &EnvMap) -> RepairEnvironment {
    return RepairEnvironment {
        search_path: env_map.path_variable(),
        // What: one quiet window from the library bounds a tool that shows no sign of work.
        // Why: the same window protects the Git wrapper's repair and this worker's relink.
        quiet_window: TOOL_QUIET_WINDOW,
        // What: the same window stands for an open connection,
        // because the library's pnpm repair opens one only for its online retry and the ceiling still bounds it.
        // Why: this worker has no separate connected window of its own.
        connected_window: TOOL_QUIET_WINDOW,
        // What: the library's whole-tool ceiling bounds the relink.
        // Why: a pnpm run that keeps working must still end within the same limit as the wrapper's.
        ceiling: REPAIR_TOOL_CEILING,
        // What: a notice threshold no worker log needs before the tool ends.
        // Why: the worker's output goes to the fetch log, and the person reads `fetch status`.
        notice_after: TOOL_QUIET_WINDOW,
        // What: the start is given the quiet window as its bound.
        // Why: a pnpm that cannot start ends well before it, and no new limit is shipped here.
        start_ceiling: TOOL_QUIET_WINDOW,
        // What: the notice write bound is the same large span.
        // Why: the notice threshold is never reached, so no notice write waits on a shorter bound.
        notice_write_ceiling: TOOL_QUIET_WINDOW,
        // What: one thread runs this one relink.
        // Why: every worker of this record runs one relink at a time, and the pnpm tool itself may use processes.
        workers: workers_for(1),
        // What: the pnpm relink reads no Cargo build environment.
        // Why: only the Cargo lane of the library asks this fact.
        cargo_build_environment_is_set: false,
        // What: no manifest folder above the folder is named by chromapm.
        // Why: only the Cargo lane searches above the folder for a manifest.
        last_folder_searched_for_a_manifest_above: None,
        // What: the directory this worker was started in,
        // as a path or the operating system's words for why there is none.
        // Why: a relative entry of the search path resolves from the directory the caller's path named.
        start_directory: std::env::current_dir().map_err(|error| return error.to_string()),
    };
}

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
fn folded_path(path: &Path) -> PathBuf {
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
    home: &Path,
    env_map: &EnvMap,
) -> bool {
    let Ok(root) = std::fs::canonicalize(folder) else {
        return false;
    };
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
        if !target.starts_with(&root)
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
    let environment: RepairEnvironment = repair_environment(env_map);
    let needs: bool = match need_of(folder, &environment) {
        PnpmNeed::Nothing => false,
        PnpmNeed::NoProgram(_) | PnpmNeed::Needed => true,
    };
    return needs && a_link_leaves_the_folder(folder, home, env_map);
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
    let environment: RepairEnvironment = repair_environment(env_map);
    let Some(finding) = repair_pnpm(folder, &environment) else {
        return Ok(());
    };
    return match finding.outcome {
        Outcome::Repaired {
            ..
        }
        | Outcome::Queued {
            ..
        } => Ok(()),
        Outcome::Failed {
            reason,
            run_instead,
        } => Err(format!("{reason}; run {run_instead}")),
    };
}
