//! What:
//!  Plans the version bump of every published package that depends on a package whose version changed,
//!  and keeps the exact text of each package file before and after.
//! Why:
//!  One plan with many small helpers is easier to read as a folder than as a prefix,
//!  and this library answers that one question for the wrapper's `mono/dependent-version-bump` check.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `dependent_version_content.rs`:
//!   the repository content the dependent-version planner reads,
//!   and its two failure kinds.
//! - `dependent_version_imports.rs`:
//!   whether source text imports a package.
//! - `dependent_version_manifest.rs`:
//!   strict JSON reading of a manifest's name,
//!   version and dependency names.
//! - `dependent_version_paths.rs`:
//!   which paths the dependent-version planner reads:
//!   manifests,
//!   configuration,
//!   source.
//! - `dependent_version_release.rs`:
//!   patch bumps of plain release versions and `JSON.stringify` quoting.
//! - `dependent_version_graph.rs`:
//!   the dependency walk and the plan of dependent bumps.
//! - `dependent_version_states.rs`:
//!   every workspace manifest at both states,
//!   and which versions were raised.
//! - `dependent_version_bundled.rs`:
//!   which development dependencies each dependent bundles.
//! - `dependent_version_text.rs`:
//!   the byte-preserving rewrite of a manifest's top-level version.
//! - `dependent_version_yaml_lines_scalar.rs`:
//!   the answers dependent version yaml lines scalar holds:
//!   the scalar forms,
//!   and the spacing and indicator tests a line and its scalar both ask.
//! - `dependent_version_yaml_lines.rs`:
//!   one line of that YAML:
//!   its indentation,
//!   its key,
//!   and its scalar.
//! - `dependent_version_yaml.rs`:
//!   the block YAML subset the registry configuration is read with:
//!   a mapping,
//!   a sequence and a scalar.
//! - `dependent_version_publishable.rs`:
//!   publishable package names from the generated registry configuration.
//! - `dependent_version_plan.rs`:
//!   the dependent-version plan with exact manifest bytes before and after.
//! - `dependent_version_test_support.rs`:
//!   an in-memory workspace that answers the content seam and records every read,
//!   which the crate's own tests and the wrapper's differential fixtures read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // planning_version_bumps_of_dependents/index.ts: one `export * from './file'` per module below.
//! ```

/// The repository content the dependent-version planner reads,
/// and its two failure kinds.
pub(crate) mod dependent_version_content;

/// Which paths the dependent-version planner reads:
/// manifests,
/// configuration,
/// source.
pub(crate) mod dependent_version_paths;

/// Strict JSON reading of a manifest's name,
/// version and dependency names.
pub(crate) mod dependent_version_manifest;

/// Patch bumps of plain release versions and `JSON.stringify` quoting.
pub(crate) mod dependent_version_release;

/// The byte-preserving rewrite of a manifest's top-level version.
pub(crate) mod dependent_version_text;

/// Publishable package names from the generated registry configuration.
pub(crate) mod dependent_version_publishable;

/// The block YAML subset the registry configuration is read with:
/// a mapping,
/// a sequence and a scalar.
pub(crate) mod dependent_version_yaml;

/// The scalar forms and the spacing and indicator tests a line and its scalar
/// both ask.
pub(crate) mod dependent_version_yaml_lines_scalar;

/// One line of that YAML:
/// its indentation,
/// its key,
/// and its scalar.
pub(crate) mod dependent_version_yaml_lines;

/// Whether source text imports a package.
pub(crate) mod dependent_version_imports;

/// The dependency walk and the plan of dependent bumps.
pub(crate) mod dependent_version_graph;

/// Every workspace manifest at both states,
/// and which versions were raised.
pub(crate) mod dependent_version_states;

/// Which development dependencies each dependent bundles.
pub(crate) mod dependent_version_bundled;

/// The dependent-version plan with exact manifest bytes before and after.
pub(crate) mod dependent_version_plan;

/// An in-memory workspace that records reads.
///
/// It is a release module rather than a `#[cfg(test)]` one because the wrapper's own test modules read it:
/// a `#[cfg(test)]` module of a dependency is not compiled when the dependent crate builds its tests,
/// so a test-only module here could not be named from beside the program at all.
pub(crate) mod dependent_version_test_support;
