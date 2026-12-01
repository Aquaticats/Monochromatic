//! What:
//! Finds the old copies of this repository's own tools and decides,
//! for each,
//! which links move to the managed copy and whether the copy may be removed.
//! An old copy is a regular file in the shared cargo bin directory (`$CARGO_HOME/bin`,
//! default `~/.cargo/bin`) named like a bin of a repository-published tool the scope's lock declares,
//! which mpm-shadow did not install.
//! Why:
//! The owner's rule:
//! "No older repo-maintained tools should ever exist when newer is present."
//! The retired TypeScript sync placed such copies there,
//! and `~/.local/bin/git` and every checkout's `.cache/*-bin` links still run them.
//! The decision is a plan over the file system and changes nothing,
//! so `list` shows what `install` would do and `install` applies the same plan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old-copies.ts
//! export function planOldCopies(ctx: Context, failed: [string, string][]): { plans: OldCopyPlan[]; places: Places }
//! ```

/// Imports `Ordering` from `std::cmp`.
use std::cmp::Ordering;
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `OWN_CRATE_PREFIX` from `crate::constants`.
use crate::constants::OWN_CRATE_PREFIX;
/// Imports `compare_versions` from `crate::version`.
use crate::version::compare_versions;

/// Imports what this module uses from `super::cargo_installs`.
use super::across_roots::winning_version;
/// Imports `is_repository_published`,
/// and `shell_word` for the tool id inside the printed `mpm update` hint,
/// from `super::cargo_installs`.
use super::cargo_installs::{
    is_repository_published,
    shell_word,
};
/// Imports what this module uses from `super::cargo_record`.
use super::cargo_record::{
    RecordedInstall,
    install_naming_bin,
    read_recorded_installs,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports what this module uses from `super::scope`:
/// the scope shape the hint's words turn on,
/// and the roots the managed copies live under.
use super::scope::{
    Scope,
    ScopeKind,
    toolchain_roots,
};
/// Imports the two builders of the command a remedy prints,
/// so the hint names the upgrade of the scope the run belongs to.
use super::the_command_a_remedy_prints::{
    the_command,
    the_command_in_a_checkout,
};
/// Imports what this module uses from `super::layout`.
use super::layout::{
    applies_to_family,
    cargo_bin_dir,
    cargo_home_dir,
    find_tool_bin,
};
/// Imports what this module uses from `super::old_copy_places`.
use super::managed_losers::{
    LoserPlan,
    plan_losers,
};
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports what this module uses from `super::old_copy_places`.
use super::old_copy_places::{
    LinkScan,
    PlaceKind,
    Places,
    links_to_copy,
    places_of,
};

/// A link the cleanup re-points at the managed copy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Repoint {
    /// The link.
    pub link: PathBuf,
    /// The kind of place the link sits in.
    pub kind: PlaceKind,
    /// The managed copy it will point at.
    pub target: PathBuf,
}

/// What the cleanup decided for one old copy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OldCopyPlan {
    /// The id of the plan entry whose bin this is a copy of.
    pub tool_id: String,
    /// The bin name.
    pub bin: String,
    /// The old copy.
    pub path: PathBuf,
    /// The managed copy of the same bin,
    /// when there is a working one.
    pub managed: Option<PathBuf>,
    /// The links to move,
    /// sorted.
    pub repoints: Vec<Repoint>,
    /// Why the old copy stays,
    /// or `None` when it is removed once the links moved.
    pub kept: Option<String>,
}

/// Every old copy of the run,
/// with the places that were searched for links.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OldCopyPlans {
    /// One plan per old copy,
    /// in lock order and bin order.
    pub plans: Vec<OldCopyPlan>,
    /// One plan per toolchain root that holds older managed copies of a tool whose newest copy is elsewhere.
    pub losers: Vec<LoserPlan>,
    /// The places searched;
    /// empty when no old copy exists,
    /// because then nothing asked git for the checkouts.
    pub places: Places,
}

/// The entry named like a bin in the shared cargo bin directory.
struct Candidate {
    /// The bin name.
    bin: String,
    /// `<cargo home>/bin/<bin>`.
    path: PathBuf,
    /// Whether it is a symbolic link and not a file.
    is_link: bool,
}

/// The path with symbolic links resolved when it exists,
/// otherwise as given.
fn resolved(path: &Path) -> PathBuf {
    return match fs::canonicalize(path) {
        Ok(found) => found,
        Err(_) => path.to_path_buf(),
    };
}

/// Whether `path` lies inside a toolchain root of this user (either scope's),
/// so it is a managed copy and not an old one.
fn inside_a_toolchain_root(
    ctx: &Context,
    path: &Path,
) -> bool {
    let target: PathBuf = resolved(path);
    let mut roots: Vec<PathBuf> = toolchain_roots(ctx.env);
    roots.push(ctx.scope.toolchain_root.clone());
    for root in roots {
        if target.starts_with(resolved(&root)) {
            return true;
        }
    }
    return false;
}

