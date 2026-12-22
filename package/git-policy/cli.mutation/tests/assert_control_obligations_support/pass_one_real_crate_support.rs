//! Module lookup over the real Git wrapper crate for pass-one controls.
//!
//! What:
//!  Walks the crate's declared module tree and finds one module by its own name.
//! Why:
//!  The pass-one test names modules,
//!  and a source split can move their folders without renaming the modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rustSourceFileOfModule({ crateDirectory, module })
//! ```

/// Import the shared target manifest parser.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_cargo_targets::parse_cargo_targets;
/// Import the shared module entry type.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_target_scan::{
    ModuleEntry,
    scan_target_modules,
};
/// Import the insertion-ordered reference name set.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_string_set::StringSet;
/// Import ordered sets for duplicate file detection.
use std::collections::BTreeSet;
/// Import filesystem reads for the crate manifest.
use std::fs;
/// Import path types for the crate directory and source files.
use std::path::{
    Path,
    PathBuf,
};

/// Scan the library and test target module trees of a crate once.
///
/// What:
///  Parses the crate targets and returns every non-root module entry in scan order.
/// Why:
///  Looking up several module names should not rescan the whole crate for each name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = await crateModules({ crateDirectory });
/// return tree.modules;
/// ```
pub fn declared_modules(crate_directory: &Path) -> Vec<ModuleEntry> {
    let crate_text: String = crate_directory.to_string_lossy().into_owned();
    let manifest_path: PathBuf = crate_directory.join("Cargo.toml");
    let manifest: String = fs::read_to_string(manifest_path.as_path())
        .expect("the Git wrapper crate manifest is readable");
    let targets = parse_cargo_targets(manifest.as_str(), crate_text.as_str())
        .expect("the Git wrapper crate targets parse");
    let mut roots: Vec<String> = vec![targets.library_root.clone()];
    for target in targets.test_targets.iter() {
        roots.push(target.root.clone());
    }
    let mut reference_roots: StringSet = StringSet::new();
    reference_roots.insert(String::from("crate"));
    reference_roots.insert(String::from("super"));
    let mut modules: Vec<ModuleEntry> = Vec::new();
    for root in roots.iter() {
        let scanned = scan_target_modules(root.as_str(), &reference_roots)
            .expect("the Git wrapper crate module tree scans");
        for entry in scanned.modules.iter() {
            if entry.path.is_empty() {
                continue;
            }
            modules.push(entry.clone());
        }
    }
    return modules;
}

/// Find the one module entry that a scanned crate declares under a module name.
///
/// What:
///  Filters the scanned entries by their last path segment and refuses none or several files.
/// Why:
///  The pass-one control names modules rather than stale folders,
///  so a move leaves the control red instead of silently green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = modules.filter((entry) => entry.path.at(-1) === module);
/// if (new Set(found.map((entry) => entry.file)).size !== 1) throw new Error(...);
/// return found[0];
/// ```
pub fn module_named(
    modules: &[ModuleEntry],
    module: &str,
) -> ModuleEntry {
    let mut found: Vec<ModuleEntry> = Vec::new();
    let mut files: BTreeSet<String> = BTreeSet::new();
    for entry in modules.iter() {
        if entry.path.last().map(String::as_str) != Some(module) {
            continue;
        }
        files.insert(entry.file.clone());
        found.push(entry.clone());
    }
    assert!(!found.is_empty(), "no module named {module} is declared");
    assert_eq!(
        files.len(),
        1,
        "module {module} is declared in more than one file"
    );
    return found[0].clone();
}
