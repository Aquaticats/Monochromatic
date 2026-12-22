//! What:
//!  The counted paths one file of the program crate writes,
//!  and the counted paths one file of a lifted library's package writes.
//! Why:
//!  A program-crate file resolves relative paths against the program's module tree,
//!  while a lifted file resolves its own crate paths against its library's crate and names
//!  other split crates by their written names.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-library-file-uses.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { countedPathsOfACrateFile, countedPathsOfALiftedFile, type LiftedCrate } from './the-crate-split-rounds-left-library-file-uses.ts';
//! ```

/// Import the crate-name path reader and its record.
/// What:
///     `crate_paths_in` finds paths written by another split crate's name and
///     `CrateNamePath` carries the crate,
///     written path and brace-list flag.
/// Why:
///     A lifted library's file reaches another crate only by such a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cratePathsIn, type CrateNamePath } from './the-crate-split-rounds-left-crate-names-in-a-text.ts';
/// ```
use crate::split_library_code_uses_crate_names_in_a_text::{
    CrateNamePath,
    crate_paths_in,
};
/// Import the counted path record and its use and beginning enums.
/// What:
///     `CountedPath` is the typed answer record,
///     `Use` names the five use categories and
///     `LibraryPathBeginning` names each path beginning.
/// Why:
///     Both counted-path functions return the shared record shape the count line consumes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CountedPath, type LibraryPathBeginning, type Use } from './the-crate-split-rounds-left-library-file-uses.ts';
/// ```
use crate::split_library_code_uses_library_path_counts::{
    CountedPath,
    LibraryPathBeginning,
    Use,
};
/// Import the shared library use predicates and module resolver.
/// What:
///     `is_above` tests the crate order,
///     `is_the_program` tests program and folded names,
///     and `module_named_by_a_path` resolves one path's module chain.
/// Why:
///     The counted path reading assigns each use with those shared predicates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAbove, isTheProgram, moduleNamedByAPath } from './the-crate-split-rounds-left-library-uses.ts';
/// ```
use crate::split_library_code_uses_library_uses::{
    is_above,
    is_the_program,
    module_named_by_a_path,
};
/// Import the module chain separator.
/// What:
///     `CHAIN_SEPARATOR` is the `::` text between module names.
/// Why:
///     Module maps are keyed by chains joined with this separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHAIN_SEPARATOR } from './the-crate-split-rounds-left-path-characters.ts';
/// ```
use crate::split_rust_path_tokens_characters::CHAIN_SEPARATOR;
/// Import the path reader,
/// its record and its spelling helper.
/// What:
///     `paths_in` finds every `crate::`,
///     `self::` and `super::` path,
///     `PathInText` carries one path,
///     `PathBeginning` names its beginning and
///     `path_text` spells it again.
/// Why:
///     Every crate file path is read by the shared path-token reader rather than rescanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PathBeginning, type PathInText, pathText, pathsIn } from './the-crate-split-rounds-left-paths-in-a-text.ts';
/// ```
use crate::split_rust_path_tokens_paths_in_text::{
    PathBeginning,
    PathInText,
    path_text,
    paths_in,
};
/// Import the serde traits for the lifted crate record.
/// What:
///     `Serialize` and `Deserialize` let the public lifted-crate record round-trip through JSON.
/// Why:
///     The captured corpus supplies that record and compares the counted path answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedCrate = { chains: ReadonlySet<string>; items: ReadonlySet<string>; programRoots: ReadonlySet<string> };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import ordered maps and sets for module and crate lookups.
/// What:
///     `BTreeMap` is the sorted map sibling and `BTreeSet` is the sorted set sibling.
/// Why:
///     Every lookup is deterministic and the public lifted-crate record keeps ordered sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chains = new Set<string>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// A lifted library's own crate as its files declare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedCrate = {
///   readonly chains: ReadonlySet<string>;
///   readonly items: ReadonlySet<string>;
///   readonly programRoots: ReadonlySet<string>;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiftedCrate {
    /// Every module chain the library's own files declare,
    /// joined with the chain separator.
    pub chains: BTreeSet<String>,
    /// Every item name the library's own files declare.
    pub items: BTreeSet<String>,
    /// Root module names the program's crate holds.
    pub program_roots: BTreeSet<String>,
}

