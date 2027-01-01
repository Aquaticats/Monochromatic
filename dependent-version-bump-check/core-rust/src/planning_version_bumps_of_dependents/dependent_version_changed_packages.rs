//! What:
//!  Plan the patch rise of every registry package whose shipped content changed on
//!  the landing commit and whose version is not higher than its first parent's.
//! Why:
//!  The wrapper calls this plan on `main` for ordinary commits and merges.
//!  It reads the changed paths,
//!  each package manifest at both states,
//!  and the pnpr registry configuration through the content seam,
//!  and starts no process.
//!  The existing dependent plan runs after these rises and raises their dependents.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const plan = await planChangedPackageBumps({ reader, changedPaths });
//! ```

/// What:
///  The content seam,
///  failures and tracked paths.
/// Why:
///  Manifests and the registry list are read through the same provider the dependent plan uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlanError, TrackedMode, TrackedPath, WorkspaceContent } from './dependent_version_content.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_content::{
    PlanError,
    TrackedMode,
    TrackedPath,
    WorkspaceContent,
};
/// What:
///  UTF-16 ordering of package names.
/// Why:
///  The bumps keep the same settled order as the dependent plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utf16_order } from './dependent_version_graph.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_graph::{
    PlannedBump,
    utf16_order,
};
/// What:
///  Strict decoding of manifest and configuration text.
/// Why:
///  A non-UTF-8 file fails with its path instead of being guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { strict_text } from './dependent_version_manifest.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_manifest::strict_text;
/// What:
///  The manifest facts that decide shipped content.
/// Why:
///  `files` and built output entries tell which tracked paths a package ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PackageContentFacts, read_package_content_facts } from './dependent_version_manifest_content.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_manifest_content::{
    PackageContentFacts,
    read_package_content_facts,
};
/// What:
///  Which package directory a path belongs to.
/// Why:
///  Changed paths are grouped by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageDirectoryOf } from './dependent_version_paths.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_paths::package_directory_of;
/// What:
///  The existing plan types and the registry-name reader.
/// Why:
///  The policy turns a changed-package plan into the same manifest bump records as the
///  dependent plan and reuses its name ordering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ManifestBump, WorkspaceBumpPlan, publishable_names } from './dependent_version_plan.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_plan::{
    ManifestBump,
    WorkspaceBumpPlan,
    publishable_names,
};
/// What:
///  The unsupported-version record.
/// Why:
///  A version that cannot be raised automatically is reported,
///  not guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UnsupportedVersion } from './dependent_version_release.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_release::{
    ReleaseBump,
    UnsupportedVersion,
};
/// What:
///  Version comparison and the chosen patch rise.
/// Why:
///  A higher hand-written version stays;
///  an equal or lower one rises above the first parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VersionRise, choose_version_rise } from './dependent_version_semver.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_semver::{
    VersionRise,
    choose_version_rise,
};
/// What:
///  Which tracked paths a package ships.
/// Why:
///  Only a change to shipped content raises the version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { path_is_shipped } from './dependent_version_shipped.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_shipped::path_is_shipped;
/// What:
///  The exact top-level version rewrite.
/// Why:
///  The manifest keeps every other byte and only its version changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replace_manifest_version } from './dependent_version_text.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_text::replace_manifest_version;
/// What:
///  The standard library's hash-based map and set.
/// Why:
///  One lookup answers what a search of a list answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map and Set.
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// What:
///  How planning a changed-package rise ended.
/// Why:
///  The policy either gets bumps to apply or the first unsupported version to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangedPackagePlanOutcome = { kind: 'planned'; plan: WorkspaceBumpPlan } | { kind: 'unsupported'; error: UnsupportedVersion };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChangedPackagePlanOutcome {
    /// Every needed rise was planned;
    /// the list may be empty.
    Planned(
        /// The rises.
        WorkspaceBumpPlan,
    ),
    /// The first package whose version cannot be raised automatically.
    Unsupported(
        /// The package and its current version.
        UnsupportedVersion,
    ),
}

