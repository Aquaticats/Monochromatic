//! What:
//! The two calls of the copied-folder repair library the background relink needs:
//! whether pnpm has work in a folder,
//! and the relink itself.
//! Why:
//! The library is written for Linux,
//! so this file is compiled there and nowhere else,
//! and `background_package_relink.rs` names no type of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cause = theLibrarySeesWork(folder, env) ? relinkWithTheLibrary(folder, env) : undefined;
//! ```

/// Imports the borrowed path type.
use std::path::Path;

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
};

/// Imports the environment map,
/// which carries the worker's `PATH`.
use crate::toolchain::scope::EnvMap;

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
        // What: the directory this worker was started in,
        // as a path or the operating system's words for why there is none.
        // Why: a relative entry of the search path resolves from the directory the caller's path named.
        start_directory: std::env::current_dir().map_err(|error| return error.to_string()),
    };
}

/// What:
/// Whether the library finds a pnpm layout in the folder.
/// Why:
/// A folder without a pnpm lock or without `node_modules` needs no relink,
/// and a folder whose pnpm is missing still has the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLibrarySeesWork = (folder: string, env: Env): boolean => needOf(folder, repairEnvironment(env)) !== 'nothing';
/// ```
pub(super) fn the_library_sees_work(
    folder: &Path,
    env_map: &EnvMap,
) -> bool {
    return match need_of(folder, &repair_environment(env_map)) {
        PnpmNeed::Nothing => false,
        PnpmNeed::NoProgram(_) | PnpmNeed::Needed => true,
    };
}

/// What:
/// Relink the folder with the library and answer why it failed.
/// Why:
/// The library owns the pnpm command and its bounds,
/// and this function only maps its finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relinkWithTheLibrary = (folder: string, env: Env): string | undefined => { const finding = repairPnpm(folder, repairEnvironment(env)); return finding?.outcome.kind === 'failed' ? `${finding.outcome.reason}; run ${finding.outcome.runInstead}` : undefined; };
/// ```
pub(super) fn relink_with_the_library(
    folder: &Path,
    env_map: &EnvMap,
) -> Result<(), String> {
    let Some(finding) = repair_pnpm(folder, &repair_environment(env_map)) else {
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