/// The paths one file of the program crate writes,
/// each with the use it makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countedPathsOfACrateFile(input): readonly CountedPath[] {
///   return pathsIn({ text: input.text }).map((path) => ({
///     use: useOfPath({ ...input, path }),
///     beginning: path.beginning,
///     written: pathText({ path }),
///     inBraceList: path.inBraceList,
///   }));
/// }
/// ```
pub fn counted_paths_of_a_crate_file(
    text: &str,
    own_chain: &[String],
    chains_by_name: &BTreeMap<String, Vec<String>>,
    module_chains: &BTreeMap<String, String>,
    tree_chains: &BTreeSet<String>,
    own: &str,
    order: &[String],
    folded: &[String],
) -> Vec<CountedPath> {
    // The paths counted so far.
    let mut counted: Vec<CountedPath> = Vec::new();
    for path in paths_in(text) {
        // What use this path makes of the crate it names.
        let use_kind: Use = use_of_path(
            &path,
            own_chain,
            chains_by_name,
            module_chains,
            tree_chains,
            own,
            order,
            folded,
        );
        // The path as the file wrote it.
        let written: String = path_text(&path);
        counted.push(CountedPath {
            use_kind,
            beginning: LibraryPathBeginning::from(path.beginning),
            written,
            in_brace_list: path.in_brace_list,
        });
    }
    return counted;
}

/// The paths one file of a lifted library's package writes,
/// each with the use it makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countedPathsOfALiftedFile(input): readonly CountedPath[] {
///   const ownCrate = pathsIn({ text: input.text }).map((path) => ({
///     use: useOfAnOwnCratePath({ path, ownChain: input.ownChain, crate: input.crate }),
///     beginning: path.beginning,
///     written: pathText({ path }),
///     inBraceList: path.inBraceList,
///   }));
///   const namedCrates = cratePathsIn({ text: input.text, crates: input.order }).map((path) => ({
///     use: useOfNamedCrate({ crate: path.crate, own: input.own, order: input.order, folded: input.folded }),
///     beginning: 'crateName',
///     written: path.written,
///     inBraceList: path.inBraceList,
///   }));
///   return [...ownCrate, ...namedCrates];
/// }
/// ```
pub fn counted_paths_of_a_lifted_file(
    text: &str,
    own_chain: &[String],
    lifted_crate: &LiftedCrate,
    own: &str,
    order: &[String],
    folded: &[String],
) -> Vec<CountedPath> {
    // The paths counted so far, own-crate paths first.
    let mut counted: Vec<CountedPath> = Vec::new();
    for path in paths_in(text) {
        // What use this path makes of the library's own crate.
        let use_kind: Use = use_of_an_own_crate_path(&path, own_chain, lifted_crate);
        // The path as the file wrote it.
        let written: String = path_text(&path);
        counted.push(CountedPath {
            use_kind,
            beginning: LibraryPathBeginning::from(path.beginning),
            written,
            in_brace_list: path.in_brace_list,
        });
    }
    // The paths the file writes by another split crate's name.
    let named: Vec<CrateNamePath> = crate_paths_in(text, order);
    for path in named {
        // What use this named crate makes.
        let use_kind: Use = use_of_named_crate(path.crate_name.as_str(), own, order, folded);
        counted.push(CountedPath {
            use_kind,
            beginning: LibraryPathBeginning::CrateName,
            written: path.written,
            in_brace_list: path.in_brace_list,
        });
    }
    return counted;
}

