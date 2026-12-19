//! What:
//!     Finds a package by name in this repository's `package/*/*/Cargo.toml` manifests.
//! Why:
//!     A bare package name must work from the repository root,
//!     which has no Cargo workspace for `cargo metadata` to search.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function findPackageManifestsInRepository(start: string, packageName: string): string[]
//! ```

/// What:
///     `CliError` carries the message when a repository manifest cannot be read or parsed.
/// Why:
///     The caller reports one plain line naming the path that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `fs` lists the repository's package folders and reads their manifests,
///     and `io::ErrorKind` tells an absent package folder apart from an unreadable one.
///     Its sibling `std::path::Path` only names paths and cannot read them.
/// Why:
///     A missing `package` folder is simply a repository with no packages to find,
///     while any other filesystem failure names the folder in an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `self` is this module's own standard-library I/O error type,
///     kept beside `fs` so only the error kind used below is named.
/// Why:
///     The check for a missing package folder compares an error's kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT' || error.code === 'ENOTDIR'`.
/// ```
use std::io::ErrorKind;
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
/// Why:
///     The search starts from a borrowed folder and returns owned manifest paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     The manifest name read in every package folder.
/// Why:
///     A repository package owns its name in its `Cargo.toml`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARGO_MANIFEST_NAME = 'Cargo.toml';
/// ```
const CARGO_MANIFEST_NAME: &str = "Cargo.toml";

/// What:
///     The file that marks this repository's root,
///     paired with the `[monorepo]` table header its content must hold.
/// Why:
///     Repository tools find the monorepo root through this marker,
///     not through a Git command or a parent `Cargo.toml`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MONOREPO_MANIFEST_NAME = 'mise.toml';
/// const MONOREPO_TABLE_NAME = 'monorepo';
/// ```
const MONOREPO_MANIFEST_NAME: &str = "mise.toml";
/// What:
///     The TOML table name that marks the monorepo root.
/// Why:
///     A `mise.toml` without this table belongs to another project and must be walked past.
const MONOREPO_TABLE_NAME: &str = "monorepo";

/// What:
///     `find_package_manifests_in_repository` finds the repository above `start` and lists matching manifests.
/// Why:
///     The caller resolves one match as a crate and refuses more than one as ambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findPackageManifestsInRepository(start: string, packageName: string): string[] {
///   const root = findRepositoryRoot(start);
///   if (root === undefined) return [];
///   return scanPackageManifests(root, packageName);
/// }
/// ```
pub(crate) fn find_package_manifests_in_repository(
    start: &Path,
    package_name: &str,
) -> Result<Vec<PathBuf>, CliError> {
    // A repository outside the marker is no repository this tool searches.
    let repository_root: PathBuf = match find_repository_root(start) {
        Some(root) => root,
        None => return Ok(Vec::new()),
    };
    // The repository keeps its packages exactly two folders below `package/`.
    let package_directory: PathBuf = repository_root.join("package");
    let category_entries = match fs::read_dir(&package_directory) {
        Ok(entries) => entries,
        // A missing or non-folder `package` entry means there are no package categories to search.
        Err(error) if is_absent_directory_error(&error) => return Ok(Vec::new()),
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read the repository package folder {}: {error}",
                package_directory.display()
            )));
        }
    };
    // `Vec::new()` is an empty growable list of matched manifest paths.
    let mut matched_manifests: Vec<PathBuf> = Vec::new();
    for category_entry_result in category_entries {
        // `entry` yields each directory entry or its filesystem error.
        let category_entry = match category_entry_result {
            Ok(entry) => entry,
            Err(error) => {
                return Err(CliError::new(format!(
                    "cannot list the repository package folder {}: {error}",
                    package_directory.display()
                )));
            }
        };
        let category_path: PathBuf = category_entry.path();
        // Files and links at category depth are not package categories.
        if !category_path.is_dir() {
            continue;
        }
        let package_entries = match fs::read_dir(&category_path) {
            Ok(entries) => entries,
            Err(error) => {
                return Err(CliError::new(format!(
                    "cannot read the package category folder {}: {error}",
                    category_path.display()
                )));
            }
        };
        for package_entry_result in package_entries {
            // `entry` yields each package folder or its filesystem error.
            let package_entry = match package_entry_result {
                Ok(entry) => entry,
                Err(error) => {
                    return Err(CliError::new(format!(
                        "cannot list the package category folder {}: {error}",
                        category_path.display()
                    )));
                }
            };
            let package_path: PathBuf = package_entry.path();
            // Files at package depth hold no crate manifest to read.
            if !package_path.is_dir() {
                continue;
            }
            let manifest_path: PathBuf = package_path.join(CARGO_MANIFEST_NAME);
            // A package folder without a regular manifest is not a Cargo package.
            if !manifest_path.is_file() {
                continue;
            }
            let manifest_text: String = match fs::read_to_string(&manifest_path) {
                Ok(text) => text,
                Err(error) if is_absent_directory_error(&error) => continue,
                Err(error) => {
                    return Err(CliError::new(format!(
                        "cannot read crate manifest {}: {error}",
                        manifest_path.display()
                    )));
                }
            };
            // `toml::Value` is a parsed TOML document for this manifest.
            let document: toml::Value = match toml::from_str(&manifest_text) {
                Ok(document) => document,
                Err(error) => {
                    return Err(CliError::new(format!(
                        "cannot parse crate manifest {}: {error}",
                        manifest_path.display()
                    )));
                }
            };
            // A manifest without `[package] name` names no package to match.
            let declared_name: Option<&str> = manifest_package_name(&document);
            if declared_name == Some(package_name) {
                matched_manifests.push(manifest_path);
            }
        }
    }
    // Sorting makes a two-package ambiguity name its paths in a stable order.
    matched_manifests.sort();
    return Ok(matched_manifests);
}

