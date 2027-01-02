//! What:
//!  The wrapper crate's declared module tree and which of its modules are gated on tests.
//! Why:
//!  A test name comes from the crate's own declarations,
//!  and a source module whose name ends `_tests` is not a test sidecar by its name alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { scannedModulesOf, declaredTestOnly } from './remote-try-declared-modules.ts';
//! ```

/// Import the wrapper crate's manifest targets and module scanner.
use monochromatic_mutation_test_cli_cargo_mutants::{
    rust_module_cargo_targets::parse_cargo_targets,
    rust_module_string_set::StringSet,
    rust_module_target_scan::scan_target_modules,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// One file the wrapper crate's module declarations reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScannedModule = { path: string[]; file: string };
/// ```
pub(crate) struct ScannedModule {
    /// The module path from its crate root,
    /// segment by segment.
    pub(crate) path: Vec<String>,
    /// The absolute path of the file that holds the module.
    pub(crate) file: String,
}

/// The crate's declared module tree,
/// read from its manifest and source files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scannedModulesOf(worktreeRoot: string): Promise<ScannedModule[]>;
/// ```
pub(crate) fn scanned_modules_of(worktree_root: &str) -> Result<Vec<ScannedModule>, String> {
    // What: the wrapper crate's folder below the worktree.
    // Why:  its manifest and source files are what the module scan reads.
    let crate_directory: PathBuf = Path::new(worktree_root)
        .join("package")
        .join("git-policy")
        .join("cli");
    // What: the crate manifest's path.
    // Why:  the target roots and test targets are read from it.
    let manifest_path: PathBuf = crate_directory.join("Cargo.toml");
    // What: the manifest text.
    // Why:  target parsing reads the manifest without starting Cargo.
    let manifest: String = std::fs::read_to_string(manifest_path.as_path()).map_err(|error| {
        return format!(
            "could not read {}: {error}",
            manifest_path.to_string_lossy()
        );
    })?;
    // What: the crate's target roots, read from the manifest.
    // Why:  the module scan follows declarations from each root.
    let targets = parse_cargo_targets(
        manifest.as_str(),
        crate_directory.to_string_lossy().as_ref(),
    )
    .map_err(|error| return format!("could not read the wrapper crate's targets: {error}"))?;
    // What: the roots scanned below, the library's root followed by each test target's root.
    // Why:  a test module may stand under either root.
    let mut roots: Vec<String> = vec![targets.library_root];
    for target in targets.test_targets {
        roots.push(target.root);
    }
    // What: the names the scanner follows as references.
    // Why:  `crate` and `super` are the paths a module declaration can use.
    let mut reference_roots: StringSet = StringSet::new();
    reference_roots.insert(String::from("crate"));
    reference_roots.insert(String::from("super"));
    // What: every module every root declares.
    // Why:  the caller maps changed files and test modules through them.
    let mut modules: Vec<ScannedModule> = Vec::new();
    for root in roots {
        // What: one root's module tree.
        // Why:  each declaration names the file it reaches.
        let scanned = scan_target_modules(root.as_str(), &reference_roots).map_err(|error| {
            return format!("could not read the wrapper crate's modules: {error}");
        })?;
        for entry in scanned.modules {
            modules.push(ScannedModule {
                path: entry.path,
                file: entry.file,
            });
        }
    }
    return Ok(modules);
}

/// Whether one `#[cfg(...)]` attribute holds only while testing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cfgHoldsOnlyWhenTesting = (attribute: string) => attribute.includes('test') && !attribute.includes('not(test') && !attribute.includes('feature');
/// ```
fn cfg_attribute_holds_only_when_testing(attribute: &str) -> bool {
    let Some(inner) = attribute.strip_prefix("#[cfg(") else {
        return false;
    };
    let Some(condition) = inner.strip_suffix(")]") else {
        return false;
    };
    return condition.contains("test")
        && !condition.contains("not(test")
        && !condition.contains("feature");
}

/// Whether a file gates its `mod name;` declaration on tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declarationIsGatedOnTest(text: string, name: string): boolean
/// ```
fn declaration_is_gated_on_test(
    text: &str,
    name: &str,
) -> bool {
    // What: every line of the parent file.
    // Why:  the attributes above a declaration are read line by line.
    let lines: Vec<&str> = text.lines().collect();
    // What: the text that ends a file-module declaration of one name.
    // Why:  it keeps another module with a longer name from matching.
    let declaration_tail: String = format!("mod {name};");
    for (index, raw_line) in lines.iter().enumerate() {
        // What: the line without surrounding blanks.
        // Why:  attributes and declarations may be indented.
        let trimmed: &str = raw_line.trim();
        if trimmed.starts_with("//") || !trimmed.contains(declaration_tail.as_str()) {
            continue;
        }
        // What: whether an attribute above this declaration gates it on tests.
        // Why:  a declaration so gated is a test module.
        let mut gated: bool = false;
        // What: position walked upward through the declaration's attributes.
        // Why:  every attribute above it may name the gate.
        let mut back: usize = index;
        while back > 0 {
            back -= 1;
            let previous: &str = lines[back].trim();
            if previous.is_empty() || previous.starts_with("//") || !previous.starts_with("#[") {
                break;
            }
            if cfg_attribute_holds_only_when_testing(previous) {
                gated = true;
            }
        }
        if gated {
            return true;
        }
    }
    return false;
}

/// Whether the declaration that creates one module gates it on tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaredTestOnly(modules: ScannedModule[], entry: ScannedModule): boolean
/// ```
pub(crate) fn declared_test_only(
    modules: &[ScannedModule],
    entry: &ScannedModule,
) -> bool {
    // What: the module's last name and the parent path above it.
    // Why:  the parent file holds the declaration that created this module.
    let Some((module_name, parent_path)) = entry.path.split_last() else {
        return false;
    };
    // What: the parent module's file.
    // Why:  the declaration's attributes stand in that file.
    let Some(parent) = modules
        .iter()
        .find(|candidate| return candidate.path.as_slice() == parent_path)
    else {
        return false;
    };
    // What: the parent file's text.
    // Why:  the declaration and its attributes are read from it.
    let Ok(text) = std::fs::read_to_string(parent.file.as_str()) else {
        return false;
    };
    return declaration_is_gated_on_test(text.as_str(), module_name.as_str());
}