/// The entries of the shared cargo bin directory named like the declared bins of `tool`.
fn candidates_of(
    ctx: &Context,
    tool: &LockedTool,
) -> Vec<Candidate> {
    let directory: PathBuf = cargo_bin_dir(ctx.env, &ctx.scope.home);
    let mut found: Vec<Candidate> = Vec::new();
    for bin in &tool.declaration.bins {
        let path: PathBuf = directory.join(bin);
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.is_dir() || inside_a_toolchain_root(ctx, &path) {
            continue;
        }
        found.push(Candidate {
            bin: bin.clone(),
            path,
            is_link: metadata.file_type().is_symlink(),
        });
    }
    return found;
}

/// A plan that keeps the copy for `reason` and moves no link.
fn kept_plan(
    tool: &LockedTool,
    candidate: &Candidate,
    managed: Option<PathBuf>,
    reason: String,
) -> OldCopyPlan {
    return OldCopyPlan {
        tool_id: tool.declaration.id.clone(),
        bin: candidate.bin.clone(),
        path: candidate.path.clone(),
        managed,
        repoints: Vec::new(),
        kept: Some(reason),
    };
}

/// What:
/// Why a copy is kept before any link is looked at,
/// or `None` when the managed copy is good enough to move links to.
/// `scope` is the run that prints the reason,
/// because the plan it names,
/// the lock its steps move and the commands they are run with are that scope's own:
/// a machine-wide `install` prints this line too,
/// and `mpm update` pasted outside a checkout exits 2 instead of moving the lock
/// (M-2 of the second-pass read of `0.2.7-alpha.31`).
fn precondition_reason(
    scope: &Scope,
    tool: &LockedTool,
    candidate: &Candidate,
    recorded: Option<&RecordedInstall>,
    managed_version: Option<&str>,
    failed: &[(String, String)],
) -> Option<String> {
    if candidate.is_link {
        return Some(
            "it is a symbolic link, not a copy of the program, so it is left as it is (remove or re-point it by hand if it should go)"
                .to_string(),
        );
    }
    for (id, _) in failed {
        if *id == tool.declaration.id {
            return Some(format!(
                "the managed install of {id} failed in this run, so this may be the only working copy"
            ));
        }
    }
    let Some(version) = managed_version else {
        return Some(
            "there is no finished managed copy yet, so this may be the only working copy"
                .to_string(),
        );
    };
    if let Some(install) = recorded
        && compare_versions(&install.version, version) == Ordering::Greater
    {
        // What:
        // the file a person edits,
        // the commands that follow that edit,
        // and which of them removes the copy,
        // in the run's own scope.
        // Why:
        // The lock keeps an entry the plan pins,
        // so no command moves it past that pin until the plan asks for another version,
        // and no command but an install reaches the old copies;
        // and a machine-wide run searches no checkout,
        // so the copy itself goes in a checkout's own install.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = shellWord(tool.id);
        // const plan = scope.plan_file;
        // const steps = scope.kind === 'global'
        //   ? [`\`${theCommand('global', 'update', word)}\``, `\`${theCommand('global', 'install', '')}\``,
        //      `\`${theCommand('repo', 'install', '')}\` inside a checkout`]
        //   : [`\`${theCommandInACheckout('update', word)}\``, `\`${theCommandInACheckout('install', '')}\``];
        // ```
        let word: String = shell_word(&tool.declaration.id);
        let edit: String = format!(
            "set the request of {} in {} to {} if it still pins {version}",
            tool.declaration.id,
            scope.plan_file.display(),
            install.version
        );
        let steps: String = match scope.kind {
            ScopeKind::Repo => format!(
                "then run `{}` and `{}`: the install is the run that removes this copy",
                the_command_in_a_checkout("update", &word),
                the_command_in_a_checkout("install", "")
            ),
            ScopeKind::Global => format!(
                "then run `{}` and `{}`, and then `{}` inside a checkout, which is the run that removes this copy: \
                 a machine-wide install keeps it, because it does not search the checkouts",
                the_command(ScopeKind::Global, "update", &word),
                the_command(ScopeKind::Global, "install", ""),
                the_command(ScopeKind::Repo, "install", "")
            ),
        };
        return Some(format!(
            "cargo's record says it is {} {}, newer than the managed {version}; {edit}, {steps}",
            install.crate_name, install.version
        ));
    }
    return None;
}

/// The reasons the copy stays after its links were looked at:
/// places that could not be seen or listed.
fn scan_reasons(
    places: &Places,
    scan: &LinkScan,
) -> Vec<String> {
    let mut reasons: Vec<String> = Vec::new();
    for reason in &places.incomplete {
        reasons.push(format!("a place could not be searched for links: {reason}"));
    }
    for directory in &scan.unreadable {
        reasons.push(format!(
            "{} could not be listed, so links in it are unseen",
            directory.display()
        ));
    }
    return reasons;
}

