//! What:
//! The plan for the older copies of one tool in one root:
//! the links that resolve to them,
//! each with the newest copy's file of the same bin as its target,
//! the reasons the copies stay,
//! the `current` link of the root and the winner's `current` link it would forward to,
//! and the order two re-points are kept in.
//! Why:
//! The plan reads only,
//! so it can be shown before anything is moved or removed,
//! and it is built per root because one scope's links are this run's own and the other scope's are not:
//! a root that is not the running scope's keeps its copies while some place could not be searched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-plan-for-one-root.ts
//! function planRoot(ctx: Context, tool: LockedTool, winner: WinningCopy, root: string,
//!                   copies: LoserCopy[], failed: [string, string][], places: Places): LoserPlan
//! function compareRepoints(left: Repoint, right: Repoint): number
//! ```

/// Imports `Ordering` from `std::cmp`,
/// the answer of a comparison,
/// whose siblings are a boolean and the `PartialOrd` ordering an optional comparison gives.
use std::cmp::Ordering;
/// Imports `PathBuf` from `std::path`,
/// the owned path type the plan and its forward hold,
/// whose sibling `Path` only borrows a path.
use std::path::PathBuf;

/// Imports `WinningCopy` from the across roots module,
/// the newest copy of the tool in either root.
use super::super::across_roots::WinningCopy;
/// Imports `Context` from the toolchain context module,
/// whose scope,
/// environment and tools every question of the plan is asked through.
use super::super::context::Context;
/// Imports `ToolchainError` from the toolchain error module,
/// the failure a question this command ended at its deadline answers with.
use super::super::error::ToolchainError;
/// Imports `find_tool_bin` from the layout module,
/// the search for the newest copy's file of one declared bin.
use super::super::layout::find_tool_bin;
/// Imports `LockedTool` from the toolchain model,
/// the record of a tool the lock names.
use super::super::model::LockedTool;
/// Imports `Repoint` from the older copies module,
/// the record of one link and the target it should have.
use super::super::old_copies::Repoint;
/// Imports the search of the places that hold links from the older copy places module,
/// and the record of the places it could not search.
use super::super::old_copy_places::{
    Places,
    links_to_copy,
};
/// Imports `is_published_archive` from the published archive module,
/// which says whether the tool's downloads go with its versions.
use super::super::published_archive::is_published_archive;
/// Imports the two shapes of a plan from the sibling file that holds them,
/// one older copy and the decision about it.
use super::the_shapes_a_plan_is_made_of::{
    LoserCopy,
    LoserPlan,
};
/// Imports the reason the copies stay from its own sibling file,
/// asked once per root and carried into the plan.
use super::why_the_older_copies_stay::precondition_reason;
/// Imports the `current` link of a root from its own sibling file,
/// which the forward of the plan is built from.
use super::where_a_versions_copy_sits_in_a_root::current_in;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The plan for the older copies of one tool in one root:
/// the links that resolve to them,
/// each with the newest copy's file of the same bin as its target.
/// Why:
/// Reads only.
/// A root that is not the running scope's keeps its older copies while some place could not be searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planRoot(ctx: Context, tool: LockedTool, winner: WinningCopy, root: string, places: Places): LoserPlan
/// ```
pub(super) fn plan_root(
    ctx: &Context,
    tool: &LockedTool,
    winner: &WinningCopy,
    root: PathBuf,
    copies: Vec<LoserCopy>,
    failed: &[(String, String)],
    places: &Places,
) -> LoserPlan {
    let mut repoints: Vec<Repoint> = Vec::new();
    let mut unreadable: Vec<PathBuf> = Vec::new();
    // What:
    // the toolchain `rustup` says this row's channel is,
    // asked once for this root's plan and kept with the failure of a question this command ended.
    // Why:
    // Every bin of this root is searched in the same directory,
    // and a question nobody answered means no link can be re-pointed on the strength of it;
    // the reason is then carried into the plan so the root keeps its copies and says why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = askTheToolchainsBinDir(ctx, tool);  // { dir } | { why }
    // ```
    let asked: Result<Option<PathBuf>, ToolchainError> = ctx.the_toolchains_bin_dir(tool);
    let mut asked_reason: Option<String> = None;
    let mut the_toolchains_bin: Option<PathBuf> = None;
    match asked {
        Ok(answer) => the_toolchains_bin = answer,
        Err(error) => asked_reason = Some(error.message),
    }
    for copy in &copies {
        for (bin, file) in &copy.bins {
            let scan = links_to_copy(places, file);
            unreadable.extend(scan.unreadable);
            if asked_reason.is_some() {
                continue;
            }
            let Some(target) = find_tool_bin(
                tool,
                bin,
                ctx.scope,
                ctx.env,
                &[],
                the_toolchains_bin.as_deref(),
            ) else {
                continue;
            };
            for found in scan.found {
                repoints.push(Repoint {
                    link: found.path,
                    kind: found.kind,
                    target: target.clone(),
                });
            }
        }
    }
    repoints.sort_by(compare_repoints);
    repoints.dedup();
    let mut reasons: Vec<String> = Vec::new();
    // What:
    // the question this command ended, named first among the reasons the copies stay.
    // Why:
    // That reason is the one that decided nothing else in this root was judged,
    // and a person who reads it first knows the rest of the plan was not looked at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (askedReason !== undefined) reasons.push(askedReason);
    // ```
    if let Some(reason) = asked_reason {
        reasons.push(reason);
    }
    if let Some(reason) = precondition_reason(ctx, tool, &copies, failed) {
        reasons.push(reason);
    }
    if root != ctx.scope.toolchain_root {
        for reason in &places.incomplete {
            reasons.push(format!(
                "another scope's links may point at it and a place could not be searched: {reason}"
            ));
        }
    }
    for directory in unreadable {
        reasons.push(format!(
            "{} could not be listed, so links in it are unseen",
            shown_in_a_sentence(&directory)
        ));
    }
    let kept: Option<String> = if reasons.is_empty() {
        None
    } else {
        Some(reasons.join("; "))
    };
    let forward: Option<(PathBuf, PathBuf)> =
        match (current_in(&root, tool), current_in(&winner.root, tool)) {
            (Some(link), Some(target)) => Some((link, target)),
            _ => None,
        };
    return LoserPlan {
        tool_id: tool.declaration.id.clone(),
        root,
        winner_root: winner.root.clone(),
        winner_version: winner.version.clone(),
        copies,
        repoints,
        kept,
        forward,
        archive: is_published_archive(tool),
    };
}

/// Orders two re-points by the link they move.
fn compare_repoints(
    left: &Repoint,
    right: &Repoint,
) -> Ordering {
    return left.link.cmp(&right.link);
}
