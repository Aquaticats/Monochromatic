//! What:
//!     Collects the paths of public free functions a caller can name from a crate root.
//! Why:
//!     `rust-cli-fy --list` shows the function paths a plain-word call can write,
//!     including functions reached through public modules and re-exports,
//!     and reports re-exports it cannot follow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function collectPublicFunctionPaths(rustdocCrate: RustdocCrate, jsonPath: string): CollectedFunctionPaths
//! ```

/// What:
///     `CliError` carries the message printed when the rustdoc JSON has no usable root module.
/// Why:
///     Every failure returns a plain message instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `Crate` is the root of rustdoc's JSON document,
///     `Id` is an opaque item key,
///     `ItemEnum` and `ItemKind` classify items,
///     and `Visibility` holds whether an item is public.
///     Their sibling shape is the raw JSON objects and string kind names.
/// Why:
///     Typed rustdoc items let the traversal follow modules and re-exports without string parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Crate, Id, ItemEnum, ItemKind, Visibility } from 'rustdoc-types';
/// ```
use rustdoc_types::{
    Crate,
    Id,
    ItemEnum,
    ItemKind,
    Visibility,
};
/// What:
///     `BTreeSet` keeps paths and warnings sorted and unique,
///     while `HashSet` remembers module and prefix pairs already queued.
///     Their siblings `Vec` keeps duplicates and `HashMap` would not keep sorted output.
/// Why:
///     Sorted output is deterministic,
///     and the visited set stops repeated module expansions at one path prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set<string>` plus `.sort()` and `Set<string>` for visited pairs.
/// ```
use std::collections::{
    BTreeSet,
    HashSet,
};
/// What:
///     `Path` is a borrowed filesystem path used to name the rustdoc JSON file in errors.
/// Why:
///     A malformed JSON file is identified by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::Path;

/// What:
///     Rust keywords whose bare spelling is not a valid identifier path segment.
/// Why:
///     A function or module named through `r#keyword` needs raw-identifier syntax,
///     which the plain-word function path validator refuses,
///     so such names are left out of the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_KEYWORDS = ['as', 'break', ...];
/// ```
const RUST_KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// What:
///     One pending module to expand at a caller-writable path prefix.
/// Why:
///     A work stack expands module trees and re-export aliases without recursion,
///     and the ancestor ids stop a re-export from looping forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModuleWork = {
///   moduleId: Id;
///   prefix: string;
///   ancestors: Id[];
/// };
/// ```
struct ModuleWork {
    /// Rustdoc item id of the module to expand.
    module_id: Id,
    /// Path segments already written before this module's items,
    /// empty at the crate root.
    prefix: String,
    /// Module ids that lead to this module,
    /// checked to stop cycles while still allowing a module's glob of its parent.
    ancestors: Vec<Id>,
    /// Immediate parent module id in this traversal context,
    /// used to allow a module's glob of its own parent without allowing larger cycles.
    parent: Option<Id>,
}

/// What:
///     The callable public function paths and the re-export warnings found while collecting them.
/// Why:
///     `run_list` prints paths on standard output and warnings on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CollectedFunctionPaths = {
///   paths: string[];
///   warnings: string[];
/// };
/// ```
#[derive(Debug)]
pub(crate) struct CollectedFunctionPaths {
    /// Sorted public free function paths a call can write.
    pub(crate) paths: Vec<String>,
    /// Sorted warnings for re-exports whose outside-crate targets are not followed.
    pub(crate) warnings: Vec<String>,
}

