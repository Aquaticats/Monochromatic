//! What:
//!     Checks that the generated Cargo.lock pins no dependency version the called crate's lock does not pin.
//! Why:
//!     Cargo adds the generated root package when it resolves the script;
//!     every dependency version must stay equal to the called crate's own locked versions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function verifyGeneratedLockMatchesSource(source: LockPackage[], generated: LockPackage[], root: string): void
//! ```

/// What:
///     `CliError` carries the refusal message when a lockfile cannot be read or differs.
/// Why:
///     The tool refuses to run a call whose dependency versions left the crate's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `BTreeMap` counts how many times each source package record appears.
///     Its sibling `HashMap` has no deterministic order but is not needed here.
/// Why:
///     A lockfile can hold two versions of one package name;
///     counting complete records rejects a package that appears more often than the source lock allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Map.
/// ```
use std::collections::BTreeMap;
/// What:
///     `Path` is a borrowed path used only in error messages.
/// Why:
///     A parse failure names the lockfile that could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::Path;

/// What:
///     One `[[package]]` record from a Cargo.lock file.
/// Why:
///     Name,
///     version and source together identify the exact package Cargo selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockPackage = { name: string; version: string; source: string | undefined };
/// ```
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct LockPackage {
    /// Cargo package name.
    name: String,
    /// Exact locked version text.
    version: String,
    /// Registry or git source,
    /// absent for path packages and the root package.
    source: Option<String>,
}

/// What:
///     `parse_lockfile` reads the package records out of a Cargo.lock document.
/// Why:
///     Lockfiles are TOML,
///     and the `toml` crate already parses TOML in this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseLockfile(text: string, path: string): LockPackage[]
/// ```
pub(crate) fn parse_lockfile(
    text: &str,
    path: &Path,
) -> Result<Vec<LockPackage>, CliError> {
    // `from_str` parses the whole document as a TOML value tree.
    let document: toml::Value = match toml::from_str(text) {
        Ok(document) => document,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read Cargo.lock at {}: {error}",
                path.display()
            )));
        }
    };
    // A lockfile with no packages is empty; a non-array `package` value is malformed.
    let entries: &Vec<toml::Value> = match document.get("package") {
        None => return Ok(Vec::new()),
        Some(toml::Value::Array(entries)) => entries,
        Some(_) => {
            return Err(CliError::new(format!(
                "cannot read Cargo.lock at {}: `package` is not an array",
                path.display()
            )));
        }
    };
    // `Vec::new()` is an empty growable list of parsed records.
    let mut packages: Vec<LockPackage> = Vec::new();
    for entry in entries {
        // Each `[[package]]` entry must be a table.
        let table = match entry.as_table() {
            Some(table) => table,
            None => {
                return Err(CliError::new(format!(
                    "cannot read Cargo.lock at {}: a package entry is not a table",
                    path.display()
                )));
            }
        };
        let name: &str = match table.get("name").and_then(toml::Value::as_str) {
            Some(name) => name,
            None => {
                return Err(CliError::new(format!(
                    "cannot read Cargo.lock at {}: a package entry has no string `name`",
                    path.display()
                )));
            }
        };
        let version: &str = match table.get("version").and_then(toml::Value::as_str) {
            Some(version) => version,
            None => {
                return Err(CliError::new(format!(
                    "cannot read Cargo.lock at {}: package {name} has no string `version`",
                    path.display()
                )));
            }
        };
        // `source` may be absent for path packages, or a string for registry packages.
        let source: Option<String> = match table.get("source") {
            None => None,
            Some(toml::Value::String(source)) => Some(source.clone()),
            Some(_) => {
                return Err(CliError::new(format!(
                    "cannot read Cargo.lock at {}: package {name} has a non-string `source`",
                    path.display()
                )));
            }
        };
        packages.push(LockPackage {
            name: name.to_owned(),
            version: version.to_owned(),
            source,
        });
    }
    return Ok(packages);
}

/// What:
///     `locked_dependency_version` returns the one locked version satisfying a dependency requirement.
/// Why:
///     The generated program must name the exact Tokio version the called crate's Cargo.lock pins,
///     not a fresh resolution that could differ from the crate's locked build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedDependencyVersion(text: string, path: string, packageName: string, requirement: SemVerReq): string | undefined {
///   const matching = parseLockfile(text).filter(p => p.name === packageName && requirement.matches(semver.parse(p.version)));
///   if (matching.length === 0) return undefined;
///   if (matching.length > 1) throw new Error(...);
///   return matching[0].version;
/// }
/// ```
pub(crate) fn locked_dependency_version(
    text: &str,
    path: &Path,
    package_name: &str,
    requirement: &cargo_metadata::semver::VersionReq,
) -> Result<Option<String>, CliError> {
    // `parse_lockfile` reads every locked package record or reports why the lock cannot be read.
    let packages = parse_lockfile(text, path)?;
    // `matching_versions` collects every locked version of the dependency that satisfies the requirement.
    let mut matching_versions: Vec<String> = Vec::new();
    for package in packages {
        // Other package records cannot answer this dependency's locked version.
        if package.name != package_name {
            continue;
        }
        // `parse` checks the lock text is a real semantic version before matching it.
        let version = match cargo_metadata::semver::Version::parse(&package.version) {
            Ok(version) => version,
            Err(error) => {
                return Err(CliError::new(format!(
                    "cannot read Cargo.lock at {}: package {package_name} has version `{}` that Cargo cannot parse: {error}",
                    path.display(),
                    package.version
                )));
            }
        };
        // `matches` accepts only versions the called crate's manifest requirement allows.
        if requirement.matches(&version) {
            matching_versions.push(package.version);
        }
    }
    if matching_versions.is_empty() {
        // `None` reports that the lock pins no version satisfying the requirement.
        return Ok(None);
    }
    if matching_versions.len() > 1 {
        matching_versions.sort();
        return Err(CliError::new(format!(
            "the Cargo.lock at {} pins more than one {package_name} version matching `{requirement}`: {}; keep one version of {package_name} in the lock and retry",
            path.display(),
            matching_versions.join(", ")
        )));
    }
    // `remove(0)` takes the single matching owned version text out of the list.
    return Ok(Some(matching_versions.remove(0)));
}

