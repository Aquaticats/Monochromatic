//! What:
//! Plan patch bumps for publishable dependents of packages whose version differs from the base,
//! with the exact manifest bytes before and after each bump.
//! Why:
//! This is the one planner behind both entry points:
//! the commit-time policy and the release workflow's ripple,
//! which will call the native wrapper's direct fix.
//! It is the incumbent's `planWorkspaceBumps` (`dependent-bump-workflow.ts:280-388`) over the content seam:
//! it starts no Git process and reads no file.
//!
//! `dependent-bump-workflow.ts` was deleted on 2026-10-13 in `642b6d72cb` with the TypeScript wrapper,
//!  and `git show 642b6d72cb^:package/git-policy/cli/src/optional/repository-policy/dependent-bump-workflow.ts` reads it there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const plan = await planWorkspaceBumps(reader);
//! ```

/// What:
/// `use` brings names from sibling files into this file.
/// Why:
///  Each step of the plan has its own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readManifestStates, bumpedNames } from './dependent_version_states.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_bundled::bundled_development_edges;
/// The content seam and its failures.
use crate::planning_version_bumps_of_dependents::dependent_version_content::{
    PlanError,
    TrackedMode,
    TrackedPath,
    WhatMakesAPolicyCheckIncomplete,
    WorkspaceContent,
};
/// The dependency walk and the bump plan.
use crate::planning_version_bumps_of_dependents::dependent_version_graph::{
    PlannedBump,
    WorkspaceNode,
    plan_dependent_bumps,
};
/// Strict decoding of a manifest and the registry configuration,
/// and the manifest's facts.
use crate::planning_version_bumps_of_dependents::dependent_version_manifest::{
    read_manifest_facts,
    strict_text,
};
/// The registry configuration's path.
use crate::planning_version_bumps_of_dependents::dependent_version_paths::PNPR_CONFIG_PATH;
/// The publish set from the registry configuration.
use crate::planning_version_bumps_of_dependents::dependent_version_publishable::read_publishable_names;
/// A dependent whose version cannot be bumped automatically.
use crate::planning_version_bumps_of_dependents::dependent_version_release::UnsupportedVersion;
/// Manifest states,
/// raised names and duplicate names.
use crate::planning_version_bumps_of_dependents::dependent_version_states::{
    ManifestState,
    bumped_names,
    duplicate_name,
    read_manifest_states,
};
/// The byte-preserving version rewrite.
use crate::planning_version_bumps_of_dependents::dependent_version_text::replace_manifest_version;
/// A hash-based map from a package name to its state.
use std::collections::HashMap;

/// What:
/// One dependent bump with the manifest change that performs it.
/// `Vec<u8>` holds exact file bytes.
/// Why:
///  The policy turns it into a full-content patch of a tracked file;
/// the release path writes `replacement` after checking the file still holds `original`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestBump = PlannedBump & { path: string; text: string; replacement: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestBump {
    /// The dependent,
    /// its directory and the version change.
    pub planned: PlannedBump,
    /// The manifest path.
    pub path: Vec<u8>,
    /// Its mode in the candidate state.
    pub mode: TrackedMode,
    /// Its exact current bytes.
    pub original: Vec<u8>,
    /// The same bytes with only the version value changed;
    /// a leading byte-order mark is kept.
    pub replacement: Vec<u8>,
}

/// What:
/// A completed plan.
/// Why:
///  The finding message names the raised packages;
/// the bumps are sorted by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkspaceBumpPlan = { bumpedNames: string[]; bumps: ManifestBump[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceBumpPlan {
    /// Packages whose version differs from the base,
    /// in manifest order.
    pub bumped_names: Vec<String>,
    /// Dependent bumps,
    /// sorted by name.
    pub bumps: Vec<ManifestBump>,
}

/// What:
/// How planning ended when nothing failed.
/// Why:
///  A dependent that needs a bump but holds no plain release stops the plan;
/// the policy reports it for a bump by hand,
/// the release path fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlanOutcome = { kind: 'planned'; plan: WorkspaceBumpPlan } | { kind: 'unsupported'; error: UnsupportedVersionError };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlanOutcome {
    /// Every needed bump was planned;
    /// the list may be empty.
    Planned(
        /// The plan.
        WorkspaceBumpPlan,
    ),
    /// The first dependent,
    /// in manifest order,
    /// whose version cannot be bumped.
    Unsupported(
        /// The dependent and its version.
        UnsupportedVersion,
    ),
}

