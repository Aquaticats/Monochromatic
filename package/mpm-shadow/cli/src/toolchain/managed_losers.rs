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
//! The removal leaves a `current` link in the emptied root that forwards to the winner's `current`,
//! so a launcher record or a link that names the emptied root's `current` keeps running the winner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // managed-losers.ts
//! export function planLosers(ctx: Context, failed: [string, string][], places: Places | undefined): LoserPlan[]
//! ```

/// Imports `Ordering` from `std::cmp`.
use std::cmp::Ordering;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `compare_versions` from `crate::version`.
use crate::version::compare_versions;

/// Imports what this module uses from `super::across_roots`.
use super::across_roots::{
    WinningCopy,
    winning_copy,
};
/// Imports what this module uses from `super::cargo_installs`.
use super::cargo_installs::{
    current_link,
    finished_versions_of,
    is_repository_published,
    version_directory,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`,
/// the failure a question this command ended at its deadline becomes.
use super::error::ToolchainError;
/// Imports what this module uses from `super::layout`.
use super::layout::{
    applies_to_family,
    find_bin_under,
    find_tool_bin,
    tool_install_dir,
};
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports `package_name` from `super::observe`.
use super::observe::package_name;
/// Imports `Repoint` from `super::old_copies`.
use super::old_copies::Repoint;
/// Imports what this module uses from `super::old_copy_places`.
use super::old_copy_places::{
    Places,
    links_to_copy,
    places_of,
};
/// Imports `current_link_of` and `is_published_archive` from `super::published_archive`.
use super::published_archive::{
    current_link_of,
    is_published_archive,
};
/// Imports `find_tool` from `super::util`.
use super::util::find_tool;

/// One older version of a tool in a root that does not hold the newest copy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoserCopy {
    /// The version.
    pub version: String,
    /// The version's directory in the root.
    pub directory: PathBuf,
    /// Each declared bin that exists in the version,
    /// with its file.
    pub bins: Vec<(String, PathBuf)>,
}

/// What the cleanup decided for the older managed copies of one tool in one root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoserPlan {
    /// The id of the plan entry.
    pub tool_id: String,
    /// The toolchain root that holds the older copies.
    pub root: PathBuf,
    /// The toolchain root that holds the newest copy.
    pub winner_root: PathBuf,
    /// The newest version,
    /// the one that runs.
    pub winner_version: String,
    /// The older versions,
    /// newest first.
    pub copies: Vec<LoserCopy>,
    /// The links to move,
    /// sorted.
    pub repoints: Vec<Repoint>,
    /// Why the older copies stay,
    /// or `None` when they are removed once the links moved.
    pub kept: Option<String>,
    /// The `current` link of the root and the winner's `current` link it will forward to,
    /// used when removing the older copies leaves the root with no finished version of the tool
    /// (`emptied_by` asks again when the plan is applied).
    pub forward: Option<(PathBuf, PathBuf)>,
    /// Whether the tool is a release archive (its downloads go with its versions).
    pub archive: bool,
}

/// The directory of `version` of the tool in `root`.
fn version_dir_in(
    root: &Path,
    tool: &LockedTool,
    version: &str,
) -> Option<PathBuf> {
    if is_published_archive(tool) {
        return tool_install_dir(root, &tool.declaration.id, version).ok();
    }
    return Some(version_directory(root, &package_name(tool), version));
}

/// The file of `bin` inside one version directory,
/// when the version holds it.
fn bin_in(
    directory: &Path,
    tool: &LockedTool,
    bin: &str,
) -> Option<PathBuf> {
    if is_published_archive(tool) {
        return find_bin_under(directory, bin);
    }
    let file: PathBuf = directory.join("bin").join(bin);
    if fs::metadata(&file).is_ok() {
        return Some(file);
    }
    return None;
}

/// The older copies of the tool in `root`,
/// newest first,
/// each with its declared bins.
fn older_copies_in(
    root: &Path,
    tool: &LockedTool,
    winner: &WinningCopy,
) -> Vec<LoserCopy> {
    let mut copies: Vec<LoserCopy> = Vec::new();
    for version in finished_versions_of(root, tool) {
        if compare_versions(&version, &winner.version) != Ordering::Less {
            continue;
        }
        let Some(directory) = version_dir_in(root, tool, &version) else {
            continue;
        };
        let mut bins: Vec<(String, PathBuf)> = Vec::new();
        for bin in &tool.declaration.bins {
            if let Some(file) = bin_in(&directory, tool, bin) {
                bins.push((bin.clone(), file));
            }
        }
        copies.push(LoserCopy {
            version,
            directory,
            bins,
        });
    }
    return copies;
}

/// The `current` link of the tool in `root`.
fn current_in(
    root: &Path,
    tool: &LockedTool,
) -> Option<PathBuf> {
    if is_published_archive(tool) {
        return current_link_of(root, &tool.declaration.id).ok();
    }
    return Some(current_link(root, &package_name(tool)));
}

/// Why the older copies stay before any link is looked at,
/// or `None`.
fn precondition_reason(
    ctx: &Context,
    tool: &LockedTool,
    copies: &[LoserCopy],
    failed: &[(String, String)],
) -> Option<String> {
    for (id, _) in failed {
        if *id == tool.declaration.id {
            return Some(format!(
                "the managed install of {id} failed in this run, so this may be the only working copy"
            ));
        }
    }
    for copy in copies {
        for (bin, _) in &copy.bins {
            // What:
            // the toolchain `rustup` says this row's channel is,
            // and the copy kept whole when that question was ended at its deadline.
            // Why:
            // The newest copy's program is what says this older one is redundant,
            // and a question nobody answered says nothing of the kind:
            // keeping the copy costs a stale link, removing one that was the last working copy costs the program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let theToolchain: string | undefined;
            // try { theToolchain = theToolchainsBinDir(ctx, tool); } catch (error) { return error.message; }
            // ```
            let the_toolchains_bin: Option<PathBuf> = match ctx.the_toolchains_bin_dir(tool) {
                Ok(answer) => answer,
                Err(error) => return Some(error.message),
            };
            if find_tool_bin(
                tool,
                bin,
                ctx.scope,
                ctx.env,
                &[],
                the_toolchains_bin.as_deref(),
            )
            .is_none()
            {
                return Some(format!(
                    "the newest copy has no working {bin}, so this may be the only working one"
                ));
            }
        }
    }
    return None;
}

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
fn plan_root(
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
            directory.display()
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

/// What:
/// Whether removing the planned versions leaves the plan's root with no finished version of the tool,
/// asked again when the plan is applied.
/// Why:
/// Another tree can install a newer version into the root between the plan and its application;
/// that root then owns its `current`,
/// and a forward would overwrite it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function emptiedBy(ctx: Context, plan: LoserPlan): boolean
/// ```
pub fn emptied_by(
    ctx: &Context,
    plan: &LoserPlan,
) -> bool {
    let Some(tool) = find_tool(ctx.tools, &plan.tool_id) else {
        return false;
    };
    for version in finished_versions_of(&plan.root, tool) {
        let mut planned: bool = false;
        for copy in &plan.copies {
            if copy.version == version {
                planned = true;
            }
        }
        if !planned {
            return false;
        }
    }
    return true;
}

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
