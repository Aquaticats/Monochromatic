//! What:
//!  The crate order,
//!  crate spelling,
//!  package-name conversion,
//!  program and order predicates,
//!  and module resolution of one path.
//! Why:
//!  Round five's library use reading needs one shared answer for crate names and for the module a
//!  `crate::`,
//!  `self::` or `super::` path names.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-library-uses.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { orderOf, writtenNameOf, crateOfPackage, isTheProgram, isAbove, moduleNamedByAPath } from './the-crate-split-rounds-left-library-uses.ts';
//! ```

/// Import the shared program crate,
/// package and prefix constants.
/// What:
///     `PROGRAM_CRATE` is the plan's name for the program,
///     `PROGRAM_PACKAGE` is its published package name,
///     and `PACKAGE_NAME_PREFIX` prefixes every library package name.
/// Why:
///     These values already belong to the shared crate-split reading records,
///     so reusing them keeps spelling and package conversion from drifting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PACKAGE_NAME_PREFIX, PROGRAM_CRATE, PROGRAM_PACKAGE } from './the-crate-split-rounds-left-reading.ts';
/// ```
use crate::split_placement_inputs_reading::{
    PACKAGE_NAME_PREFIX,
    PROGRAM_CRATE,
    PROGRAM_PACKAGE,
};
/// Import the separator a module chain is joined with.
/// What:
///     `CHAIN_SEPARATOR` is the `::` text between module names.
/// Why:
///     Map keys and joined chains must use the same separator the path readers write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHAIN_SEPARATOR } from './the-crate-split-rounds-left-path-characters.ts';
/// ```
use crate::split_rust_path_tokens_characters::CHAIN_SEPARATOR;
/// Import the path record and its three beginnings.
/// What:
///     `PathInText` carries the path beginning,
///     up steps and names,
///     and `PathBeginning` names the crate root,
///     this module or a parent module.
/// Why:
///     Module resolution reads those fields directly instead of a second path shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathBeginning, PathInText } from './the-crate-split-rounds-left-paths-in-a-text.ts';
/// ```
use crate::split_rust_path_tokens_paths_in_text::{
    PathBeginning,
    PathInText,
};
/// Import ordered maps and sets for module lookups.
/// What:
///     `BTreeMap` is the sorted sibling of `HashMap`,
///     and `BTreeSet` is the sorted sibling of `HashSet`.
/// Why:
///     Both answer membership deterministically and keep public records ordered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chainsByName = new Map<string, readonly string[]>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// The order the crates stand in for one crate's use of another.
///
/// What:
///     puts every lifted library first,
///     then the program crate,
///     then every crate name that folds into the program.
/// Why:
///     The plan's lift order decides which library uses are allowed and which make a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orderOf({ lifted, folded }): readonly string[] {
///   return [...lifted, PROGRAM_CRATE, ...folded];
/// }
/// ```
pub fn order_of(
    lifted: &[String],
    folded: &[String],
) -> Vec<String> {
    // The crate order built so far.
    let mut order: Vec<String> = Vec::new();
    order.extend(lifted.iter().cloned());
    order.push(PROGRAM_CRATE.to_string());
    order.extend(folded.iter().cloned());
    return order;
}

/// The name a Rust file writes one crate of the split by.
///
/// What:
///     converts the plan's crate name to its package name with hyphens replaced by underscores.
/// Why:
///     Package names carry hyphens,
///     which a Rust identifier cannot hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenNameOf({ crate }): string {
///   const name = crate === PROGRAM_CRATE ? PROGRAM_PACKAGE : `${PACKAGE_NAME_PREFIX}${crate}`;
///   return name.split('-').join('_');
/// }
/// ```
pub fn written_name_of(crate_name: &str) -> String {
    // The package name before hyphen replacement.
    let package_name: String = if crate_name == PROGRAM_CRATE {
        PROGRAM_PACKAGE.to_string()
    } else {
        format!("{PACKAGE_NAME_PREFIX}{crate_name}")
    };
    return package_name.replace('-', "_");
}

