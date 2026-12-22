//! What:
//!  The tests that can reach a mutated source file,
//!  as a nextest filterset.
//! Why:
//!  A test can only exercise a module that its own module,
//!  or a module that module imports,
//!  imports in turn,
//!  so pass 1 selects the mutated module and its importers through the `use` graph.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/rust-test-scope.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { reachingModules, scopeFilterset, testScope, type TestScope } from './rust-test-scope.ts';
//! ```

/// Import the target scanner and its parsed target types.
use crate::rust_module_cargo_targets::{
    CrateTargets,
    parse_cargo_targets,
};
/// Import the tooling refusal type for unreadable manifests and invalid names.
use crate::rust_module_error::CargoMutantsToolingError;
/// Import path resolution for the manifest path and mutated file paths.
use crate::rust_module_paths::{
    read_manifest,
    resolve_path,
};
/// Import the reference name set and root re-export maps.
use crate::rust_module_scan::EVERY_MODULE;
/// Import the insertion-ordered name set matching JavaScript sets.
use crate::rust_module_string_set::StringSet;
/// Import the target module scanner and result shape.
use crate::rust_module_target_scan::{
    ModuleEntry,
    TargetModules,
    scan_target_modules,
};
/// Import JSON serialization so fixture tests compare scope shapes directly.
use serde::Serialize;
/// Import ordering for the JavaScript-compatible string sort.
use std::cmp::Ordering;
/// Import ordered maps and sets for stable traversal.
use std::collections::BTreeMap;
/// Import path type for resolution inputs.
use std::path::Path;

/// The tests found for a mutated file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestScope = { libraryModules: string[]; libraryModuleCount: number; testTargets: string[]; mutatedModules: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestScope {
    /// Top-level library modules whose tests are in scope.
    pub library_modules: Vec<String>,
    /// Top-level modules of the library,
    /// in scope or not.
    pub library_module_count: usize,
    /// Test targets in scope,
    /// leaving out excluded targets.
    pub test_targets: Vec<String>,
    /// Top-level modules the mutated files belong to.
    pub mutated_modules: Vec<String>,
}

/// Group the modules of a target by their top-level module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function topLevelNames(modules: ModuleEntry[]): Set<string> { return new Set(modules.flatMap((entry) => entry.path.slice(0, 1))); }
/// ```
fn top_level_names(modules: &[ModuleEntry]) -> StringSet {
    // Top-level names in first encounter order.
    let mut names: StringSet = StringSet::new();
    for entry in modules {
        if let Some(first) = entry.path.first() {
            names.insert(first.clone());
        }
    }
    return names;
}

/// Compare two strings by UTF-16 code units,
/// as JavaScript's default sort does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const compare = (left: string, right: string) => left < right ? -1 : left > right ? 1 : 0;
/// ```
fn compare_utf16(
    left: &str,
    right: &str,
) -> Ordering {
    // Left string's UTF-16 code units.
    let mut left_units = left.encode_utf16();
    // Right string's UTF-16 code units.
    let mut right_units = right.encode_utf16();
    loop {
        match (left_units.next(), right_units.next()) {
            (Some(left_unit), Some(right_unit)) => match left_unit.cmp(&right_unit) {
                Ordering::Equal => {}
                other => return other,
            },
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (None, None) => return Ordering::Equal,
        }
    }
}

/// Work out which top-level modules a name in a file can mean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modulesNamedBy({ name, names, reexports }): string[] { ... }
/// ```
fn modules_named_by(
    name: &str,
    names: &StringSet,
    reexports: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    if name == EVERY_MODULE {
        return names.clone().into_entries();
    }
    if names.contains(name) {
        return vec![String::from(name)];
    }
    // Candidate modules from the named re-export and a root glob re-export.
    let mut candidates: Vec<String> = Vec::new();
    if let Some(modules) = reexports.get(name) {
        candidates.extend(modules.iter().cloned());
    }
    if let Some(modules) = reexports.get(EVERY_MODULE) {
        candidates.extend(modules.iter().cloned());
    }
    let mut result: Vec<String> = Vec::new();
    for module in candidates {
        if names.contains(&module) {
            result.push(module);
        }
    }
    return result;
}

/// Build the importers of each top-level module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function importersOf(target: TargetModules): Map<string, Set<string>> { ... }
/// ```
fn importers_of(target: &TargetModules) -> BTreeMap<String, StringSet> {
    // Top-level module names.
    let names: StringSet = top_level_names(&target.modules);
    // Importers per top-level module.
    let mut importers: BTreeMap<String, StringSet> = BTreeMap::new();
    for entry in &target.modules {
        // Top-level module this entry belongs to.
        let owner: String = match entry.path.first() {
            Some(found) => found.clone(),
            None => continue,
        };
        // References read from the entry's file, when its scan recorded any.
        let Some(references) = target.references.get(&entry.file) else {
            continue;
        };
        for name in references.iter() {
            for module in modules_named_by(name, &names, &target.reexports) {
                if module != owner {
                    importers.entry(module).or_default().insert(owner.clone());
                }
            }
        }
    }
    return importers;
}