/// What:
/// The plan for one old copy whose preconditions hold:
/// the links in the known places that resolve to it,
/// each with the managed copy it moves to.
/// Why:
/// Reads only.
/// Every link goes to the newest copy across both toolchain roots,
/// whichever place it sits in.
/// A copy whose places could not all be searched is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planLinks(candidate: Candidate, tool: LockedTool, managed: string, places: Places): OldCopyPlan
/// ```
fn plan_links(
    candidate: &Candidate,
    tool: &LockedTool,
    managed: PathBuf,
    places: &Places,
) -> OldCopyPlan {
    let scan: LinkScan = links_to_copy(places, &candidate.path);
    let mut repoints: Vec<Repoint> = Vec::new();
    for found in &scan.found {
        repoints.push(Repoint {
            link: found.path.clone(),
            kind: found.kind,
            target: managed.clone(),
        });
    }
    let reasons: Vec<String> = scan_reasons(places, &scan);
    let kept: Option<String> = if reasons.is_empty() {
        None
    } else {
        Some(reasons.join("; "))
    };
    return OldCopyPlan {
        tool_id: tool.declaration.id.clone(),
        bin: candidate.bin.clone(),
        path: candidate.path.clone(),
        managed: Some(managed),
        repoints,
        kept,
    };
}

/// What:
/// The plans for the old copies in the shared cargo bin directory of the repository-published tools in `ctx.tools`.
/// `failed` is what the install of this run reported as failed,
/// as tool id and message.
/// Why:
/// A tool whose install failed,
/// or that has no working managed copy,
/// keeps its old copy and says why:
/// "never delete an old copy that is the only working copy".
/// A copy that cargo's record attributes to a crate this repository does not publish is another program and is not
/// judged at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planCargoBinCopies(ctx: Context, failed: [string, string][], places: Places | undefined): OldCopyPlan[]
/// ```
fn plan_cargo_bin_copies(
    ctx: &Context,
    failed: &[(String, String)],
    places: &mut Option<Places>,
) -> Vec<OldCopyPlan> {
    let installs: Vec<RecordedInstall> =
        read_recorded_installs(&cargo_home_dir(ctx.env, &ctx.scope.home));
    let mut plans: Vec<OldCopyPlan> = Vec::new();
    for tool in ctx.tools {
        if !is_repository_published(tool)
            || !applies_to_family(&tool.declaration.os, ctx.host.family)
        {
            continue;
        }
        for candidate in candidates_of(ctx, tool) {
            let recorded: Option<&RecordedInstall> = install_naming_bin(&installs, &candidate.bin);
            if let Some(install) = recorded
                && !install.crate_name.starts_with(OWN_CRATE_PREFIX)
            {
                continue;
            }
            let managed_version: Option<String> = winning_version(ctx.scope, tool);
            // What:
            // the toolchain `rustup` says this row's channel is,
            // and the plan that keeps this copy whole when that question was ended at its deadline.
            // Why:
            // The managed copy is where a link would be moved to,
            // and a copy whose managed one could not be found is one that stays:
            // removing it on an answer nobody gave would delete the only working copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let theToolchain: string | undefined;
            // try { theToolchain = theToolchainsBinDir(ctx, tool); }
            // catch (error) { plans.push(keptPlan(tool, candidate, undefined, error.message)); continue; }
            // ```
            let the_toolchains_bin: Option<PathBuf> = match ctx.the_toolchains_bin_dir(tool) {
                Ok(answer) => answer,
                Err(error) => {
                    plans.push(kept_plan(tool, &candidate, None, error.message));
                    continue;
                }
            };
            let mine: Option<PathBuf> = find_tool_bin(
                tool,
                &candidate.bin,
                ctx.scope,
                ctx.env,
                &[],
                the_toolchains_bin.as_deref(),
            );
            if let Some(reason) = precondition_reason(
                ctx.scope,
                tool,
                &candidate,
                recorded,
                managed_version.as_deref(),
                failed,
            ) {
                plans.push(kept_plan(tool, &candidate, mine, reason));
                continue;
            }
            let Some(managed) = mine else {
                plans.push(kept_plan(
                    tool,
                    &candidate,
                    None,
                    "the managed copy of this bin is missing or not executable".to_string(),
                ));
                continue;
            };
            plans.push(plan_links(
                &candidate,
                tool,
                managed,
                places_of(places, ctx.scope, ctx.env, ctx.runner),
            ));
        }
    }
    return plans;
}

/// What:
/// The plan for every old copy of this repository's tools:
/// the copies in the shared cargo bin directory,
/// and the older managed copies in either toolchain root.
/// Why:
/// Reads only.
/// The places are searched once,
/// and only when some copy exists,
/// so a run with nothing to retire never asks git for the checkouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planOldCopies(ctx: Context, failed: [string, string][]): OldCopyPlans
/// ```
pub fn plan_old_copies(
    ctx: &Context,
    failed: &[(String, String)],
) -> OldCopyPlans {
    let mut places: Option<Places> = None;
    let plans: Vec<OldCopyPlan> = plan_cargo_bin_copies(ctx, failed, &mut places);
    let losers: Vec<LoserPlan> = plan_losers(ctx, failed, &mut places);
    return OldCopyPlans {
        plans,
        losers,
        places: places.unwrap_or_default(),
    };
}