/// What:
///  The unique package directories changed paths touch,
///  in first appearance order.
/// Why:
///  A plan needs one manifest read per changed package,
///  not one per changed file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changed_package_directories(changedPaths): Uint8Array[];
/// ```
fn changed_package_directories(changed_paths: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut directories: Vec<Vec<u8>> = Vec::new();
    // What:     The directories already kept, as a set of borrowed slices beside the ordered list.
    // Why:      Searching the list for each changed path grew with paths times packages
    //           (`tests/time_grows_linearly.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Set<string>();
    // ```
    let mut seen: HashSet<&[u8]> = HashSet::new();
    for path in changed_paths {
        let Some(directory) = package_directory_of(path) else {
            continue;
        };
        if seen.insert(directory) {
            directories.push(directory.to_vec());
        }
    }
    return directories;
}

/// What:
///  `directory/package.json` as bytes.
/// Why:
///  Every package's manifest has that one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manifestPath = concat(directory, '/package.json');
/// ```
fn manifest_path_of(directory: &[u8]) -> Vec<u8> {
    return [directory, b"/package.json"].concat();
}

/// What:
///  The UTF-8 text of a manifest version.
/// Why:
///  SemVer is ASCII text;
///  an unpaired surrogate is not a version the bump can rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionText = (units) => new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(units));
/// ```
fn version_text(version: &[u16]) -> Option<String> {
    return String::from_utf16(version).ok();
}

/// What:
///  The manifest bump for one changed package with its chosen target version.
/// Why:
///  The policy reports the exact path and bytes to correct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifest_bump({ manifestPath, mode, text, bytes, planned }): ManifestBump;
/// ```
fn manifest_bump(
    manifest_path: &[u8],
    mode: TrackedMode,
    text: &str,
    bytes: &[u8],
    planned: PlannedBump,
) -> Result<ManifestBump, PlanError> {
    let edited: String = replace_manifest_version(
        manifest_path,
        text,
        planned.bump.from.as_str(),
        planned.bump.to.as_str(),
    )?;
    let replacement: Vec<u8> = edited.into_bytes();
    let prefix_length: usize = bytes.len() - text.len();
    let prefix: &[u8] = &bytes[..prefix_length];
    return Ok(ManifestBump {
        planned,
        path: manifest_path.to_vec(),
        mode,
        original: bytes.to_vec(),
        replacement: [prefix, replacement.as_slice()].concat(),
    });
}