/// The crate name of one package of this repository.
///
/// What:
///     strips the package prefix,
///     maps the program package to `cli`,
///     and leaves an unknown package name as itself.
/// Why:
///     A manifest names a dependency by package name while every use reading keys crates by crate name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateOfPackage({ packageName }): string {
///   if (packageName === PROGRAM_PACKAGE) return PROGRAM_CRATE;
///   if (!packageName.startsWith(PACKAGE_NAME_PREFIX)) return packageName;
///   return packageName.slice(PACKAGE_NAME_PREFIX.length);
/// }
/// ```
pub fn crate_of_package(package_name: &str) -> String {
    if package_name == PROGRAM_PACKAGE {
        return PROGRAM_CRATE.to_string();
    }
    if !package_name.starts_with(PACKAGE_NAME_PREFIX) {
        return package_name.to_string();
    }
    // The package's name after the shared prefix.
    let after_prefix: &str = match package_name.get(PACKAGE_NAME_PREFIX.len()..) {
        Some(found) => found,
        None => package_name,
    };
    return after_prefix.to_string();
}

/// Whether a crate name is the program's own.
///
/// What:
///     accepts the program crate itself and every crate name the plan folds into the program.
/// Why:
///     A library file naming a folded crate names the program and breaks the stand-alone rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTheProgram({ crate, folded }): boolean {
///   return crate === PROGRAM_CRATE || folded.includes(crate);
/// }
/// ```
pub fn is_the_program(
    crate_name: &str,
    folded: &[String],
) -> bool {
    if crate_name == PROGRAM_CRATE {
        return true;
    }
    return folded.iter().any(|one| return one == crate_name);
}

/// Whether the crate order puts the named library above the user's crate.
///
/// What:
///     returns true only when both names stand in the order and the named one comes first.
/// Why:
///     A library may use a library above it and may not use one below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAbove({ order, user, named }): boolean {
///   const userPlace = order.indexOf(user);
///   const namedPlace = order.indexOf(named);
///   if (userPlace === -1 || namedPlace === -1) return false;
///   return namedPlace < userPlace;
/// }
/// ```
pub fn is_above(
    order: &[String],
    user: &str,
    named: &str,
) -> bool {
    // Where the using crate stands in the order, when it stands there.
    let user_place: Option<usize> = order.iter().position(|one| return one == user);
    // Where the named crate stands in the order, when it stands there.
    let named_place: Option<usize> = order.iter().position(|one| return one == named);
    match (user_place, named_place) {
        (Some(user_at), Some(named_at)) => return named_at < user_at,
        _ => return false,
    }
}

/// The module chain one path names,
/// read from the file's own module and the crate root.
///
/// What:
///     a `crate::` path searches the placed module names for its first known segment,
///     and a `self::` or `super::` path resolves its names against the file's module chain,
///     preferring the longest placed run and then the base module.
/// Why:
///     The reading's criterion is about the file a use reaches,
///     so the path's beginning decides where its names start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleNamedByAPath({ path, ownChain, chainsByName, moduleChains, treeChains }): { chain?: readonly string[] } {
///   if (path.beginning === 'crate') return namedFromTheCrateRoot({ segments: path.segments, chainsByName });
///   return namedFromThisModule({ path, ownChain, moduleChains, treeChains });
/// }
/// ```
pub fn module_named_by_a_path(
    path: &PathInText,
    own_chain: &[String],
    chains_by_name: &BTreeMap<String, Vec<String>>,
    module_chains: &BTreeMap<String, String>,
    tree_chains: &BTreeSet<String>,
) -> Option<Vec<String>> {
    if path.beginning == PathBeginning::Crate {
        return named_from_the_crate_root(path.segments.as_slice(), chains_by_name);
    }
    return named_from_this_module(path, own_chain, module_chains, tree_chains);
}