/// What:
///     `find_repository_root` walks from `start` to the filesystem root for the nearest `mise.toml` with `[monorepo]`.
/// Why:
///     This repository's own tools mark their monorepo root that way,
///     including this tool's TypeScript sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findRepositoryRoot(start: string): string | undefined {
///   for (const directory of ancestors(start)) {
///     const text = readTextFile(`${directory}/mise.toml`) ?? absent;
///     if (text !== absent && text.split('\n').some(isMonorepoHeaderLine)) return directory;
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn find_repository_root(start: &Path) -> Option<PathBuf> {
    for directory in start.ancestors() {
        let manifest_path: PathBuf = directory.join(MONOREPO_MANIFEST_NAME);
        // An unreadable or absent marker at one level is not this repository's root.
        let manifest_text: String = match fs::read_to_string(&manifest_path) {
            Ok(text) => text,
            Err(_) => continue,
        };
        if manifest_text.split('\n').any(is_monorepo_header_line) {
            // `Some(...)` wraps the found folder as the present answer.
            return Some(directory.to_path_buf());
        }
    }
    // `None` means no ancestor holds a `mise.toml` with a `[monorepo]` table.
    return None;
}

/// What:
///     `manifest_package_name` reads the string `[package] name` from a parsed `Cargo.toml`.
/// Why:
///     A parsed document is checked for a string package name without assuming every manifest is a package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifestPackageName(document: TomlValue): string | undefined {
///   const pkg = document['package'];
///   if (pkg === undefined) return undefined;
///   const name = pkg['name'];
///   return typeof name === 'string' ? name : undefined;
/// }
/// ```
fn manifest_package_name(document: &toml::Value) -> Option<&str> {
    // What:     `?` returns `None` early when the value before it is `None`,
    //           and otherwise yields the wrapped value.
    // Why:      A manifest with no `[package]` table has no package name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const package = document['package']; if (package === undefined) return undefined;
    // ```
    let package: &toml::Value = document.get("package")?;
    // `?` returns `None` early because a package table without a `name` key has no package name.
    let name: &toml::Value = package.get("name")?;
    // `as_str` yields the name only when the TOML value is a string.
    return name.as_str();
}

/// What:
///     `is_monorepo_header_line` says whether one line is the `[monorepo]` TOML table header.
/// Why:
///     The same line shapes this repository's `MISE_MONOREPO` marker accepts must work here,
///     and a header quoted inside a value must not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMonorepoHeaderLine(line: string): boolean {
///   const bare = line.trim();
///   if (!bare.startsWith('[')) return false;
///   const closing = bare.indexOf(']');
///   if (closing === -1) return false;
///   if (bare.slice(1, closing).trim() !== 'monorepo') return false;
///   const rest = bare.slice(closing + 1).trimStart();
///   return rest === '' || rest.startsWith('#');
/// }
/// ```
fn is_monorepo_header_line(line: &str) -> bool {
    // Trimming drops CR from CRLF and spaces around the header.
    let bare: &str = line.trim();
    if !bare.starts_with('[') {
        return false;
    }
    // `find` locates the closing bracket; an array-of-tables `[[monorepo]]` has a different name.
    let closing_index: usize = match bare.find(']') {
        Some(index) => index,
        None => return false,
    };
    // The table name between the brackets ignores TOML spacing around the key.
    let table_name: &str = bare[1..closing_index].trim();
    if table_name != MONOREPO_TABLE_NAME {
        return false;
    }
    // Only nothing or a comment may follow a table header on its line.
    let rest: &str = bare[closing_index + 1..].trim_start();
    return rest.is_empty() || rest.starts_with('#');
}

/// What:
///     `is_absent_directory_error` says whether a directory read failed because the path is not there.
/// Why:
///     A repository with no `package` folder has no matches,
///     while an unreadable folder names its error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAbsentDirectoryError(error: Error): boolean {
///   return error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// }
/// ```
fn is_absent_directory_error(error: &std::io::Error) -> bool {
    return matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "repository_crate_search_tests.rs"]
mod tests;
