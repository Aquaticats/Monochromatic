//! What:
//!     Finds a package by name in this repository's `package/*/*/Cargo.toml` manifests.
//! Why:
//!     A bare package name must work from the repository root,
//!     which has no Cargo workspace for `cargo metadata` to search.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function searchRepositoryForPackage(start: string, packageName: string): RepositorySearch
//! ```

/// What:
///     `fs` lists the repository's package folders and reads their manifests,
///     and `io::ErrorKind` tells an absent package folder apart from an unreadable one.
///     Its sibling `std::path::Path` only names paths and cannot read them.
/// Why:
///     A missing `package` folder is simply a repository with no packages to find,
///     while an unreadable folder or manifest is recorded for the final not-found message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync, symlinkMetadataSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `ErrorKind` is the standard library's classification of an I/O error.
///     Its sibling shape is inspecting `raw_os_error`,
///     which is platform-specific.
/// Why:
///     The check for a missing package folder or manifest errors compares an error's kind.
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
///     The TypeScript `MISE_MONOREPO` root marker finds the monorepo root through this file,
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
///     One repository path the scan could not read or parse,
///     with the plain reason.
/// Why:
///     An unreadable or unparsable manifest never blocks a lookup,
///     but the final not-found message must name what the scan skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SkippedRepositoryEntry = { path: string; problem: string };
/// ```
pub(crate) struct SkippedRepositoryEntry {
    /// Path of the folder or manifest that could not be read or parsed.
    pub(crate) path: PathBuf,
    /// Plain description of why that path was skipped.
    pub(crate) problem: String,
}

/// What:
///     The outcome of searching this repository for one package name.
/// Why:
///     The caller resolves a single match,
///     refuses several matches,
///     and builds the final not-found message from the root and skipped entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositorySearch = {
///   repositoryRoot: string | undefined;
///   matches: string[];
///   skipped: SkippedRepositoryEntry[];
/// };
/// ```
pub(crate) struct RepositorySearch {
    /// The nearest repository root marker found above the start folder.
    pub(crate) repository_root: Option<PathBuf>,
    /// Matching manifests in sorted path order.
    pub(crate) matches: Vec<PathBuf>,
    /// Folders and manifests skipped because they could not be read or parsed.
    pub(crate) skipped: Vec<SkippedRepositoryEntry>,
}