/// The module chain a crate-root path names.
///
/// What:
///     finds the first segment present in the module-name map and answers its chain,
///     or nothing when no segment names a placed module.
/// Why:
///     A path from the crate root can spell a parent module before the module the plan places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedFromTheCrateRoot({ segments, chainsByName }): { chain?: readonly string[] } {
///   const named = segments.find((segment) => chainsByName.has(segment));
///   if (named === undefined) return {};
///   return { chain: chainsByName.get(named) ?? [] };
/// }
/// ```
fn named_from_the_crate_root(
    segments: &[String],
    chains_by_name: &BTreeMap<String, Vec<String>>,
) -> Option<Vec<String>> {
    for segment in segments {
        if let Some(chain) = chains_by_name.get(segment) {
            return Some(chain.clone());
        }
    }
    return None;
}

/// The module chain a relative path names from the file's own module.
///
/// What:
///     removes one module per `super::` step from the file's chain,
///     extends it with the path's names,
///     and returns the longest placed run,
///     then a placed base when the first path name is no tree-held module,
///     or nothing when no module is placed.
/// Why:
///     A relative path can reach an item in its own module or a module above it,
///     and a name the tree holds with no placement must stay unplaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedFromThisModule({ path, ownChain, moduleChains, treeChains }): { chain?: readonly string[] } {
///   const base = ownChain.slice(0, ownChain.length - path.upSteps);
///   const resolved = [...base, ...path.segments];
///   for (let length = resolved.length; length > base.length; length -= 1) {
///     const chain = resolved.slice(0, length);
///     if (moduleChains.has(chain.join(CHAIN_SEPARATOR))) return { chain };
///   }
///   const first = path.segments.at(0);
///   if (first === undefined) return moduleChains.has(base.join(CHAIN_SEPARATOR)) ? { chain: base } : {};
///   if (treeChains.has([...base, first].join(CHAIN_SEPARATOR))) return {};
///   if (moduleChains.has(base.join(CHAIN_SEPARATOR))) return { chain: base };
///   return {};
/// }
/// ```
fn named_from_this_module(
    path: &PathInText,
    own_chain: &[String],
    module_chains: &BTreeMap<String, String>,
    tree_chains: &BTreeSet<String>,
) -> Option<Vec<String>> {
    // How many names of the file's chain remain after its `super::` steps.
    let base_len: usize = own_chain.len().saturating_sub(path.up_steps);
    // The module chain the path's names are read from.
    let base: &[String] = &own_chain[..base_len];
    // The base chain followed by the path's own names.
    let mut resolved: Vec<String> = Vec::with_capacity(base.len() + path.segments.len());
    resolved.extend(base.iter().cloned());
    resolved.extend(path.segments.iter().cloned());
    // The longest run that may name a placed module starts at the whole resolved chain.
    let mut length: usize = resolved.len();
    while length > base.len() {
        // The run of names this step asks the placed module map about.
        let run: &[String] = &resolved[..length];
        let key: String = run.join(CHAIN_SEPARATOR);
        if module_chains.contains_key(&key) {
            return Some(run.to_vec());
        }
        length -= 1;
    }
    // The path's first written name, which decides item and base fallback.
    let first: Option<&String> = path.segments.first();
    match first {
        Some(name) => {
            // The base chain with the path's first name appended for the tree lookup.
            let mut with_first: Vec<String> = base.to_vec();
            with_first.push(name.clone());
            let tree_key: String = with_first.join(CHAIN_SEPARATOR);
            if tree_chains.contains(&tree_key) {
                return None;
            }
            // The base module key for the fallback lookup.
            let base_key: String = base.join(CHAIN_SEPARATOR);
            if module_chains.contains_key(&base_key) {
                return Some(base.to_vec());
            }
            return None;
        }
        None => {
            // The base module key for the fallback lookup.
            let base_key: String = base.join(CHAIN_SEPARATOR);
            if module_chains.contains_key(&base_key) {
                return Some(base.to_vec());
            }
            return None;
        }
    }
}
