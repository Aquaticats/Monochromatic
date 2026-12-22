//! What:
//! Finds the older managed copies of this repository's tools that the newest copy across both toolchain roots makes redundant,
//! and decides which links move and whether they may go.
//! Why:
//! The owner's decision:
//! this repository's tools are one set across both roots,
//! the newest copy wins wherever it is,
//! and the older managed copy is removed.
//! A copy is removed only after the links that resolve to it moved to the winner,
//! and only while the winner is a working executable,
//! so the older copy is never the only working one.
//! A copy in the other scope's root is removed only when every place that could link to it was searched,
//! because that scope's links are not this run's own.
//! The removal leaves a `current` link in a root whose finished versions are all the planned older ones forwarding to the
//! winner's `current`,
//! whether those copies go now or stay only for a running process,
//! so a launcher record or a link that names that root's `current` keeps running the winner while an active older file stays.
//! The work is one file per part,
//! named for what it holds:
//! the two shapes a plan is made of (`the_shapes_a_plan_is_made_of`),
//! where one version's copy sits in a root (`where_a_versions_copy_sits_in_a_root`),
//! the older copies of a tool in one root (`the_older_copies_in_a_root`),
//! why those copies stay (`why_the_older_copies_stay`),
//! the plan for one root (`the_plan_for_one_root`),
//! and the question asked again when a plan is applied (`whether_a_removal_empties_the_root`).
//! A caller imports from this file and never from a part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // managed-losers.ts
//! export * from './managed_losers/the_shapes_a_plan_is_made_of.ts';
//! export * from './managed_losers/whether_a_removal_empties_the_root.ts';
//! export function planLosers(ctx: Context, failed: [string, string][], places: Places | undefined): LoserPlan[]
//! ```

/// Imports `Context` from the toolchain context module,
/// the bundle of seams every question of the plan is asked through.
use super::context::Context;

/// Imports the older copies of one tool in one root from its own sibling file,
/// the answer that decides whether a root is planned at all.
use self::the_older_copies_in_a_root::older_copies_in;
/// Imports the plan for one root from its own sibling file.
use self::the_plan_for_one_root::plan_root;
/// Imports `winning_copy` from the across roots module,
/// the newest copy of a tool in either root.
use super::across_roots::winning_copy;
/// Imports `is_repository_published` from the cargo installs module,
/// which says whether a tool is one this repository publishes rather than one a manager installs.
use super::cargo_installs::is_repository_published;
/// Imports `applies_to_family` from the layout module,
/// which says whether a lock row's operating-system family is the running host's.
use super::layout::applies_to_family;
/// Imports the scan of the places that hold links and the record of it from the older copy places module,
/// asked one time for every root this run plans.
use super::old_copy_places::{
    Places,
    places_of,
};

/// The older finished copies of one tool in one root,
/// newest first,
/// each with the declared bins it really holds.
mod the_older_copies_in_a_root;
/// The plan for the older copies of one tool in one root,
/// and the order two re-points are kept in.
mod the_plan_for_one_root;
/// The two shapes a plan is made of:
/// one older copy of a tool in a root,
/// and what the cleanup decided about the older copies of one tool in one root.
mod the_shapes_a_plan_is_made_of;
/// Where one version's copy sits inside a toolchain root,
/// and which file one declared bin of it has.
mod where_a_versions_copy_sits_in_a_root;
/// Whether removing the versions a plan names leaves the root with no finished version of the tool.
mod whether_a_removal_empties_the_root;
/// Why the older copies of one tool in one root stay,
/// asked before any link is looked at.
mod why_the_older_copies_stay;

/// Re-exports the two shapes a plan is made of,
/// so a caller names them where it names the cleanup.
pub use self::the_shapes_a_plan_is_made_of::{
    LoserCopy,
    LoserPlan,
};
/// Re-exports the question asked again when a plan is applied.
pub use self::whether_a_removal_empties_the_root::emptied_by;

/// What:
/// The plans for every tool of `ctx.tools` that has older finished copies in a root other than the winner's.
/// `failed` is what the install of this run reported as failed.
/// Why:
/// The places are searched only when some tool has an older copy,
/// so an ordinary run asks git nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planLosers(ctx: Context, failed: [string, string][], places: Places | undefined): LoserPlan[]
/// ```
pub fn plan_losers(
    ctx: &Context,
    failed: &[(String, String)],
    places: &mut Option<Places>,
) -> Vec<LoserPlan> {
    let mut plans: Vec<LoserPlan> = Vec::new();
    for tool in ctx.tools {
        if !is_repository_published(tool)
            || !applies_to_family(&tool.declaration.os, ctx.host.family)
        {
            continue;
        }
        let Some(winner) = winning_copy(ctx.scope, tool) else {
            continue;
        };
        for root in [
            ctx.scope.toolchain_root.clone(),
            ctx.scope.other_toolchain_root.clone(),
        ] {
            if root == winner.root {
                continue;
            }
            let copies: Vec<LoserCopy> = older_copies_in(&root, tool, &winner);
            if copies.is_empty() {
                continue;
            }
            let searched: &Places = places_of(places, ctx.scope, ctx.env, ctx.runner);
            plans.push(plan_root(
                ctx, tool, &winner, root, copies, failed, searched,
            ));
        }
    }
    return plans;
}
