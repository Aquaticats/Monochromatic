//! What:
//! The one phase of `install` that writes the launchers and the links:
//! the postinstall links each row declares,
//! the exposure folder,
//! and the retirement of a launcher,
//! its record and the links that reach it once the lock no longer declares its tool.
//! Why:
//! All three decide about the same names,
//! and a run that places a launcher and its link must not have them taken by a run that read the lock
//! before they were declared;
//! so the three happen under the one lock on the launchers and links,
//! and a run that cannot take that lock writes nothing and retires nothing.
//! What the lock is worth,
//! why the wait is ten seconds and what its record holds:
//! `super::an_exclusive_lock` states it.
//!
//! The order of the three is the order of their subject:
//! the links first,
//! because a link names a launcher;
//! then the exposure folder,
//! whose own removal names the farm's links no row declares;
//! then the retirement,
//! which decides a launcher only after no link reaches it any more.
//! A link whose removal failed is why the order matters:
//! the retirement keeps the launcher such a link reaches,
//! so the next install can retire both rather than leaving a link that points at nothing.
//! The manager installs the lock no longer asks for retire before this phase,
//! because the farm's removal reads the links those installs are found through.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // links-and-launchers.ts
//! export type WhatThePhaseDid = { retiredLinks: string[]; removedExposureLinks: string[]; exposureLinksLeft: string[]; retiredLaunchers: string[]; warnings: string[]; failed: [string, string][] };
//! export function acrossTheLinksAndTheLaunchers(ctx: Context, tools: LockedTool[]): WhatThePhaseDid;
//! ```