/// What:
///  Plan patch rises for registry packages whose shipped content changed.
/// Why:
///  The caller passes every changed path of the landing commit;
///  only packages listed in the registry configuration and present at both states are judged,
///  and a manifest's base bytes supply the first parent's version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planChangedPackageBumps({ content, changedPaths }): ChangedPackagePlanOutcome;
/// ```
pub fn plan_changed_package_bumps(
    content: &mut dyn WorkspaceContent,
    changed_paths: &[Vec<u8>],
) -> Result<ChangedPackagePlanOutcome, PlanError> {
    let directories: Vec<Vec<u8>> = changed_package_directories(changed_paths);
    if directories.is_empty() {
        return Ok(ChangedPackagePlanOutcome::Planned(WorkspaceBumpPlan {
            bumped_names: Vec::new(),
            bumps: Vec::new(),
        }));
    }
    let tracked: Vec<TrackedPath> = content.tracked_paths()?;
    let publishable: Vec<String> = publishable_names(content, tracked.as_slice())?;
    // What:     Three indexes, each filled by one pass: every tracked path's mode, the published names,
    //           and the changed paths of each package directory. All borrow from the lists they index.
    //           `.or_insert(x)` keeps the first value stored for a key.
    // Why:      Each changed package looks itself up in them.
    //           Going over all tracked and all changed paths once for each package
    //           grew with the square of the number of packages (`tests/time_grows_linearly.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const modes = new Map(tracked.map(entry => [entry.path, entry.mode]));
    // const published = new Set(publishable);
    // const changedByDirectory = Map.groupBy(changedPaths, packageDirectoryOf);
    // ```
    let mut modes: HashMap<&[u8], TrackedMode> = HashMap::new();
    for entry in &tracked {
        modes.entry(entry.path.as_slice()).or_insert(entry.mode);
    }
    let mut published: HashSet<&str> = HashSet::new();
    for name in &publishable {
        published.insert(name.as_str());
    }
    let mut changed_by_directory: HashMap<&[u8], Vec<&[u8]>> = HashMap::new();
    for path in changed_paths {
        if let Some(directory) = package_directory_of(path) {
            changed_by_directory
                .entry(directory)
                .or_default()
                .push(path.as_slice());
        }
    }
    let mut bumps: Vec<ManifestBump> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for directory in &directories {
        let manifest_path: Vec<u8> = manifest_path_of(directory);
        let Some(mode) = modes.get(manifest_path.as_slice()).copied() else {
            continue;
        };
        let manifest_bytes: Vec<u8> = content.candidate_bytes(manifest_path.as_slice())?;
        let manifest_text: &str = strict_text(manifest_path.as_slice(), manifest_bytes.as_slice())?;
        let manifest: PackageContentFacts =
            read_package_content_facts(manifest_path.as_slice(), manifest_text)?;
        if !published.contains(manifest.name.as_str()) {
            continue;
        }
        let Some(base_manifest_bytes) = content.base_bytes(manifest_path.as_slice())? else {
            continue;
        };
        let base_text: &str =
            strict_text(manifest_path.as_slice(), base_manifest_bytes.as_slice())?;
        let base_manifest: PackageContentFacts =
            read_package_content_facts(manifest_path.as_slice(), base_text)?;
        let (Some(candidate_version), Some(base_version)) =
            (manifest.version.as_ref(), base_manifest.version.as_ref())
        else {
            continue;
        };
        // What:     A loop over this directory's changed paths, stopping at the first one the package publishes.
        //           `if let Some(x) = map.get(k)` runs when the directory has changed paths.
        // Why:      Only this package's own paths can change what it publishes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changed = changedByDirectory.get(directory)?.some(path => pathIsShipped(directory, path, manifest));
        // ```
        let mut changed: bool = false;
        if let Some(own) = changed_by_directory.get(directory.as_slice()) {
            for path in own {
                if path_is_shipped(directory.as_slice(), path, &manifest) {
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            continue;
        }
        let Some(candidate_text) = version_text(candidate_version.as_slice()) else {
            continue;
        };
        let Some(base_text_version) = version_text(base_version.as_slice()) else {
            continue;
        };
        let rise: VersionRise = choose_version_rise(
            manifest.name.as_str(),
            candidate_text.as_str(),
            base_text_version.as_str(),
        );
        match rise {
            VersionRise::Keep => {}
            VersionRise::Unsupported(unsupported) => {
                return Ok(ChangedPackagePlanOutcome::Unsupported(unsupported));
            }
            VersionRise::Bump(bump) => {
                names.push(manifest.name.clone());
                let planned: PlannedBump = PlannedBump {
                    name: manifest.name.clone(),
                    directory: directory.clone(),
                    bump: ReleaseBump {
                        from: bump.from.clone(),
                        to: bump.to.clone(),
                    },
                };
                bumps.push(manifest_bump(
                    manifest_path.as_slice(),
                    mode,
                    manifest_text,
                    manifest_bytes.as_slice(),
                    planned,
                )?);
            }
        }
    }
    bumps.sort_by(|left: &ManifestBump, right: &ManifestBump| {
        return utf16_order(&left.planned.name, &right.planned.name);
    });
    names.sort_by(|left: &String, right: &String| return utf16_order(left, right));
    return Ok(ChangedPackagePlanOutcome::Planned(WorkspaceBumpPlan {
        bumped_names: names,
        bumps,
    }));
}

/// Changed-package planning controls.
#[cfg(test)]
#[path = "dependent_version_changed_packages_tests.rs"]
mod tests;