/// What:
///     `search_repository_for_package` finds the repository above `start` and lists matching manifests.
/// Why:
///     The caller resolves one match as a crate,
///     refuses more than one as ambiguous,
///     and reports skipped paths only when nothing matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchRepositoryForPackage(start: string, packageName: string): RepositorySearch {
///   const root = findRepositoryRoot(start);
///   if (root === undefined) return { repositoryRoot: undefined, matches: [], skipped: [] };
///   return scanPackageManifests(root, packageName);
/// }
/// ```
pub(crate) fn search_repository_for_package(
    start: &Path,
    package_name: &str,
) -> RepositorySearch {
    // A repository outside the marker is no repository this tool searches.
    let repository_root: Option<PathBuf> = find_repository_root(start);
    let Some(repository_root_path) = repository_root else {
        return RepositorySearch {
            repository_root: None,
            matches: Vec::new(),
            skipped: Vec::new(),
        };
    };
    // The repository keeps its packages exactly two folders below `package/`.
    let package_directory: PathBuf = repository_root_path.join("package");
    // `Vec::new()` is an empty growable list of matched manifest paths.
    let mut matched_manifests: Vec<PathBuf> = Vec::new();
    // `Vec::new()` is an empty growable list of skipped paths.
    let mut skipped: Vec<SkippedRepositoryEntry> = Vec::new();
    let category_entries = match fs::read_dir(&package_directory) {
        Ok(entries) => entries,
        // A missing or non-folder `package` entry means there are no package categories to search.
        Err(error) if is_absent_path_error(&error) => {
            return RepositorySearch {
                repository_root: Some(repository_root_path),
                matches: matched_manifests,
                skipped,
            };
        }
        Err(error) => {
            skipped.push(SkippedRepositoryEntry {
                problem: format!("cannot read package folder: {error}"),
                path: package_directory,
            });
            return RepositorySearch {
                repository_root: Some(repository_root_path),
                matches: matched_manifests,
                skipped,
            };
        }
    };
    // `flatten` keeps each readable directory entry and drops an entry the listing could not yield.
    for category_entry in category_entries.flatten() {
        let category_path: PathBuf = category_entry.path();
        // Files and symbolic links at category depth are not package categories.
        if !is_real_directory(&category_path) {
            continue;
        }
        let package_entries = match fs::read_dir(&category_path) {
            Ok(entries) => entries,
            Err(error) => {
                skipped.push(SkippedRepositoryEntry {
                    problem: format!("cannot read package category folder: {error}"),
                    path: category_path,
                });
                continue;
            }
        };
        // `flatten` keeps each readable package folder entry in this category.
        for package_entry in package_entries.flatten() {
            let package_path: PathBuf = package_entry.path();
            // Files and symbolic links at package depth are not package folders.
            if !is_real_directory(&package_path) {
                continue;
            }
            let manifest_path: PathBuf = package_path.join(CARGO_MANIFEST_NAME);
            let manifest_text: String = match fs::read_to_string(&manifest_path) {
                Ok(text) => text,
                // A package folder without a manifest has no crate manifest to read.
                Err(error) if is_absent_path_error(&error) => continue,
                Err(error) => {
                    skipped.push(SkippedRepositoryEntry {
                        problem: format!("cannot read crate manifest: {error}"),
                        path: manifest_path,
                    });
                    continue;
                }
            };
            // `toml::Value` is a parsed TOML document for this manifest.
            let document: toml::Value = match toml::from_str(&manifest_text) {
                Ok(document) => document,
                Err(error) => {
                    skipped.push(SkippedRepositoryEntry {
                        problem: format!("cannot parse crate manifest: {error}"),
                        path: manifest_path,
                    });
                    continue;
                }
            };
            // A manifest without `[package] name` names no package to match.
            let declared_name: Option<&str> = manifest_package_name(&document);
            if declared_name == Some(package_name) {
                matched_manifests.push(manifest_path);
            }
        }
    }
    return RepositorySearch {
        repository_root: Some(repository_root_path),
        matches: sort_manifest_paths(matched_manifests),
        skipped,
    };
}

/// What:
///     `sort_manifest_paths` returns the manifest paths in ascending path order.
/// Why:
///     Two matches are named in the same order on every filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortManifestPaths(manifests: string[]): string[] {
///   return [...manifests].sort();
/// }
/// ```
fn sort_manifest_paths(mut manifests: Vec<PathBuf>) -> Vec<PathBuf> {
    manifests.sort();
    return manifests;
}

/// What:
///     `is_real_directory` says whether a path itself is a directory,
///     not a symbolic link to one.
/// Why:
///     A symbolic link to a package must not count as a second package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRealDirectory(path: string): boolean {
///   return lstatSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
/// }
/// ```
fn is_real_directory(path: &Path) -> bool {
    return match fs::symlink_metadata(path) {
        Ok(metadata) => metadata.is_dir(),
        Err(_) => false,
    };
}

/// What:
///     `find_repository_root` walks from `start` to the filesystem root for the nearest `mise.toml` with `[monorepo]`.
/// Why:
///     The TypeScript `MISE_MONOREPO` marker finds the monorepo root that way.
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
fn find_repository_root(start: &Path) -> Option<PathBuf> {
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
///     `is_absent_path_error` says whether a read failed because the path is not there.
/// Why:
///     A missing package folder or manifest is skipped without a message,
///     while an unreadable one is recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAbsentPathError(error: Error): boolean {
///   return error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// }
/// ```
fn is_absent_path_error(error: &std::io::Error) -> bool {
    return matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "repository_crate_search_tests.rs"]
mod tests;