/// Imports the lock the whole phase is held under.
use super::an_exclusive_lock::{
    AnExclusiveLock,
    THE_WORK_OF_THE_LINKS_AND_LAUNCHERS,
    take_the_links_and_launchers,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports what the exposure folder's rebuild removed and left.
use super::exposure::rebuild_exposure;
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports the pass that retires a launcher,
/// its record and its links.
use super::postinstall_links::sync_postinstall_links;
/// Imports the move of the older `.cache` folder names to links,
/// run once the new folders hold every link and launcher.
use super::the_old_folder_names_become_links::move_the_old_names_to_links;

/// The one instant of a retirement a control can stand in,
/// between the judgement and the lock's own read.
pub(crate) mod a_control_holds_the_instant_before_the_lock_is_asked;
/// The hidden names a kill left in the launcher folder,
/// and the repair that decides each of them.
mod the_leftovers_of_a_killed_run;
/// The links that reach a launcher whose tool the lock no longer declares.
mod the_links_that_reach_a_launcher;
/// The lock as it stands on disk,
/// re-read before each deletion.
pub(super) mod the_lock_as_it_stands_on_disk;
/// The retirement of the launchers,
/// their records and the links that reach them.
mod the_stale_launchers;

/// Re-exports the pass that retires a launcher,
/// its record and its links,
/// which `install` runs inside this phase and a control runs alone.
pub(crate) use self::the_stale_launchers::{
    Retirement,
    retire_the_stale_launchers,
};

/// What:
/// The most bytes of a launcher this tool reads.
/// Why:
/// A launcher is a hard link (or a copy) of an installed `chromapm`,
/// whose release binary is 5,979,312 bytes on this machine (measured 2026-12-10);
/// the bound is that with room for a larger release,
/// and a file bigger than it is not judged rather than read without end.
pub(super) const THE_LAUNCHER_BYTES: u64 = 8 * 1024 * 1024;

/// What:
/// The most bytes of a launch record this tool reads.
/// Why:
/// A launch record is one short JSON object,
/// and this machine's records are 223 to 277 bytes (measured 2026-12-10);
/// the bound is far above that,
/// and a record larger than it is not read at all.
pub(super) const THE_RECORD_BYTES: u64 = 64 * 1024;

/// What:
/// What the phase did:
/// the links it retired,
/// the farm's links it removed and those it left,
/// the launchers and records it retired,
/// the warnings it printed,
/// and the parts that failed.
/// Why:
/// The phase runs inside one `install` whose report names everything it did,
/// so every answer travels back in one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatThePhaseDid = { retiredLinks: string[]; ... }
/// ```
#[derive(Debug, Default)]
pub struct WhatThePhaseDid {
    /// One sentence per postinstall link this phase removed.
    pub retired_links: Vec<String>,
    /// One sentence per symbolic link the farm's rebuild removed.
    pub removed_exposure_links: Vec<String>,
    /// One sentence per temporary link the farm's rebuild could not judge.
    pub exposure_links_left: Vec<String>,
    /// One sentence per farm link kept because a systemd user unit names it.
    pub exposure_links_kept_by_units: Vec<String>,
    /// One sentence per launcher and record this phase retired.
    pub retired_launchers: Vec<String>,
    /// What the phase could not read and what that answer keeps,
    /// one sentence each.
    pub warnings: Vec<String>,
    /// The part that failed and what it said.
    pub failed: Vec<(String, String)>,
}

/// What:
/// Runs the postinstall links,
/// the exposure folder's rebuild,
/// and the retirement of the launchers and records the lock no longer declares,
/// under the one lock on the launchers and links.
/// Why:
/// A run that cannot take the lock writes nothing and retires nothing,
/// which is the owner's answer of 2026-11-15,
/// and its report says which run held it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function acrossTheLinksAndTheLaunchers(ctx: Context, tools: LockedTool[]): WhatThePhaseDid
/// ```
pub fn across_the_links_and_the_launchers(
    ctx: &Context,
    tools: &[&LockedTool],
) -> WhatThePhaseDid {
    let mut phase: WhatThePhaseDid = WhatThePhaseDid::default();
    let held: AnExclusiveLock =
        match take_the_links_and_launchers(ctx.scope, THE_WORK_OF_THE_LINKS_AND_LAUNCHERS) {
            Ok(lock) => lock,
            Err(error) => {
                phase
                    .failed
                    .push(("launchers and links".to_string(), error.text()));
                return phase;
            }
        };
    match sync_postinstall_links(ctx, tools) {
        Ok(notices) => {
            phase.retired_links.extend(notices.retired);
            phase.warnings.extend(notices.warnings);
        }
        Err(error) => phase
            .failed
            .push(("postinstall links".to_string(), error.text())),
    }
    let exposure = rebuild_exposure(ctx, tools);
    phase
        .removed_exposure_links
        .extend(exposure.report.links_removed);
    phase.exposure_links_left = exposure.report.links_left;
    phase.exposure_links_kept_by_units = exposure.report.links_kept_by_units;
    // What: whether the exposure folder was rebuilt without an error, read before its error is moved below.
    // Why: a failed rebuild leaves the older folders whole so the older names keep finding every existing program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exposureIsWhole = exposure.error === undefined
    // ```
    let exposure_is_whole: bool = exposure.error.is_none();
    if let Some(error) = exposure.error {
        phase
            .failed
            .push(("exposure directory".to_string(), error.text()));
    }
    // What: the older folder names become links to the new folders once those are whole.
    // Why: the decision keeps every program started by the older name found at every moment,
    //  and the new folders hold every existing link and launcher before either older name moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (exposureIsWhole) phase.warnings.push(...moveTheOldNamesToLinks(ctx.scope))
    // ```
    if exposure_is_whole {
        match move_the_old_names_to_links(ctx.scope) {
            Ok(notes) => phase.warnings.extend(notes),
            Err(error) => phase.failed.push(("folders".to_string(), error.text())),
        }
    }
    let retirement: Retirement = retire_the_stale_launchers(ctx);
    phase.retired_links.extend(retirement.retired_links);
    phase.retired_launchers = retirement.retired;
    phase.warnings.extend(retirement.warnings);
    drop(held);
    return phase;
}
