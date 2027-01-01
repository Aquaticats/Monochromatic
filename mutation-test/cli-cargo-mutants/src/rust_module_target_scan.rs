//! What:
//!  A target's module tree,
//!  each file's references and the root's re-exports.
//! Why:
//!  Declarations name files beside the owner or below inline modules,
//!  and the scan follows them with a depth bound instead of running Cargo.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/rust-crate-modules.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { scanTargetModules, type ModuleEntry, type TargetModules } from './rust-crate-modules.ts';
//! ```

/// Import the declaration scanner and its result shape.
use crate::rust_module_declarations::{
    ModuleDeclaration,
    module_declarations,
};
/// Import the tooling refusal type for deep declarations and unreadable sources.
use crate::rust_module_error::CargoMutantsToolingError;
/// Import path helpers matching the Node path functions.
use crate::rust_module_paths::{
    basename_without_suffix,
    dirname,
    file_name_of,
    join_paths,
    path_exists,
    read_source,
    resolve_path,
};
/// Import the reference and re-export scanners.
use crate::rust_module_scan::{
    referenced_names,
    root_reexports,
};
/// Import the insertion-ordered name set for file references.
use crate::rust_module_string_set::StringSet;
/// Import the lexical tokenizer.
use crate::rust_module_tokens::tokenize_rust;
/// Import JSON serialization so fixture tests compare scanned shapes directly.
use serde::Serialize;
/// Import the sorted maps used for stable output.
use std::collections::BTreeMap;
/// Import path types for file resolution.
use std::path::Path;

/// Deepest module nesting the scan follows before it decides the declarations loop.
const MAXIMUM_MODULE_DEPTH: usize = 64;

/// One module of a target and the file that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModuleEntry = { path: string[]; file: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModuleEntry {
    /// Module path below the target's root;
    /// empty for the root itself.
    pub path: Vec<String>,
    /// Absolute path of the file.
    pub file: String,
}

/// A target's modules and what each of its files refers to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetModules = { modules: ModuleEntry[]; references: Map<string, Set<string>>; reexports: Map<string, string[]> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TargetModules {
    /// Modules in scan order,
    /// with a shared file listed once per module path.
    pub modules: Vec<ModuleEntry>,
    /// Names that follow a reference root,
    /// per absolute file path.
    pub references: BTreeMap<String, StringSet>,
    /// Item names the root re-exports,
    /// mapped to their source modules.
    pub reexports: BTreeMap<String, Vec<String>>,
}

/// Find the files a `mod name;` declaration loads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function declaredFiles({ declaration, owner, ownerIsRoot }): Promise<string[]> { ... }
/// ```
fn declared_files(
    declaration: &ModuleDeclaration,
    owner: &str,
    owner_is_root: bool,
) -> Vec<String> {
    // Directory in which the owner's submodules sit before any inline module.
    let submodule_base: String = if owner_is_root {
        dirname(owner)
    } else {
        // Owner file's stem names the directory below its own directory.
        let stem: String = basename_without_suffix(owner, ".rs");
        join_paths(Path::new(&dirname(owner)), &[&stem])
            .to_string_lossy()
            .into_owned()
    };
    // Inline module names around the declaration, used as directories.
    let inline_parts: Vec<&str> = match &declaration.inline {
        Some(names) => names.iter().map(|name| return name.as_str()).collect(),
        None => Vec::new(),
    };
    // Directory the declaration's files are looked for in.
    let base: String = join_paths(Path::new(&submodule_base), &inline_parts)
        .to_string_lossy()
        .into_owned();
    // Directory a `#[path]` is relative to.
    let path_base: String = if declaration.inline.is_none() {
        dirname(owner)
    } else {
        base.clone()
    };
    if let Some(path) = &declaration.path {
        // The attribute's file when it exists.
        let named: String = resolve_path(Path::new(&path_base), path)
            .to_string_lossy()
            .into_owned();
        if path_exists(Path::new(&named)) {
            return vec![named];
        }
        return Vec::new();
    }
    // The two places Rust looks for a module by name, in preference order.
    let name_rs: String = format!("{}.rs", declaration.name);
    let candidate_rs: String = join_paths(Path::new(&base), &[&name_rs])
        .to_string_lossy()
        .into_owned();
    let candidate_mod: String = join_paths(Path::new(&base), &[&declaration.name, "mod.rs"])
        .to_string_lossy()
        .into_owned();
    // First default candidate that exists, as the only element.
    let mut found: Vec<String> = Vec::new();
    if path_exists(Path::new(&candidate_rs)) {
        found.push(candidate_rs);
    } else if path_exists(Path::new(&candidate_mod)) {
        found.push(candidate_mod);
    }
    // Every `cfg_attr` path that exists, after the default candidate.
    if let Some(conditionals) = &declaration.conditional_paths {
        for path in conditionals {
            // Resolved conditional file.
            let resolved: String = resolve_path(Path::new(&path_base), path)
                .to_string_lossy()
                .into_owned();
            if path_exists(Path::new(&resolved)) {
                found.push(resolved);
            }
        }
    }
    return found;
}