/// What:
/// The publishable names from the registry configuration.
/// Why:
///  Without the configuration,
/// or with one that lists no publishable name,
/// which dependents a raise reaches is unknown,
/// so the plan fails naming the file rather than reporting an empty ripple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const publishable = readPublishableNames(await reader.pnprConfigText());
/// ```
pub(crate) fn publishable_names(
    content: &mut dyn WorkspaceContent,
    tracked: &[TrackedPath],
) -> Result<Vec<String>, PlanError> {
    let mut found: Option<&TrackedPath> = None;
    for entry in tracked {
        if entry.path == PNPR_CONFIG_PATH {
            found = Some(entry);
            break;
        }
    }
    let Some(config) = found else {
        return Err(PlanError::WhatMakesAPolicyCheckIncomplete(
            WhatMakesAPolicyCheckIncomplete::PublishSetUnknown {
                path: PNPR_CONFIG_PATH.to_vec(),
                problem: String::from("it is not tracked in this repository"),
            },
        ));
    };
    let bytes: Vec<u8> = content.candidate_bytes(&config.path)?;
    let text: &str = strict_text(&config.path, &bytes)?;
    return match read_publishable_names(text) {
        Ok(names) => Ok(names),
        Err(problem) => Err(PlanError::WhatMakesAPolicyCheckIncomplete(
            WhatMakesAPolicyCheckIncomplete::PublishSetUnknown {
                path: PNPR_CONFIG_PATH.to_vec(),
                problem,
            },
        )),
    };
}

/// What:
/// The manifest change for one planned bump.
/// Why:
///  The edit rewrites the parsed text;
/// the original bytes before it (a byte-order mark) are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const replacement = replaceManifestVersion({ path, text, from, to });
/// ```
fn manifest_bump(
    planned: PlannedBump,
    state: &ManifestState,
) -> Result<ManifestBump, PlanError> {
    let edited: String = replace_manifest_version(
        &state.path,
        &state.text,
        &planned.bump.from,
        &planned.bump.to,
    )?;
    let prefix: &[u8] = &state.bytes[..state.bytes.len() - state.text.len()];
    return Ok(ManifestBump {
        planned,
        path: state.path.clone(),
        mode: state.mode,
        original: state.bytes.clone(),
        replacement: [prefix, edited.as_bytes()].concat(),
    });
}

/// What:
/// Whether a merge-side manifest's bytes declare the given version.
/// Why:
/// A side manifest is a comparison reference,
/// not a candidate state,
/// so unreadable side bytes mean the rise did not come from that side instead of stopping the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeSideDeclares(path: Uint8Array, bytes: Uint8Array, wanted: string | null): boolean;
/// ```
fn merge_side_declares(
    path: &[u8],
    bytes: &[u8],
    wanted: Option<&[u16]>,
) -> bool {
    // `let Ok(...)` keeps a side manifest this reader cannot decode from matching any version.
    let Ok(text) = strict_text(path, bytes) else {
        return false;
    };
    let Ok(facts) = read_manifest_facts(path, text) else {
        return false;
    };
    return facts.version.as_deref() == wanted;
}

/// What:
/// Whether every version rise of this candidate came unchanged from a merge side parent.
/// Why:
/// A merge that only brings another branch's releases did not raise a version itself,
/// so its dependents need no ripple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function risesAllComeFromMergeSide(content: WorkspaceContent, states: ManifestState[]): boolean;
/// ```
fn rises_all_come_from_merge_side(
    content: &mut dyn WorkspaceContent,
    states: &[ManifestState],
) -> Result<bool, PlanError> {
    for state in states {
        let raised: bool =
            state.base_version.is_some() && state.facts.version != state.base_version;
        if !raised {
            continue;
        }
        let sides: Vec<Option<Vec<u8>>> = content.merge_side_bytes(state.path.as_slice())?;
        if sides.is_empty() {
            return Ok(false);
        }
        let mut from_side: bool = false;
        for side in sides {
            // `let Some(bytes)` skips a side parent that lacks the manifest.
            let Some(bytes) = side else {
                continue;
            };
            if merge_side_declares(
                state.path.as_slice(),
                bytes.as_slice(),
                state.facts.version.as_deref(),
            ) {
                from_side = true;
                break;
            }
        }
        if !from_side {
            return Ok(false);
        }
    }
    return Ok(true);
}