/// What:
///     `collect_public_function_paths` walks public modules and re-exports from the crate root.
/// Why:
///     The result names every callable public free function and every re-export it cannot follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectPublicFunctionPaths(krate: Crate, jsonPath: string): CollectedFunctionPaths {
///   const paths = new Set<string>();
///   const warnings = new Set<string>();
///   const work = [{ moduleId: krate.root, prefix: '', ancestors: [] }];
///   // expand modules and uses, inserting public function paths and warnings
///   return { paths: [...paths].sort(), warnings: [...warnings].sort() };
/// }
/// ```
pub(crate) fn collect_public_function_paths(
    krate: &Crate,
    json_path: &Path,
) -> Result<CollectedFunctionPaths, CliError> {
    // `get` finds the root module item in the index, or None for malformed input.
    let root_item = match krate.index.get(&krate.root) {
        Some(item) => item,
        None => {
            return Err(CliError::new(format!(
                "rustdoc JSON at {} has no item for its root module",
                json_path.display()
            )));
        }
    };
    // `&root_item.inner` borrows the root item's kind without moving the item.
    match &root_item.inner {
        ItemEnum::Module(_) => {}
        _ => {
            return Err(CliError::new(format!(
                "rustdoc JSON at {} has its root item as a non-module",
                json_path.display()
            )));
        }
    }
    // `BTreeSet::new()` makes an empty sorted set of output paths.
    let mut paths: BTreeSet<String> = BTreeSet::new();
    // `BTreeSet::new()` makes an empty sorted set of warning messages.
    let mut warnings: BTreeSet<String> = BTreeSet::new();
    // `HashSet::new()` remembers module id and prefix pairs already queued.
    let mut seen_modules: HashSet<(Id, String)> = HashSet::new();
    // `Vec::new()` makes an empty work stack; the root module is pushed next.
    let mut work: Vec<ModuleWork> = Vec::new();
    work.push(ModuleWork {
        module_id: krate.root,
        prefix: String::new(),
        ancestors: Vec::new(),
        parent: None,
    });
    // `pop` takes the next module from the work stack until none remain.
    while let Some(current) = work.pop() {
        // `get` finds the module item; a missing referenced item is skipped.
        let Some(module_item) = krate.index.get(&current.module_id) else {
            continue;
        };
        // `&module_item.inner` borrows the item kind so the module's item list can be read.
        let ItemEnum::Module(module) = &module_item.inner else {
            continue;
        };
        // `clone` copies the ancestor list before adding this module for its children.
        let mut next_ancestors: Vec<Id> = current.ancestors.clone();
        next_ancestors.push(current.module_id);
        // `&module.items` borrows each child item id in declaration order.
        for child_id in &module.items {
            // `get` finds the child item; a dangling id is skipped.
            let Some(child) = krate.index.get(child_id) else {
                continue;
            };
            // Only explicitly public items are reachable by a caller outside the crate.
            if child.visibility != Visibility::Public {
                continue;
            }
            // `match` handles functions, modules and imports; types and traits are skipped.
            match &child.inner {
                ItemEnum::Function(function) => {
                    // An unsafe function needs an unsafe block the plain-word call does not write.
                    if function.header.is_unsafe {
                        continue;
                    }
                    // `as_deref` borrows the optional function name as text.
                    let Some(name) = child.name.as_deref() else {
                        continue;
                    };
                    // A keyword name needs raw-identifier syntax the call path refuses.
                    if is_keyword_name(name) {
                        continue;
                    }
                    // `join_path` prefixes this function with the modules already walked.
                    paths.insert(join_path(&current.prefix, name));
                }
                ItemEnum::Module(_) => {
                    // `as_deref` borrows this module's own name.
                    let Some(name) = child.name.as_deref() else {
                        continue;
                    };
                    // A keyword module name cannot appear in a written function path.
                    if is_keyword_name(name) {
                        continue;
                    }
                    // The child module's functions live under its name at the current prefix.
                    let prefix: String = join_path(&current.prefix, name);
                    // A direct child module that is already on this path is a cycle.
                    if next_ancestors.contains(child_id) {
                        continue;
                    }
                    // `insert` skips a module and prefix pair already queued.
                    if seen_modules.insert((*child_id, prefix.clone())) {
                        work.push(ModuleWork {
                            module_id: *child_id,
                            prefix,
                            ancestors: next_ancestors.clone(),
                            parent: Some(current.module_id),
                        });
                    }
                }
                ItemEnum::Use(use_item) => {
                    // A glob re-export pulls the target module's public items into this prefix.
                    if use_item.is_glob {
                        // `id` names the re-exported module, or is None for an item without one.
                        let Some(target_id) = use_item.id else {
                            warnings
                                .insert(unfollowed_glob_warning(&current.prefix, &use_item.source));
                            continue;
                        };
                        // A glob target outside the local index cannot be followed here.
                        if !krate.index.contains_key(&target_id) {
                            warnings
                                .insert(unfollowed_glob_warning(&current.prefix, &use_item.source));
                            continue;
                        }
                        // A cycle back to an ancestor module is skipped,
                        // except a module's glob of its own parent.
                        let target_is_parent: bool = current.parent == Some(target_id);
                        if next_ancestors.contains(&target_id) && !target_is_parent {
                            continue;
                        }
                        // A re-entered parent keeps its own parent from the current path.
                        let target_parent: Option<Id> = if target_is_parent {
                            next_parent_of_parent(&current.ancestors)
                        } else {
                            Some(current.module_id)
                        };
                        // `insert` skips a target and prefix pair already queued.
                        if seen_modules.insert((target_id, current.prefix.clone())) {
                            work.push(ModuleWork {
                                module_id: target_id,
                                prefix: current.prefix.clone(),
                                ancestors: next_ancestors.clone(),
                                parent: target_parent,
                            });
                        }
                        continue;
                    }
                    // An underscore import is not a name a caller can write.
                    if use_item.name == "_" || use_item.name.is_empty() {
                        continue;
                    }
                    // A keyword alias cannot appear in a written function path.
                    if is_keyword_name(&use_item.name) {
                        continue;
                    }
                    // `id` names the imported item; None means an item such as a primitive.
                    let Some(target_id) = use_item.id else {
                        continue;
                    };
                    // The caller writes the re-export's own name at this module's prefix.
                    let target_path: String = join_path(&current.prefix, &use_item.name);
                    // `get` distinguishes local items in the index from external items in paths.
                    match krate.index.get(&target_id) {
                        Some(target_item) => match &target_item.inner {
                            ItemEnum::Function(function) => {
                                // An unsafe function cannot be called by the plain-word form.
                                if function.header.is_unsafe {
                                    continue;
                                }
                                // A public function reached through this alias is callable here.
                                paths.insert(target_path);
                            }
                            ItemEnum::Module(_) => {
                                // A module cycle is skipped unless it is the parent module.
                                let target_is_parent: bool = current.parent == Some(target_id);
                                if next_ancestors.contains(&target_id) && !target_is_parent {
                                    continue;
                                }
                                // A re-entered parent keeps its own parent from the current path.
                                let target_parent: Option<Id> = if target_is_parent {
                                    next_parent_of_parent(&current.ancestors)
                                } else {
                                    Some(current.module_id)
                                };
                                // A re-exported module's public items live under the alias.
                                if seen_modules.insert((target_id, target_path.clone())) {
                                    work.push(ModuleWork {
                                        module_id: target_id,
                                        prefix: target_path,
                                        ancestors: next_ancestors.clone(),
                                        parent: target_parent,
                                    });
                                }
                            }
                            _ => {}
                        },
                        None => {
                            // `paths` describes external items by id.
                            if let Some(summary) = krate.paths.get(&target_id) {
                                if summary.kind == ItemKind::Function {
                                    // An external function re-export is callable under this name.
                                    paths.insert(target_path);
                                } else if summary.kind == ItemKind::Module {
                                    // An external module re-export is named so the caller knows it is skipped.
                                    warnings.insert(unfollowed_module_warning(
                                        &current.prefix,
                                        &use_item.source,
                                        &target_path,
                                    ));
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // `into_iter` consumes the sorted sets into lists in sorted order.
    return Ok(CollectedFunctionPaths {
        paths: paths.into_iter().collect(),
        warnings: warnings.into_iter().collect(),
    });
}

/// What:
///     `next_parent_of_parent` finds the parent of the parent module on the current path.
/// Why:
///     Re-entering a parent through its glob keeps the parent's own parent relation accurate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextParentOfParent(ancestors: Id[]): Id | undefined {
///   return ancestors.length >= 2 ? ancestors[ancestors.length - 2] : undefined;
/// }
/// ```
fn next_parent_of_parent(ancestors: &[Id]) -> Option<Id> {
    // Fewer than two ancestors means the re-entered module had no parent.
    if ancestors.len() < 2 {
        return None;
    }
    // `get` returns the second-to-last ancestor as the parent of the immediate parent.
    return ancestors.get(ancestors.len() - 2).copied();
}

/// What:
///     `is_keyword_name` says whether a name is a Rust keyword that needs raw-identifier syntax.
/// Why:
///     The plain-word function path accepts only bare identifier segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeywordName(name: string): boolean {
///   return RUST_KEYWORDS.includes(name);
/// }
/// ```
fn is_keyword_name(name: &str) -> bool {
    // `contains` checks the fixed keyword list.
    return RUST_KEYWORDS.contains(&name);
}

/// What:
///     `module_label` names a module prefix in a warning for a person reading stderr.
/// Why:
///     Warnings name where the unfollowed re-export sits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleLabel(prefix: string): string {
///   return prefix === '' ? 'the crate root' : `module \`${prefix}\``;
/// }
/// ```
fn module_label(prefix: &str) -> String {
    // An empty prefix is the crate root module.
    if prefix.is_empty() {
        return String::from("the crate root");
    }
    // `format!` names the nested module path.
    return format!("module `{prefix}`");
}

/// What:
///     `unfollowed_glob_warning` names a glob re-export whose target module is not in the local index.
/// Why:
///     A caller must know that functions reached only through that glob are missing from the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unfollowedGlobWarning(prefix: string, source: string): string {
///   return `cannot follow glob re-export \`${source}::*\` in ${moduleLabel(prefix)}: ...`;
/// }
/// ```
fn unfollowed_glob_warning(
    prefix: &str,
    source: &str,
) -> String {
    // `module_label` describes the module holding the re-export.
    let location: String = module_label(prefix);
    // `format!` names the source glob and explains why it was not followed.
    return format!(
        "cannot follow glob re-export `{source}::*` in {location}: its target module is outside this crate, so functions it re-exports are not listed"
    );
}

/// What:
///     `unfollowed_module_warning` names a module re-export whose target is outside the crate.
/// Why:
///     A caller must know that functions reached only through that module alias are missing from the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unfollowedModuleWarning(prefix: string, source: string, visiblePath: string): string {
///   return `cannot follow module re-export \`${visiblePath}\` (from \`${source}\`) in ${moduleLabel(prefix)}: ...`;
/// }
/// ```
fn unfollowed_module_warning(
    prefix: &str,
    source: &str,
    visible_path: &str,
) -> String {
    // `module_label` describes the module holding the re-export.
    let location: String = module_label(prefix);
    // `format!` names the visible alias, its source and why it was not followed.
    return format!(
        "cannot follow module re-export `{visible_path}` (from `{source}`) in {location}: its target module is outside this crate, so functions it re-exports are not listed"
    );
}

/// What:
///     `join_path` joins a module prefix and an item name with Rust's `::` separator.
/// Why:
///     Root items have no prefix,
///     while nested items always follow two colons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinPath(prefix: string, name: string): string {
///   return prefix === '' ? name : `${prefix}::${name}`;
/// }
/// ```
fn join_path(
    prefix: &str,
    name: &str,
) -> String {
    // An empty prefix means the item sits directly in the crate root.
    if prefix.is_empty() {
        // `to_owned` allocates the owned name text.
        return name.to_owned();
    }
    // `format!` adds the Rust path separator between modules and the item.
    return format!("{prefix}::{name}");
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "public_function_paths_tests.rs"]
mod tests;
