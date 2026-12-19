//! What:
//!     Collects the paths of public free functions a caller can name from a crate root.
//! Why:
//!     `rust-cli-fy --list` shows the function paths that a generated call can write,
//!     including functions reached through public modules and re-exports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function collectPublicFunctionPaths(rustdocCrate: RustdocCrate): string[]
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
///     `BTreeSet` keeps output paths sorted and removes duplicates,
///     while `HashSet` remembers module and prefix pairs already visited.
///     Their siblings `Vec` keeps duplicates and `HashMap` would not keep sorted output.
/// Why:
///     Sorted unique paths make the listing deterministic and make overlapping glob re-exports harmless.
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
///     One pending module to expand at a caller-writable path prefix.
/// Why:
///     A work stack expands module trees and re-export aliases without recursion,
///     and the ancestor ids stop cyclic re-exports from looping forever.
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
    /// checked to stop cycles.
    ancestors: Vec<Id>,
}

/// What:
///     `collect_public_function_paths` walks public modules and re-exports from the crate root.
/// Why:
///     The result names every public free function by the path a caller writes in the generated call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectPublicFunctionPaths(krate: Crate): string[] {
///   const paths = new Set<string>();
///   const work = [{ moduleId: krate.root, prefix: '', ancestors: [] }];
///   // expand modules and uses, inserting public function paths
///   return [...paths].sort();
/// }
/// ```
pub(crate) fn collect_public_function_paths(krate: &Crate) -> Result<Vec<String>, CliError> {
    // `get` finds the root module item in the index, or None for malformed input.
    let root_item = match krate.index.get(&krate.root) {
        Some(item) => item,
        None => {
            return Err(CliError::new(
                "rustdoc JSON has no item for its root module",
            ));
        }
    };
    // `&root_item.inner` borrows the root item's kind without moving the item.
    match &root_item.inner {
        ItemEnum::Module(_) => {}
        _ => {
            return Err(CliError::new("rustdoc JSON root item is not a module"));
        }
    }
    // `BTreeSet::new()` makes an empty sorted set of output paths.
    let mut paths: BTreeSet<String> = BTreeSet::new();
    // `HashSet::new()` remembers module id and prefix pairs already queued.
    let mut seen_modules: HashSet<(Id, String)> = HashSet::new();
    // `Vec::new()` makes an empty work stack; the root module is pushed next.
    let mut work: Vec<ModuleWork> = Vec::new();
    // `insert` records the root before it is pushed so a glob pointing back at it is skipped.
    seen_modules.insert((krate.root, String::new()));
    work.push(ModuleWork {
        module_id: krate.root,
        prefix: String::new(),
        ancestors: Vec::new(),
    });
    // `pop` takes the next module from the work stack until none remain.
    while let Some(current) = work.pop() {
        // A module that already appears above itself on this path would loop forever.
        if current.ancestors.contains(&current.module_id) {
            continue;
        }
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
                ItemEnum::Function(_) => {
                    // `as_deref` borrows the optional name as text.
                    let Some(name) = child.name.as_deref() else {
                        continue;
                    };
                    // `join_path` prefixes this function with the modules already walked.
                    paths.insert(join_path(&current.prefix, name));
                }
                ItemEnum::Module(_) => {
                    // `as_deref` borrows this module's own name.
                    let Some(name) = child.name.as_deref() else {
                        continue;
                    };
                    // The child module's functions live under its name at the current prefix.
                    let prefix: String = join_path(&current.prefix, name);
                    // `insert` skips a module and prefix pair already queued.
                    if seen_modules.insert((*child_id, prefix.clone())) {
                        work.push(ModuleWork {
                            module_id: *child_id,
                            prefix,
                            ancestors: next_ancestors.clone(),
                        });
                    }
                }
                ItemEnum::Use(use_item) => {
                    // A glob re-export pulls the target module's public items into this prefix.
                    if use_item.is_glob {
                        // `id` names the re-exported module, or None for an external primitive.
                        let Some(target_id) = use_item.id else {
                            continue;
                        };
                        // `get` finds the target module item when rustdoc included it.
                        let Some(target_item) = krate.index.get(&target_id) else {
                            continue;
                        };
                        // Only a module target has items to expand at the same prefix.
                        if matches!(target_item.inner, ItemEnum::Module(_))
                            && seen_modules.insert((target_id, current.prefix.clone()))
                        {
                            work.push(ModuleWork {
                                module_id: target_id,
                                prefix: current.prefix.clone(),
                                ancestors: next_ancestors.clone(),
                            });
                        }
                        continue;
                    }
                    // An underscore import is not a name a caller can write.
                    if use_item.name == "_" || use_item.name.is_empty() {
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
                            ItemEnum::Function(_)
                                if target_item.visibility == Visibility::Public =>
                            {
                                // A public function reached through this alias is callable here.
                                paths.insert(target_path);
                            }
                            ItemEnum::Module(_) => {
                                // A re-exported module's public items live under the alias.
                                if seen_modules.insert((target_id, target_path.clone())) {
                                    work.push(ModuleWork {
                                        module_id: target_id,
                                        prefix: target_path,
                                        ancestors: next_ancestors.clone(),
                                    });
                                }
                            }
                            _ => {}
                        },
                        None => {
                            // `paths` describes external items by id, including re-exported functions.
                            if let Some(summary) = krate.paths.get(&target_id)
                                && summary.kind == ItemKind::Function
                            {
                                paths.insert(target_path);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // `into_iter` consumes the sorted set into a list in path order.
    return Ok(paths.into_iter().collect());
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