/// Read one module and every module below it in declaration order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function visit(entry: ModuleEntry): Promise<ModuleEntry[]> { ... }
/// ```
fn visit_module(
    entry: ModuleEntry,
    root: &str,
    reference_roots: &StringSet,
    references: &mut BTreeMap<String, StringSet>,
    reexports: &mut BTreeMap<String, Vec<String>>,
) -> Result<Vec<ModuleEntry>, CargoMutantsToolingError> {
    if entry.path.len() > MAXIMUM_MODULE_DEPTH {
        return Err(CargoMutantsToolingError::ModuleNestingTooDeep {
            maximum: MAXIMUM_MODULE_DEPTH,
            root: String::from(root),
            file: entry.file.clone(),
        });
    }
    // Source text of the module's file.
    let text: String = read_source(&entry.file)?;
    // Tokens of that text.
    let tokens = tokenize_rust(&text);
    if entry.path.is_empty() {
        for (item, modules) in root_reexports(&tokens) {
            reexports.entry(item).or_default().extend(modules);
        }
    }
    // Names this file refers to through the reference roots.
    let names: StringSet = referenced_names(&tokens, reference_roots, entry.path.len());
    references
        .entry(entry.file.clone())
        .or_default()
        .extend_entries(names);
    // Declarations in the file, in source order.
    let declarations: Vec<ModuleDeclaration> = module_declarations(&tokens);
    // Whether this file is a target root or a `mod.rs`, whose submodules sit beside it.
    let owner_is_root: bool = entry.path.is_empty() || file_name_of(&entry.file) == "mod.rs";
    // Child entries in declaration order.
    let mut children: Vec<ModuleEntry> = Vec::new();
    for declaration in declarations {
        for file in declared_files(&declaration, &entry.file, owner_is_root) {
            // Module path of the child, including enclosing inline modules.
            let mut path: Vec<String> = entry.path.clone();
            if let Some(inline) = &declaration.inline {
                path.extend(inline.iter().cloned());
            }
            path.push(declaration.name.clone());
            children.push(ModuleEntry {
                path,
                file,
            });
        }
    }
    // This module followed by each child subtree, in declaration order.
    let mut result: Vec<ModuleEntry> = vec![entry];
    for child in children {
        result.extend(visit_module(
            child,
            root,
            reference_roots,
            references,
            reexports,
        )?);
    }
    return Ok(result);
}

/// Read the module tree of one target and what its files refer to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function scanTargetModules({ root, referenceRoots }): Promise<TargetModules> { ... }
/// ```
pub fn scan_target_modules(
    root: &str,
    reference_roots: &StringSet,
) -> Result<TargetModules, CargoMutantsToolingError> {
    // References per absolute file path.
    let mut references: BTreeMap<String, StringSet> = BTreeMap::new();
    // What the root module re-exports.
    let mut reexports: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Root entry of the target.
    let root_entry: ModuleEntry = ModuleEntry {
        path: Vec::new(),
        file: String::from(root),
    };
    // Every module reached from the root, in scan order.
    let modules: Vec<ModuleEntry> = visit_module(
        root_entry,
        root,
        reference_roots,
        &mut references,
        &mut reexports,
    )?;
    return Ok(TargetModules {
        modules,
        references,
        reexports,
    });
}

/// Captured target module scan fixture cases.
#[cfg(test)]
#[path = "rust_module_target_scan_cases_tests.rs"]
mod tests;