/// Collect the modules that import a set of modules directly or through others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachingModules({ importers, start }): string[] {
///   const found = new Set(start);
///   for (const name of found) for (const importer of importers.get(name) ?? []) found.add(importer);
///   return [...found];
/// }
/// ```
pub fn reaching_modules(
    importers: &BTreeMap<String, StringSet>,
    start: &[String],
) -> Vec<String> {
    // Modules found, which doubles as the queue.
    let mut found: StringSet = StringSet::new();
    for name in start {
        found.insert(name.clone());
    }
    // Position in the growing queue.
    let mut index: usize = 0;
    while index < found.len() {
        // Queue entry at the current position.
        let Some(name) = found.iter().nth(index).cloned() else {
            break;
        };
        if let Some(importers_of_name) = importers.get(&name) {
            for importer in importers_of_name.iter() {
                found.insert(importer.clone());
            }
        }
        index += 1;
    }
    return found.into_entries();
}

/// Whether every character is an ASCII letter,
/// digit or underscore and the name is non-empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usesOnly({ text: name, allowed: `${alphanumericCharacters}_` });
/// ```
fn is_filterset_identifier(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    for character in name.chars() {
        if !(character.is_ascii_alphanumeric() || character == '_') {
            return false;
        }
    }
    return true;
}

/// Find the tests that can reach a mutated file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function testScope({ crateDirectory, mutatedFiles, excludedTestTargets }): Promise<TestScope[]> { ... }
/// ```
pub fn test_scope(
    crate_directory: &str,
    mutated_files: &[String],
    excluded_test_targets: &[String],
) -> Result<Vec<TestScope>, CargoMutantsToolingError> {
    // Path of the crate manifest.
    let manifest_path: String = resolve_path(Path::new(crate_directory), "Cargo.toml")
        .to_string_lossy()
        .into_owned();
    // Manifest text.
    let manifest: String = read_manifest(&manifest_path)?;
    // Targets of the crate.
    let targets: CrateTargets = parse_cargo_targets(&manifest, crate_directory)?;
    // Reference roots used for the library source.
    let mut library_roots: StringSet = StringSet::new();
    library_roots.insert(String::from("crate"));
    library_roots.insert(String::from("super"));
    // Modules of the library and what they refer to.
    let library: TargetModules = scan_target_modules(&targets.library_root, &library_roots)?;
    // Absolute paths of the mutated files.
    let mut mutated_paths: Vec<String> = Vec::new();
    for file in mutated_files {
        mutated_paths.push(
            resolve_path(Path::new(crate_directory), file)
                .to_string_lossy()
                .into_owned(),
        );
    }
    // Top-level modules the mutated files belong to, in first occurrence order.
    let mut mutated_modules: Vec<String> = Vec::new();
    for entry in &library.modules {
        if !mutated_paths.contains(&entry.file) {
            continue;
        }
        if let Some(top) = entry.path.first()
            && !mutated_modules.contains(top)
        {
            mutated_modules.push(top.clone());
        }
    }
    if mutated_modules.is_empty() {
        return Ok(Vec::new());
    }
    // Top-level modules that reach the mutated ones.
    let library_modules: Vec<String> = reaching_modules(&importers_of(&library), &mutated_modules);
    // Test targets that refer to a module in scope.
    let mut test_targets: Vec<String> = Vec::new();
    for target in &targets.test_targets {
        if excluded_test_targets.contains(&target.name) {
            continue;
        }
        // Reference roots for this test target.
        let mut roots: StringSet = StringSet::new();
        roots.insert(targets.library_name.clone());
        // Modules of the test target and what they refer to.
        let scanned: TargetModules = scan_target_modules(&target.root, &roots)?;
        // Whether any file of the target mentions one of the in-scope modules.
        let mut reaches_scope: bool = false;
        for names in scanned.references.values() {
            if library_modules
                .iter()
                .any(|name| return names.contains(name))
            {
                reaches_scope = true;
                break;
            }
        }
        if reaches_scope {
            test_targets.push(target.name.clone());
        }
    }
    // Sorted copy of the library modules, as JavaScript's toSorted returns.
    let mut sorted_library_modules: Vec<String> = library_modules;
    sorted_library_modules.sort_by(|left, right| return compare_utf16(left, right));
    return Ok(vec![TestScope {
        library_modules: sorted_library_modules,
        library_module_count: top_level_names(&library.modules).len(),
        test_targets,
        mutated_modules,
    }]);
}

/// Build the nextest filterset that selects a scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeFilterset(scope: TestScope): string { ... }
/// ```
pub fn scope_filterset(scope: &TestScope) -> Result<String, CargoMutantsToolingError> {
    for name in scope
        .library_modules
        .iter()
        .chain(scope.test_targets.iter())
    {
        if !is_filterset_identifier(name) {
            return Err(CargoMutantsToolingError::InvalidFiltersetName {
                name: name.clone(),
            });
        }
    }
    // Filterset clauses joined by alternatives.
    let mut clauses: Vec<String> = Vec::new();
    if !scope.library_modules.is_empty() {
        clauses.push(format!(
            "(kind(lib) & test(/^(?:{})::/))",
            scope.library_modules.join("|")
        ));
    }
    for target in &scope.test_targets {
        clauses.push(format!("binary(={target})"));
    }
    return Ok(clauses.join(" | "));
}

/// Captured test scope and filterset fixture cases.
#[cfg(test)]
#[path = "rust_module_test_scope_cases_tests.rs"]
mod tests;
