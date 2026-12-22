//! What:
//!  The targets of a Rust crate and their roots,
//!  read from `Cargo.toml` without running Cargo.
//! Why:
//!  Test scope needs the library's name and root and the declared test targets,
//!  and this repository writes those as single-line `name` and `path` keys.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/rust-crate-modules.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseCargoTargets, type CrateTargets, type TestTarget } from './rust-crate-modules.ts';
//! ```

/// Import the tooling refusal type for a manifest with no package name.
use crate::rust_module_error::CargoMutantsToolingError;
/// Import path resolution for the target roots.
use crate::rust_module_paths::resolve_path;
/// Import JSON serialization so fixture tests compare target shapes directly.
use serde::Serialize;
/// Import path types for the crate directory.
use std::path::Path;

/// One test target of a crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestTarget = { name: string; root: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestTarget {
    /// Name nextest shows after the package name.
    pub name: String,
    /// Absolute path of the target's root source file.
    pub root: String,
}

/// The targets of a crate that tests can live in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateTargets = { libraryName: string; libraryRoot: string; testTargets: TestTarget[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrateTargets {
    /// Name other targets use to reach the library.
    pub library_name: String,
    /// Absolute path of the library's root source file.
    pub library_root: String,
    /// Declared test targets in manifest order.
    pub test_targets: Vec<TestTarget>,
}

/// One manifest section and the keys read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CargoSection = { table: string; name?: string; path?: string };
/// ```
struct CargoSection {
    /// Section name with brackets removed.
    table: String,
    /// Quoted `name = "..."` value when present.
    name: Option<String>,
    /// Quoted `path = "..."` value when present.
    path: Option<String>,
}

/// Read a single-line `name = "value"` or `path = "value"` pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedPair(line: string): [string, string] | [] { ... }
/// ```
fn quoted_pair(line: &str) -> Option<(String, String)> {
    // Position of the equals sign, or nothing when the line has none.
    let at: usize = line.find('=')?;
    // Key text in front of the equals sign.
    let key: &str = line[..at].trim();
    // Value text after the equals sign.
    let value: &str = line[at + 1..].trim();
    if key != "name" && key != "path" {
        return None;
    }
    if !value.starts_with('"') {
        return None;
    }
    // Position of the closing quote after the opening one.
    let offset: usize = value[1..].find('"')?;
    let end: usize = offset + 1;
    return Some((String::from(key), String::from(&value[1..end])));
}

/// Read the targets a crate declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCargoTargets({ manifest, directory }): CrateTargets { ... }
/// ```
pub fn parse_cargo_targets(
    manifest: &str,
    directory: &str,
) -> Result<CrateTargets, CargoMutantsToolingError> {
    // Sections in file order, each carrying the keys read from it.
    let mut sections: Vec<CargoSection> = vec![CargoSection {
        table: String::new(),
        name: None,
        path: None,
    }];
    for line in manifest.split('\n') {
        // The line without surrounding blanks.
        let text: &str = line.trim();
        if text.starts_with('[') && text.ends_with(']') {
            // Header with every bracket removed, as the TypeScript reads it.
            let table: String = text.replace(['[', ']'], "");
            sections.push(CargoSection {
                table,
                name: None,
                path: None,
            });
        } else {
            // Pair read from a key line, or nothing for any other line.
            let pair: Option<(String, String)> = quoted_pair(text);
            // Section the line belongs to.
            let current: CargoSection = match sections.pop() {
                Some(found) => found,
                None => continue,
            };
            // Section updated with the pair's value when it names a read key.
            let updated: CargoSection = match pair {
                Some((key, value)) => {
                    let mut next_section: CargoSection = current;
                    if key == "name" {
                        next_section.name = Some(value);
                    } else {
                        next_section.path = Some(value);
                    }
                    next_section
                }
                None => current,
            };
            sections.push(updated);
        }
    }
    // The package name from the first `[package]` section.
    let package_name: Option<String> = match sections
        .iter()
        .find(|section| return section.table == "package")
    {
        Some(section) => section.name.clone(),
        None => None,
    };
    // Package name or the refusal the TypeScript raises.
    let found_package: String = match package_name {
        Some(name) => name,
        None => return Err(CargoMutantsToolingError::MissingPackageName),
    };
    // First `[lib]` section, when the manifest has one.
    let library: Option<&CargoSection> = sections
        .iter()
        .find(|section| return section.table == "lib");
    // Library name from the section or derived from the package name.
    let library_name: String = match library.and_then(|section| return section.name.clone()) {
        Some(name) => name,
        None => found_package.replace('-', "_"),
    };
    // Library path from the section or the default root.
    let library_path: String = match library.and_then(|section| return section.path.clone()) {
        Some(path) => path,
        None => String::from("src/lib.rs"),
    };
    // Library root resolved against the crate directory.
    let library_root: String = resolve_path(Path::new(directory), &library_path)
        .to_string_lossy()
        .into_owned();
    // Declared test targets in manifest order.
    let mut test_targets: Vec<TestTarget> = Vec::new();
    for section in &sections {
        if section.table != "test" {
            continue;
        }
        // Test target name, which the TypeScript requires before listing a target.
        let name: String = match &section.name {
            Some(found) => found.clone(),
            None => continue,
        };
        // Target path from the table or the default below `tests`.
        let path: String = match &section.path {
            Some(found) => found.clone(),
            None => format!("tests/{name}.rs"),
        };
        // Target root resolved against the crate directory.
        let root: String = resolve_path(Path::new(directory), &path)
            .to_string_lossy()
            .into_owned();
        test_targets.push(TestTarget {
            name,
            root,
        });
    }
    return Ok(CrateTargets {
        library_name,
        library_root,
        test_targets,
    });
}

/// Captured Cargo target parsing fixture cases.
#[cfg(test)]
#[path = "rust_module_cargo_target_cases_tests.rs"]
mod tests;
