//! What:
//!  What one workspace's build state needs in the new worktree,
//! decided from what the disk holds:
//! nothing,
//! or a clean of the state the copy carried.
//! Why:
//!  The decision is pure,
//! so each layout is tested without Cargo,
//! and it stays apart from the repair that carries it out:
//! a plan a caller reads alone says why a workspace needs nothing.
//! The two types are the answer and the facts it is made from,
//! and `plan_build_state` is the one rule that turns the second into the first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type BuildStatePlan = { kind: 'nothing'; reason: string } | { kind: 'clean' };
//! type StateFacts = { sourceHasTheWorkspace: boolean; destinationBuildExists: boolean; destinationBuildIsInside: boolean; destinationTargetIsInside: boolean };
//! function planBuildState(destination: Workspace, destinationRoot: string, facts: StateFacts): BuildStatePlan;
//! ```

/// Import the Cargo workspace whose build state is planned.
use crate::repairing_installed_packages::package_repair_cargo_workspaces::Workspace;
/// Import the borrowed and owned filesystem paths a plan names.
use std::path::Path;
/// What:
///  What a workspace's build state needs in the new worktree.
/// Why:
///   The decision is pure so each layout is tested without Cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildStatePlan = { kind: 'nothing'; reason: string } | { kind: 'clean' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuildStatePlan {
    /// Nothing is cleaned;
    /// the text says why,
    /// for the log.
    Nothing(String),
    /// The worktree holds build state of its own,
    /// copied with `target/`:
    /// the add cleans the worktree's own crates out of it here,
    /// so no build can trust the copy's artifacts.
    Clean,
}

/// What:
///  Facts about the disk that decide a plan.
/// Why:
///   They are read once,
/// so the planner stays pure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StateFacts = { sourceHasTheWorkspace: boolean; destinationBuildExists: boolean; destinationBuildIsInside: boolean; destinationTargetIsInside: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateFacts {
    /// Whether the source checkout has a counterpart workspace at all;
    /// one walk of the tracked manifests answers it,
    /// without asking Cargo anything.
    pub source_has_the_workspace: bool,
    /// Whether the worktree's build directory exists.
    pub destination_build_exists: bool,
    /// Whether the worktree's build directory is still inside the worktree once its links are followed.
    pub destination_build_is_inside: bool,
    /// Whether the worktree's target directory is still inside the worktree once its links are followed.
    pub destination_target_is_inside: bool,
}

/// What:
///  Decide what the worktree's build state needs.
/// Why:
///   Reusing state that is shared with the source,
/// or cleaning where there is none,
/// would do harm or nothing.
/// A clean runs only where the worktree's own build directory holds state a build could reuse:
/// Cargo keeps the fingerprints that make artifacts fresh inside that directory,
/// so a worktree whose build directory is absent rebuilds its own crates by itself,
/// which was measured on 2026-11-12 with a copy of a built workspace whose `target/` held the
///  source's binary (the copy's first build rebuilt it and named the copy's own path).
/// A copied `target/` alone is therefore no reason to clean,
/// and on the host whose Cargo keeps the build directory outside the worktree it made every one of
///  an add's 34 cleans a full workspace resolution that deleted nothing
/// (`doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planBuildState(destination: Workspace, destinationRoot: string, facts: StateFacts): BuildStatePlan;
/// ```
pub fn plan_build_state(
    destination: &Workspace,
    destination_root: &Path,
    facts: &StateFacts,
) -> BuildStatePlan {
    if !destination.build_directory.starts_with(destination_root) {
        if facts.destination_build_exists {
            return BuildStatePlan::Nothing(String::from(
                "the worktree's build directory already holds state of its own",
            ));
        }
        return BuildStatePlan::Nothing(String::from(
            "the worktree's build directory lies outside it, so the copy carried no build state there",
        ));
    }
    // A copied `target/` can be a link to a directory outside the worktree, and a clean through it would delete the
    //  files of the checkout that link names, which this repair does not serve.
    if !facts.destination_build_is_inside || !facts.destination_target_is_inside {
        return BuildStatePlan::Nothing(String::from(
            "the build state is reached through a link that leaves the worktree, and a clean there would delete another directory's files",
        ));
    }
    // What a clean here would remove is the copy's state for the worktree's own crates, so nothing was carried when the
    //  source has no counterpart workspace.
    if !facts.source_has_the_workspace {
        return BuildStatePlan::Nothing(String::from(
            "the source has no such workspace, so no state was carried",
        ));
    }
    if facts.destination_build_exists {
        return BuildStatePlan::Clean;
    }
    return BuildStatePlan::Nothing(String::from(
        "the worktree's build directory is absent, so the copy carried no build state to clean",
    ));
}
