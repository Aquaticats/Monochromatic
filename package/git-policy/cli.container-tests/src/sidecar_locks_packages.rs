//! What:
//!  Lock package reading,
//!  Cargo tree label reading and stale dependency comparison.
//! Why:
//!  The sidecar check compares the subject's resolved package set with each sidecar's lock
//!  without reading or writing any lock file itself.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-lock-check-the-lock-reading.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { lockedPackages, staleDependencies } from './native-sidecar-lock-check.ts';
//! ```

/// Import the locale comparator and the JavaScript code-unit order helpers.
use crate::sidecar_locks_collation::{
    compare_collated,
    sort_code_units,
};
/// Import the shared records and refusal type.
use crate::sidecar_locks_types::{
    LockedPackage,
    SidecarLockError,
    StaleDependency,
};
/// Import JSON values for the metadata document.
use serde_json::Value;
/// Import the name-to-versions map for sidecar packages and duplicate positions.
use std::collections::HashMap;

/// What:
///  Remove trailing JavaScript whitespace,
///  including a byte-order mark,
///  from a string.
/// Why:
///  Cargo tree labels end with `\n`,
///  `\r\n` or extra blank lines that `trimEnd` removes before splitting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimEndJs(text: string): string { return text.trimEnd(); }
/// ```
fn trim_end_js(text: &str) -> &str {
    let mut end: usize = text.len();
    for (position, character) in text.char_indices().rev() {
        if character.is_whitespace() || character == '\u{feff}' {
            end = position;
            continue;
        }
        break;
    }
    return &text[..end];
}

/// What:
///  Split one line at its first space,
///  keeping the rest or its first segment up to the second space.
/// Why:
///  JavaScript's `line.split(' ', 2)` takes the package name and first version field and ignores later markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [name, version] = line.trimEnd().split(' ', 2);
/// ```
fn split_space_limit_two(text: &str) -> (&str, Option<&str>) {
    let Some(first_space) = text.find(' ') else {
        return (text, None);
    };
    let name: &str = &text[..first_space];
    let rest: &str = &text[first_space + 1..];
    let Some(second_space) = rest.find(' ') else {
        return (name, Some(rest));
    };
    return (name, Some(&rest[..second_space]));
}

/// What:
///  Sort package pairs by name and version and drop duplicate pairs.
/// Why:
///  Metadata and Cargo tree outputs name packages in arbitrary order and may repeat one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uniqueSorted(packages: LockedPackage[]): LockedPackage[] { return lockedPackages({ document: { packages } }); }
/// ```
fn unique_sorted_packages(packages: Vec<LockedPackage>) -> Vec<LockedPackage> {
    let mut positions: HashMap<String, usize> = HashMap::new();
    let mut unique: Vec<LockedPackage> = Vec::new();
    for package in packages {
        let key: String = format!("{}@{}", package.name, package.version);
        match positions.get(key.as_str()) {
            Some(position) => {
                unique[*position] = package;
            }
            None => {
                positions.insert(key, unique.len());
                unique.push(package);
            }
        }
    }
    unique.sort_by(|left, right| -> std::cmp::Ordering {
        if left.name == right.name {
            return compare_collated(left.version.as_str(), right.version.as_str());
        }
        return compare_collated(left.name.as_str(), right.name.as_str());
    });
    return unique;
}

/// What:
///  The packages one `cargo metadata` document lists,
///  in name and version order.
/// Why:
///  The check reads the lock's package set from Cargo's metadata rather than parsing the lock TOML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedPackages({ document }: { document: unknown }): LockedPackage[] { ... }
/// ```
pub fn locked_packages(document: &Value) -> Result<Vec<LockedPackage>, SidecarLockError> {
    let Some(object) = document.as_object() else {
        return Err(SidecarLockError::MetadataNotObject);
    };
    let Some(listed) = object.get("packages").and_then(Value::as_array) else {
        return Err(SidecarLockError::MetadataNoPackageList);
    };
    let mut packages: Vec<LockedPackage> = Vec::new();
    for entry in listed {
        let Some(entry_object) = entry.as_object() else {
            return Err(SidecarLockError::MetadataPackageNotObject);
        };
        let Some(name) = entry_object.get("name").and_then(Value::as_str) else {
            return Err(SidecarLockError::MetadataPackageWithoutNameAndVersion {
                entry: entry.clone(),
            });
        };
        let Some(version) = entry_object.get("version").and_then(Value::as_str) else {
            return Err(SidecarLockError::MetadataPackageWithoutNameAndVersion {
                entry: entry.clone(),
            });
        };
        packages.push(LockedPackage {
            name: name.to_string(),
            version: version.to_string(),
        });
    }
    return Ok(unique_sorted_packages(packages));
}

/// What:
///  Packages the subject locks that a sidecar does not lock at the same version.
/// Why:
///  A sidecar lock must carry every normal and build package of its subject at the subject's version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staleDependencies({ subject, sidecar }): StaleDependency[] { ... }
/// ```
pub fn stale_dependencies(
    subject: &[LockedPackage],
    sidecar: &[LockedPackage],
) -> Vec<StaleDependency> {
    let mut versions_by_name: HashMap<String, Vec<String>> = HashMap::new();
    for package in sidecar {
        versions_by_name
            .entry(package.name.clone())
            .or_default()
            .push(package.version.clone());
    }
    let mut stale: Vec<StaleDependency> = Vec::new();
    for wanted in subject {
        let found_versions: Option<&Vec<String>> = versions_by_name.get(wanted.name.as_str());
        if let Some(found) = found_versions
            && found.iter().any(|version| -> bool {
                return version == &wanted.version;
            })
        {
            continue;
        }
        let found: Option<Vec<String>> = found_versions.map(|versions| -> Vec<String> {
            let mut sorted: Vec<String> = versions.clone();
            sort_code_units(&mut sorted);
            return sorted;
        });
        stale.push(StaleDependency {
            name: wanted.name.clone(),
            expected: wanted.version.clone(),
            found,
        });
    }
    return stale;
}

/// What:
///  Read Cargo's flat package labels from `cargo tree --prefix none --format {p}` output.
/// Why:
///  The subject's normal and build dependency graph includes local paths and duplicate markers after the version field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyPackages(tree: string): LockedPackage[] { ... }
/// ```
pub(crate) fn dependency_packages(tree: &str) -> Result<Vec<LockedPackage>, SidecarLockError> {
    let trimmed: &str = trim_end_js(tree);
    let mut packages: Vec<LockedPackage> = Vec::new();
    for line in trimmed.split('\n') {
        let line_text: &str = trim_end_js(line);
        let (name, version_field) = split_space_limit_two(line_text);
        let Some(field) = version_field else {
            return Err(SidecarLockError::InvalidTreeLabel {
                line: line_text.to_string(),
            });
        };
        if name.is_empty() || !field.starts_with('v') || field.len() < 2 {
            return Err(SidecarLockError::InvalidTreeLabel {
                line: line_text.to_string(),
            });
        }
        packages.push(LockedPackage {
            name: name.to_string(),
            version: field[1..].to_string(),
        });
    }
    return Ok(unique_sorted_packages(packages));
}

/// Sidecar tests for the captured package-reading and stale-comparison cases.
#[cfg(test)]
#[path = "sidecar_locks_packages_tests.rs"]
mod tests;
