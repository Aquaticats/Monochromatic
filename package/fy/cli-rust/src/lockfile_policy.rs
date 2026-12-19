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
///     `LockEntry` holds one parsed package record and its dependency names from a Cargo.lock file.
/// Why:
///     The root dependency check needs both the package identity and its dependency list from one parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockEntry = { package: LockPackage; dependencies: string[] };
/// ```
struct LockEntry {
    /// The package name,
    /// version and source read from the package table.
    package: LockPackage,
    /// Dependency strings Cargo listed for this package.
    dependencies: Vec<String>,
}

/// What:
///     `parse_lockfile_entries` reads every package record and its dependency strings from a Cargo.lock document.
/// Why:
///     Lockfiles are TOML,
///     and one parse answers both package verification and the generated root dependency check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseLockfileEntries(text: string, path: string): LockEntry[]
/// ```
fn parse_lockfile_entries(
    text: &str,
    path: &Path,
) -> Result<Vec<LockEntry>, CliError> {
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
    // `Vec::new()` is an empty growable list of parsed entries.
    let mut parsed: Vec<LockEntry> = Vec::new();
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
        // `dependencies` lists the packages this entry depends on; Cargo omits the key when empty.
        let mut dependencies: Vec<String> = Vec::new();
        match table.get("dependencies") {
            None => {}
            Some(toml::Value::Array(dependency_values)) => {
                for dependency in dependency_values {
                    // `as_str` refuses a malformed dependency entry.
                    let dependency_text: &str = match dependency.as_str() {
                        Some(dependency_text) => dependency_text,
                        None => {
                            return Err(CliError::new(format!(
                                "cannot read Cargo.lock at {}: package {name} has a non-string dependency",
                                path.display()
                            )));
                        }
                    };
                    dependencies.push(dependency_text.to_owned());
                }
            }
            Some(_) => {
                return Err(CliError::new(format!(
                    "cannot read Cargo.lock at {}: package {name} has a non-array `dependencies`",
                    path.display()
                )));
            }
        }
        parsed.push(LockEntry {
            package: LockPackage {
                name: name.to_owned(),
                version: version.to_owned(),
                source,
            },
            dependencies,
        });
    }
    return Ok(parsed);
}

/// What:
///     `parse_lockfile` reads the package records out of a Cargo.lock document.
/// Why:
///     Lockfile verification compares package identities without needing dependency lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseLockfile(text: string, path: string): LockPackage[] {
///   return parseLockfileEntries(text, path).map(entry => entry.package);
/// }
/// ```
pub(crate) fn parse_lockfile(
    text: &str,
    path: &Path,
) -> Result<Vec<LockPackage>, CliError> {
    // `?` returns a parse error or the validated entries list.
    let entries: Vec<LockEntry> = parse_lockfile_entries(text, path)?;
    // `Vec::new()` is an empty growable list of package identities.
    let mut packages: Vec<LockPackage> = Vec::new();
    for entry in entries {
        packages.push(entry.package);
    }
    return Ok(packages);
}

/// What:
///     `lockfile_pins_crates_io_package` reports whether the lock pins a package version at crates.io.
/// Why:
///     The generated manifest writes a plain crates.io Tokio dependency,
///     so path,
///     git or alternate-registry Tokio entries must keep the standard executor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockfilePinsCratesIoPackage(text: string, path: string, name: string, version: string): boolean {
///   return parseLockfile(text, path).some(p => p.name === name && p.version === version && p.source === "registry+https://github.com/rust-lang/crates.io-index");
/// }
/// ```
pub(crate) fn lockfile_pins_crates_io_package(
    text: &str,
    path: &Path,
    package_name: &str,
    version: &str,
) -> Result<bool, CliError> {
    // `parse_lockfile` reads every locked package identity or reports why the lock cannot be read.
    let packages = parse_lockfile(text, path)?;
    for package in packages {
        if package.name == package_name && package.version == version {
            // `as_deref` compares the optional source text with the crates.io registry source.
            return Ok(package.source.as_deref()
                == Some("registry+https://github.com/rust-lang/crates.io-index"));
        }
    }
    return Ok(false);
}

/// What:
///     `lockfile_has_generated_root` reports whether a lockfile holds the script's root record with its expected dependencies.
/// Why:
///     The fast path must re-resolve when an old entry lock names another script package
///     or lacks the Tokio dependency the current generated program adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockfileHasGeneratedRoot(text: string, path: string, rootName: string, expectedDependencies: string[]): boolean {
///   try {
///     const root = parseLockfileEntries(text, path).find(e => e.package.name === rootName && e.package.version === '0.0.0' && e.package.source === undefined);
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
    // `parse_lockfile_entries` parses and validates the lock once; a malformed lock is not trusted.
    let entries: Vec<LockEntry> = match parse_lockfile_entries(text, path) {
        Ok(entries) => entries,
        Err(_) => return false,
    };
    for entry in entries {
        // The root package has the script name, version 0.0.0 and no source entry.
        if entry.package.name == root_name
            && entry.package.version == "0.0.0"
            && entry.package.source.is_none()
        {
            // `locked_dependency_names` reads each Cargo dependency string's package name.
            let mut locked_dependency_names: Vec<&str> = Vec::new();
            for dependency in &entry.dependencies {
                // Cargo writes a name alone or a name followed by its version and source.
                let dependency_name: &str = dependency.split_whitespace().next().unwrap_or("");
                locked_dependency_names.push(dependency_name);
            }
            // `to_vec` copies the expected names so both lists can be sorted for comparison.
            let mut expected: Vec<&str> = expected_dependencies.to_vec();
            locked_dependency_names.sort();
            expected.sort();
            return locked_dependency_names == expected;
        }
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