/// What:
///     `lockfile_has_generated_root` reports whether a lockfile holds the script's root record with its expected dependencies.
/// Why:
///     The fast path must re-resolve when an old entry lock names another script package
///     or lacks the Tokio dependency the current generated program adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockfileHasGeneratedRoot(text: string, rootName: string, expectedDependencies: string[]): boolean {
///   try {
///     const root = parseLockfile(text).find(p => p.name === rootName && p.version === '0.0.0' && p.source === undefined);
///     return root !== undefined && sameNames(root.dependencies, expectedDependencies);
///   } catch { return false; }
/// }
/// ```
pub(crate) fn lockfile_has_generated_root(
    text: &str,
    path: &Path,
    root_name: &str,
    expected_dependencies: &[&str],
) -> bool {
    // `parse_lockfile` validates package names and versions and reports a malformed lock as untrusted.
    if parse_lockfile(text, path).is_err() {
        return false;
    }
    // `from_str` parses the whole lock document so the root record's dependency names can be read.
    let document: toml::Value = match toml::from_str(text) {
        Ok(document) => document,
        Err(_) => return false,
    };
    // A malformed package list is not trusted; the caller re-resolves it.
    let entries: &Vec<toml::Value> = match document.get("package") {
        Some(toml::Value::Array(entries)) => entries,
        _ => return false,
    };
    for entry in entries {
        // `as_table` skips non-table package entries in this readiness check.
        let table = match entry.as_table() {
            Some(table) => table,
            None => continue,
        };
        // `name` and `version` identify the root package record.
        let name: &str = table
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or("");
        let version: &str = table
            .get("version")
            .and_then(toml::Value::as_str)
            .unwrap_or("");
        // The root package is the generated script, which has no source entry.
        let has_source: bool = table.contains_key("source");
        if name != root_name || version != "0.0.0" || has_source {
            continue;
        }
        // `locked_dependency_names` reads the names the root record depends on.
        let mut locked_dependency_names: Vec<&str> = Vec::new();
        match table.get("dependencies") {
            None => {}
            Some(toml::Value::Array(dependencies)) => {
                for dependency in dependencies {
                    // `as_str` refuses a malformed dependency entry as untrusted.
                    let dependency_text: &str = match dependency.as_str() {
                        Some(dependency_text) => dependency_text,
                        None => return false,
                    };
                    // Cargo writes a name alone or a name followed by its version and source.
                    let dependency_name: &str = dependency_text
                        .split_whitespace()
                        .next()
                        .unwrap_or("");
                    locked_dependency_names.push(dependency_name);
                }
            }
            Some(_) => return false,
        }
        // `to_vec` copies the expected names so both lists can be sorted for comparison.
        let mut expected: Vec<&str> = expected_dependencies.to_vec();
        locked_dependency_names.sort();
        expected.sort();
        return locked_dependency_names == expected;
    }
    return false;
}

/// What:
///     `verify_generated_lock_matches_source` accepts the generated root package and rejects any other difference.
/// Why:
///     The copied lock governs every dependency version the generated call builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyGeneratedLockMatchesSource(source: LockPackage[], generated: LockPackage[], rootName: string): void {
///   const sourceCounts = new Map(...);
///   for (const pkg of generated.filter(p => !isRoot(p))) {
///     if (!sourceCounts.get(pkg)?.count) throw new Error(...);
///   }
/// }
/// ```
pub(crate) fn verify_generated_lock_matches_source(
    source: &[LockPackage],
    generated: &[LockPackage],
    root_name: &str,
) -> Result<(), CliError> {
    // The generated script's root package has the script's stem name and version 0.0.0.
    let mut root_count: usize = 0;
    // Records other than the root must each be pinned by the called crate's lock.
    let mut dependency_packages: Vec<&LockPackage> = Vec::new();
    for package in generated {
        if package.name == root_name && package.version == "0.0.0" && package.source.is_none() {
            root_count += 1;
        } else {
            dependency_packages.push(package);
        }
    }
    if root_count != 1 {
        return Err(CliError::new(format!(
            "the generated Cargo.lock has {root_count} root package records named {root_name} at version 0.0.0; expected one"
        )));
    }
    // Count each source record so duplicate names and versions are compared as a multiset.
    let mut source_counts: BTreeMap<&LockPackage, usize> = BTreeMap::new();
    for package in source {
        let count = source_counts.entry(package).or_insert(0);
        *count += 1;
    }
    for package in dependency_packages {
        // `get_mut` finds the matching record and lets its remaining count shrink.
        match source_counts.get_mut(package) {
            Some(count) if *count > 0 => {
                *count -= 1;
            }
            _ => {
                return Err(CliError::new(format!(
                    "the generated Cargo.lock resolved {} {} ({}), which is not pinned in the called crate's Cargo.lock; update the called crate's Cargo.lock with `cargo generate-lockfile` or `cargo update`, or restore the dependency it pins, then retry",
                    package.name,
                    package.version,
                    package.source.as_deref().unwrap_or("path package")
                )));
            }
        }
    }
    return Ok(());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "lockfile_policy_tests.rs"]
mod tests;