/// The outcome of a plan that bumps nothing,
/// for the named raised packages.
/// Why:
///  One early exit of `plan_workspace_bumps` ends with the empty plan,
/// and a named function takes the place of the closure that built it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plannedWithoutBumps = (bumpedNames: string[]) => ({ kind: 'Planned', bumpedNames, bumps: [] });
/// ```
fn planned_without_bumps(bumped_names: Vec<String>) -> PlanOutcome {
    return PlanOutcome::Planned(WorkspaceBumpPlan {
        bumped_names,
        bumps: Vec::new(),
    });
}

/// What:
/// Plan patch bumps for publishable dependents of raised packages.
/// Why:
///  Reads every manifest at both states;
/// the registry configuration only when a version was raised;
/// source files only of dependents whose development edges could carry a raised version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function planWorkspaceBumps(reader: WorkspaceFileReader): Promise<WorkspaceBumpPlan>;
/// ```
pub fn plan_workspace_bumps(content: &mut dyn WorkspaceContent) -> Result<PlanOutcome, PlanError> {
    let tracked: Vec<TrackedPath> = content.tracked_paths()?;
    let states: Vec<ManifestState> = read_manifest_states(content, &tracked)?;
    let bumped: Vec<String> = bumped_names(&states);
    if bumped.is_empty() {
        return Ok(planned_without_bumps(bumped));
    }
    if rises_all_come_from_merge_side(content, &states)? {
        return Ok(planned_without_bumps(Vec::new()));
    }
    let publishable: Vec<String> = publishable_names(content, &tracked)?;
    // `if let Some(...)` returns the first duplicate as the failure.
    if let Some(duplicate) = duplicate_name(&states) {
        return Err(PlanError::WhatMakesAPolicyCheckIncomplete(duplicate));
    }
    let bundled: Vec<Vec<String>> = bundled_development_edges(content, &tracked, &states, &bumped)?;
    // What: only packages that had a version at the base may receive a dependent bump.
    // Why:  a package absent from the first parent never had a version to rise above.
    // What:     `HashMap<&str, &ManifestState>` finds a package's state by its name, borrowing both.
    // Why:      Names are unique once the duplicate check passed, and one pass fills the map.
    //           Looking through every state for each published name, and again for each bump,
    //           grew with the square of the number of packages (`tests/time_grows_linearly.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statesByName = new Map(states.map(state => [state.facts.name, state]));
    // ```
    let mut states_by_name: HashMap<&str, &ManifestState> = HashMap::new();
    for state in &states {
        states_by_name.insert(state.facts.name.as_str(), state);
    }
    let mut bumpable: Vec<String> = Vec::new();
    for name in &publishable {
        // What:     `if let Some(x) = map.get(k) && condition` runs the block when the key is there
        //           and the condition holds.
        // Why:      The same test as before, without a search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statesByName.get(name)?.baseVersion !== undefined) bumpable.push(name);
        // ```
        if let Some(state) = states_by_name.get(name.as_str())
            && state.base_version.is_some()
        {
            bumpable.push(name.clone());
        }
    }
    // `.zip` pairs each state with its bundled edges.
    let mut nodes: Vec<WorkspaceNode> = Vec::new();
    for (state, edges) in states.iter().zip(bundled) {
        nodes.push(WorkspaceNode {
            name: state.facts.name.clone(),
            directory: state.directory.clone(),
            version: state.facts.version.clone(),
            edge_names: [state.facts.runtime_dependency_names.clone(), edges].concat(),
        });
    }
    let planned: Vec<PlannedBump> = match plan_dependent_bumps(&nodes, &bumped, &bumpable) {
        Ok(found) => found,
        Err(unsupported) => return Ok(PlanOutcome::Unsupported(unsupported)),
    };
    let mut bumps: Vec<ManifestBump> = Vec::new();
    for bump in planned {
        // Names are unique once the duplicate check passed, so this finds the one state.
        if let Some(state) = states_by_name.get(bump.name.as_str()) {
            bumps.push(manifest_bump(bump, state)?);
        }
    }
    return Ok(PlanOutcome::Planned(WorkspaceBumpPlan {
        bumped_names: bumped,
        bumps,
    }));
}

/// The plan over scripted workspaces,
/// including the incumbent's worktree ripple cases.
#[cfg(test)]
#[path = "dependent_version_plan_tests.rs"]
mod tests;