/// What one program-crate path makes of the crate its module is placed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useOfPath(input): Use {
///   const { chain } = moduleNamedByAPath(...);
///   const crate = chain === undefined ? undefined : moduleChains.get(chain.join(CHAIN_SEPARATOR));
///   if (crate === undefined) return 'unplaced';
///   if (crate === own) return 'own';
///   if (isTheProgram({ crate, folded })) return 'program';
///   if (isAbove({ order, user: own, named: crate })) return 'above';
///   return 'below';
/// }
/// ```
fn use_of_path(
    path: &PathInText,
    own_chain: &[String],
    chains_by_name: &BTreeMap<String, Vec<String>>,
    module_chains: &BTreeMap<String, String>,
    tree_chains: &BTreeSet<String>,
    own: &str,
    order: &[String],
    folded: &[String],
) -> Use {
    // The module chain this path names, when one placed module answers it.
    let chain: Option<Vec<String>> =
        module_named_by_a_path(path, own_chain, chains_by_name, module_chains, tree_chains);
    // The crate that module's file is placed in, when the map names one.
    let placed_crate: Option<&String> = match &chain {
        Some(found) => module_chains.get(&found.join(CHAIN_SEPARATOR)),
        None => None,
    };
    // The crate text, or nothing when no module placement answers the path.
    let crate_text: &str = match placed_crate {
        Some(found) => found.as_str(),
        None => return Use::Unplaced,
    };
    if crate_text == own {
        return Use::Own;
    }
    if is_the_program(crate_text, folded) {
        return Use::Program;
    }
    if is_above(order, own, crate_text) {
        return Use::Above;
    }
    return Use::Below;
}

/// What one path of a lifted crate makes of the library's own crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useOfAnOwnCratePath({ path, ownChain, crate }): Use {
///   const base = path.beginning === 'crate' ? [] : ownChain.slice(0, ownChain.length - path.upSteps);
///   const resolved = [...base, ...path.segments];
///   for (let length = resolved.length; length > base.length; length -= 1) {
///     if (crate.chains.has(resolved.slice(0, length).join(CHAIN_SEPARATOR))) return 'own';
///   }
///   const first = path.segments.at(0);
///   if (first === undefined) return 'own';
///   if (crate.items.has(first)) return 'own';
///   if (crate.programRoots.has(first)) return 'program';
///   return 'unplaced';
/// }
/// ```
fn use_of_an_own_crate_path(
    path: &PathInText,
    own_chain: &[String],
    lifted_crate: &LiftedCrate,
) -> Use {
    // The module chain the path's names are read from.
    let base: Vec<String> = if path.beginning == PathBeginning::Crate {
        Vec::new()
    } else {
        // How many of the file's own chain names remain after the path's up steps.
        let end: usize = own_chain.len().saturating_sub(path.up_steps);
        own_chain[..end].to_vec()
    };
    // The base chain followed by the path's own names.
    let mut resolved: Vec<String> = Vec::with_capacity(base.len() + path.segments.len());
    resolved.extend(base.iter().cloned());
    resolved.extend(path.segments.iter().cloned());
    // The longest run that may name a module of the library starts at the whole chain.
    let mut length: usize = resolved.len();
    while length > base.len() {
        // The run of names this step asks the library's module chains about.
        let run: &[String] = &resolved[..length];
        let key: String = run.join(CHAIN_SEPARATOR);
        if lifted_crate.chains.contains(&key) {
            return Use::Own;
        }
        length -= 1;
    }
    // The path's first written name, which decides item and program-root use.
    let first: Option<&String> = path.segments.first();
    match first {
        Some(name) => {
            if lifted_crate.items.contains(name) {
                return Use::Own;
            }
            if lifted_crate.program_roots.contains(name) {
                return Use::Program;
            }
            return Use::Unplaced;
        }
        None => return Use::Own,
    }
}

/// What one crate-name path of a lifted file makes of another crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useOfNamedCrate({ crate, own, order, folded }): Use {
///   if (isTheProgram({ crate, folded })) return 'program';
///   if (crate === own) return 'own';
///   return isAbove({ order, user: own, named: crate }) ? 'above' : 'below';
/// }
/// ```
fn use_of_named_crate(
    crate_name: &str,
    own: &str,
    order: &[String],
    folded: &[String],
) -> Use {
    if is_the_program(crate_name, folded) {
        return Use::Program;
    }
    if crate_name == own {
        return Use::Own;
    }
    if is_above(order, own, crate_name) {
        return Use::Above;
    }
    return Use::Below;
}
