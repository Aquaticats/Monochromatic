//! What:
//!  The comparison of one package manifest between two commits,
//!  leaving out only version requirements of outside libraries.
//! Why:
//!  A nightly library update rewrites those version requirements,
//!  and root's copy needs replacing only for a change that can alter what root's code runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compareManifests(fromText, toText);
//! ```

/// Import the ordered set of library names whose version requirements were left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ignored = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The manifest tables that list dependencies,
/// at the top of a manifest and under each `[target.'cfg(..)']`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dependencyTables = ['dependencies', 'dev-dependencies', 'build-dependencies'] as const;
/// ```
const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
/// The dependency table key that states a version requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionKey = 'version';
/// ```
const VERSION_KEY: &str = "version";
/// The dependency table key that states a path dependency inside this project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathKey = 'path';
/// ```
const PATH_KEY: &str = "path";
/// The manifest table holding dependencies for one target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targetKey = 'target';
/// ```
const TARGET_KEY: &str = "target";
/// The manifest table holding a workspace's shared dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspaceKey = 'workspace';
/// ```
const WORKSPACE_KEY: &str = "workspace";

/// What one manifest comparison found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestComparison = { sameExceptOutsideLibraryVersions: boolean; ignoredVersionRequirements: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestComparison {
    /// Whether the two manifests are equal once outside library version requirements are left out.
    pub same_except_outside_library_versions: bool,
    /// Every library whose version requirement was left out,
    /// sorted by name.
    pub ignored_version_requirements: Vec<String>,
}

/// Remove the version requirement of each outside library from one dependency table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripDependencyVersions(dependencies: Record<string, unknown>, ignored: Set<string>): void
/// ```
fn strip_dependency_versions(
    dependencies: &mut toml::Table,
    ignored: &mut BTreeSet<String>,
) {
    for (name, value) in dependencies.iter_mut() {
        // What: `as_table_mut` yields the inline table of one dependency when it is written as a table.
        // Why:  only a dependency with no `path` key is an outside library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = asTable(value);
        // ```
        if let Some(detail) = value.as_table_mut() {
            if detail.contains_key(PATH_KEY) {
                continue;
            }
            if detail.remove(VERSION_KEY).is_some() {
                let _ = ignored.insert(name.clone());
            }
            continue;
        }
        // What: `matches!` tests whether a plain string dependency was written.
        // Why:  a string dependency carries only its version requirement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof value === 'string') { ... }
        // ```
        if matches!(value, toml::Value::String(_version)) {
            let _ = ignored.insert(name.clone());
            // What: an empty table keeps the dependency present while dropping its version text.
            // Why:  adding or removing a dependency must still differ between the two manifests.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // value = {};
            // ```
            *value = toml::Value::Table(toml::Table::new());
        }
    }
}

/// Remove outside library version requirements from the dependency tables of one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripDependencyTables(manifest: Record<string, unknown>, ignored: Set<string>): void
/// ```
fn strip_dependency_tables(
    manifest: &mut toml::Table,
    ignored: &mut BTreeSet<String>,
) {
    for name in DEPENDENCY_TABLES {
        // What: `get_mut` borrows one named value, and `and_then` reaches its table only when it is one.
        // Why:  most manifests lack most dependency tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const table = asTable(manifest[name]);
        // ```
        let Some(table) = manifest.get_mut(name).and_then(toml::Value::as_table_mut) else {
            continue;
        };
        strip_dependency_versions(table, ignored);
    }
}

/// Remove outside library version requirements from every dependency table of one manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripManifestVersions(manifest: Record<string, unknown>, ignored: Set<string>): void
/// ```
fn strip_manifest_versions(
    manifest: &mut toml::Table,
    ignored: &mut BTreeSet<String>,
) {
    strip_dependency_tables(manifest, ignored);
    // What: `if let Some(..)` walks each target table only when the manifest has `[target.*]` tables.
    // Why:  a dependency for one platform is still a dependency of the package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const target of Object.values(asTable(manifest.target) ?? {})) { ... }
    // ```
    if let Some(targets) = manifest
        .get_mut(TARGET_KEY)
        .and_then(toml::Value::as_table_mut)
    {
        for (_name, target) in targets.iter_mut() {
            if let Some(target_table) = target.as_table_mut() {
                strip_dependency_tables(target_table, ignored);
            }
        }
    }
    // What: `if let Some(..)` walks the workspace table only when the manifest has one.
    // Why:  a shared version requirement sits in `[workspace.dependencies]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workspace = asTable(manifest.workspace);
    // if (workspace) stripDependencyTables(workspace, ignored);
    // ```
    if let Some(workspace) = manifest
        .get_mut(WORKSPACE_KEY)
        .and_then(toml::Value::as_table_mut)
    {
        strip_dependency_tables(workspace, ignored);
    }
}

/// Parse one manifest text as TOML,
/// or name the reason it is not TOML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseManifest(text: string): Record<string, unknown> | Error
/// ```
fn parse_manifest(text: &str) -> Result<toml::Table, String> {
    // What: `match` takes the parsed table on success and the parse error on failure.
    // Why:  the caller needs one sentence saying the manifest is not TOML.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return parseToml(text); } catch (error) { return new Error(`the manifest is not TOML: ${error}`); }
    // ```
    return match toml::from_str(text) {
        Ok(manifest) => Ok(manifest),
        Err(error) => Err(format!("the manifest is not TOML: {error}")),
    };
}

/// Compare two manifest texts while leaving out only outside library version requirements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareManifests(fromText: string, toText: string): ManifestComparison | Error
/// ```
pub fn compare_manifests(
    from_text: &str,
    to_text: &str,
) -> Result<ManifestComparison, String> {
    // What: `parse_manifest` reads each manifest text into a table, and `?` returns its error.
    // Why:  a real parser reads every spelling of a dependency, a line search does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = parseManifest(fromText);
    // const to = parseManifest(toText);
    // ```
    let mut from_manifest: toml::Table = parse_manifest(from_text)?;
    let mut to_manifest: toml::Table = parse_manifest(to_text)?;
    // What: `ignored` collects every library name whose version requirement was stripped.
    // Why:  the answer names what was left out so nobody takes it for more than it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ignored = new Set<string>();
    // ```
    let mut ignored: BTreeSet<String> = BTreeSet::new();
    strip_manifest_versions(&mut from_manifest, &mut ignored);
    strip_manifest_versions(&mut to_manifest, &mut ignored);
    return Ok(ManifestComparison {
        same_except_outside_library_versions: from_manifest == to_manifest,
        ignored_version_requirements: ignored.into_iter().collect(),
    });
}

/// What:
///  The tests of the manifest comparison.
/// Why:
///  Only an outside library's version requirement may be left out of a manifest change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './root-part-changed-manifest.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "root_part_changed_manifest_tests.rs"]
mod root_part_changed_manifest_tests;
