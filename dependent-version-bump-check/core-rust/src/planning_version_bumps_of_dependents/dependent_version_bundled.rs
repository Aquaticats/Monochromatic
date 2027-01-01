//! What:
//! Decide which development dependencies each dependent bundles,
//! reading source only where an edge could carry a raised version.
//! Why:
//! A development dependency ships inside a dependent only when its non-test source imports it.
//! Scanning every package's source on every commit would read the whole workspace,
//! so,
//! as in the incumbent (`dependent-bump-workflow.ts:176-278`),
//! only dependents that could reach a raised package if every development dependency were bundled are scanned,
//! and only for edges that lead toward a raised package.
//!
//! `dependent-bump-workflow.ts` was deleted on 2026-10-13 in `642b6d72cb` with the TypeScript wrapper,
//!  and `git show 642b6d72cb^:package/git-policy/cli/src/optional/repository-policy/dependent-bump-workflow.ts` reads it there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await bundledDevelopmentEdges({ reader, states, bumpedNames });
//! ```

/// What:
/// `use` brings names from sibling files and the standard library into this file.
/// Why:
///  The superset walk is the plan's own walk;
/// source paths and imports have their own modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { transitiveDependentNames } from './dependent_version_graph.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_content::{
    ContentUnavailable,
    TrackedPath,
    WorkspaceContent,
};
/// The superset walk over every edge.
use crate::planning_version_bumps_of_dependents::dependent_version_graph::{
    WorkspaceNode,
    transitive_dependent_names,
};
/// The specifier scan.
use crate::planning_version_bumps_of_dependents::dependent_version_imports::imports_package;
/// Which tracked paths are a package's non-test source.
use crate::planning_version_bumps_of_dependents::dependent_version_paths::is_non_test_source_path;
/// Which package directory a tracked path belongs to.
use crate::planning_version_bumps_of_dependents::dependent_version_paths::package_directory_of;
/// One manifest's facts and directory.
use crate::planning_version_bumps_of_dependents::dependent_version_states::ManifestState;
/// A hash-based map from a package directory to its tracked paths.
use std::collections::HashMap;
/// A hash-based set of relevant names.
use std::collections::HashSet;

/// What:
/// The development dependencies of one dependent that could carry a raised version.
/// Why:
///  An edge to a package outside the superset and the raised set leads nowhere;
/// a self edge is never an edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// state.current.devDependencyNames.filter(name => relevant.has(name) && name !== state.current.name);
/// ```
fn candidate_edges(
    state: &ManifestState,
    relevant: &HashSet<String>,
) -> Vec<String> {
    let mut edges: Vec<String> = Vec::new();
    for name in &state.facts.dev_dependency_names {
        if relevant.contains(name) && *name != state.facts.name {
            edges.push(name.clone());
        }
    }
    return edges;
}

/// What:
/// The texts of a package's non-test source files.
/// `String::from_utf8_lossy` replaces bytes that are not UTF-8 with U+FFFD,
/// as the incumbent's lenient decoder does.
/// Why:
///  A source file only needs scanning for specifiers,
/// so undecodable bytes are not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all((await reader.sourceFiles(directory)).filter(isSource).map(file => file.text()));
/// ```
fn source_texts(
    content: &mut dyn WorkspaceContent,
    tracked_in_directory: &[&TrackedPath],
    directory: &[u8],
) -> Result<Vec<String>, ContentUnavailable> {
    let mut texts: Vec<String> = Vec::new();
    for entry in tracked_in_directory {
        if is_non_test_source_path(directory, &entry.path) {
            let bytes: Vec<u8> = content.candidate_bytes(&entry.path)?;
            texts.push(String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    return Ok(texts);
}

/// What:
/// For each state,
/// in order,
/// the development dependencies its source imports among those that could carry a raised version.
/// `Vec<Vec<String>>` is one list per state.
/// Why:
///  These become edges of the plan's walk alongside the runtime edges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function bundledDevelopmentEdges({ reader, states, bumpedNames }): Map<string, string[]>;
/// ```
pub(crate) fn bundled_development_edges(
    content: &mut dyn WorkspaceContent,
    tracked: &[TrackedPath],
    states: &[ManifestState],
    bumped_names: &[String],
) -> Result<Vec<Vec<String>>, ContentUnavailable> {
    let mut every_edge: Vec<WorkspaceNode> = Vec::new();
    for state in states {
        every_edge.push(WorkspaceNode {
            name: state.facts.name.clone(),
            directory: state.directory.clone(),
            version: None,
            edge_names: [
                state.facts.runtime_dependency_names.as_slice(),
                state.facts.dev_dependency_names.as_slice(),
            ]
            .concat(),
        });
    }
    let mut relevant: HashSet<String> = transitive_dependent_names(&every_edge, bumped_names);
    relevant.extend(bumped_names.iter().cloned());
    // What:     `HashMap<&[u8], Vec<&TrackedPath>>` maps a package directory to the tracked paths in it;
    //           both the directory and the paths are borrowed from the list, not copied.
    //           `.entry(k).or_default().push(x)` appends to the directory's list, making it first when new.
    // Why:      One pass over the tracked paths serves every package.
    //           Going over all of them again for each package grew with packages times tracked files
    //           (`tests/time_grows_linearly.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byDirectory = Map.groupBy(tracked, entry => packageDirectoryOf(entry.path));
    // ```
    let mut by_directory: HashMap<&[u8], Vec<&TrackedPath>> = HashMap::new();
    for entry in tracked {
        if let Some(directory) = package_directory_of(&entry.path) {
            by_directory.entry(directory).or_default().push(entry);
        }
    }
    let mut bundled: Vec<Vec<String>> = Vec::new();
    for state in states {
        // The incumbent also skips a dependent outside the superset. That test is implied:
        // an edge to a relevant workspace package puts the dependent in the superset.
        let candidates: Vec<String> = candidate_edges(state, &relevant);
        if candidates.is_empty() {
            bundled.push(Vec::new());
            continue;
        }
        // What:     `match` on `.get(..)`: the directory's list, or an empty one when nothing in it is tracked.
        //           `&[]` is an empty borrowed list.
        // Why:      Only this package's own paths are looked at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const own = byDirectory.get(state.directory) ?? [];
        // ```
        let own: &[&TrackedPath] = match by_directory.get(state.directory.as_slice()) {
            Some(found) => found,
            None => &[],
        };
        let texts: Vec<String> = source_texts(content, own, &state.directory)?;
        let mut imported: Vec<String> = Vec::new();
        for name in candidates {
            // The first text that imports the package settles it, as `any` stopped at the first match.
            let mut found: bool = false;
            for text in &texts {
                if imports_package(text, &name) {
                    found = true;
                    break;
                }
            }
            if found {
                imported.push(name);
            }
        }
        bundled.push(imported);
    }
    return Ok(bundled);
}

/// Which dependents are scanned,
/// which edges are confirmed,
/// and which files are read.
#[cfg(test)]
#[path = "dependent_version_bundled_tests.rs"]
mod tests;
