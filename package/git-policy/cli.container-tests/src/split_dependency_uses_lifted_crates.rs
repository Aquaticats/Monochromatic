//! What:
//!  The crate each lifted library's own package holds,
//!  as its files declare it:
//!  the module chains its files stand in and every declared item name.
//! Why:
//!  Round five resolves `crate::`,
//!  `super::` and `self::` paths of a lifted file against its library's own
//!  crate,
//!  because a path carried over from the program may name a module the
//!  library does not hold.
//!  The existing placement tree,
//!  module chain,
//!  code scan and declaration readers already own each piece,
//!  so this module joins them once per package.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-the-crates-the-lifted-packages-hold.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { liftedCratesOf } from './the-crate-split-rounds-left-the-crates-the-lifted-packages-hold.ts';
//! ```

/// Import the tree-relative name helper of the assigned reading.
/// What:
///  `named_in_tree` names each source file by its path under its package's
///  `src` folder.
/// Why:
///  The module chain of a file is computed from that path under `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nameInTree } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::split_dependency_uses_library_and_folder_readings::named_in_tree;
/// Import the lifted crate record.
/// What:
///  `LiftedCrate` holds the module chains,
///  declared item names and program root names as ordered sets.
/// Why:
///  Every package's answer uses the shared record later round-five readers
///  consume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedCrate = { chains: ReadonlySet<string>; items: ReadonlySet<string>; programRoots: ReadonlySet<string> };
/// ```
use crate::split_library_code_uses_library_file_uses::LiftedCrate;
/// Import one lifted library's source record.
/// What:
///  `LiftedLibrarySources` carries the library name,
///  package and source folders,
///  files and Rust sources with their text.
/// Why:
///  One call reads each package's own crate from these already-read sources
///  without reading the tree again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibrarySources = { library: string; packageFolder: string; sourceFolder: string; files: readonly string[]; sources: readonly string[]; texts: ReadonlyMap<string, string> };
/// ```
use crate::split_library_source_rounds_lifted_sources::LiftedLibrarySources;
/// Import the placement tree builder.
/// What:
///  `placement_tree_of` reads the module declarations and subjects of one
///  already-walked source record.
/// Why:
///  A file's module chain follows the `#[path]` and index declarations the
///  placement tree records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placementTreeOf } from './the-crate-split-rounds-left-placements.ts';
/// ```
use crate::split_placement_tree::placement_tree_of;
/// Import the chain separator constant.
/// What:
///  `CHAIN_SEPARATOR` is the `::` text joining one module chain.
/// Why:
///  Module sets are keyed by joined chains exactly as TypeScript wrote them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHAIN_SEPARATOR } from './the-crate-split-rounds-left-path-characters.ts';
/// ```
use crate::split_rust_path_tokens_characters::CHAIN_SEPARATOR;
/// Import the module chain reader and its declaration record.
/// What:
///  `module_chain_of` returns the modules a file path under `src` stands
///  inside,
///  following the placement tree's subject declarations.
/// Why:
///  A lifted file's `crate::` and relative paths resolve against that chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { moduleChainOf } from './the-crate-split-rounds-left-source-paths.ts';
/// ```
use crate::split_rust_source_paths_paths::module_chain_of;
/// Import the tree source walk record for the placement tree builder.
/// What:
///  `CrateSources` is the string-keyed walk record `placement_tree_of`
///  expects,
///  the sibling of the path-keyed library source record.
/// Why:
///  The placement tree builder was ported over string paths,
///  so the lifted package's already-read files and texts convert into it
///  without walking the tree again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateSources = { files: readonly string[]; sources: readonly string[]; texts: ReadonlyMap<string, string> };
/// ```
use crate::split_rust_source_paths_sources::CrateSources as TreeSources;
/// Import the declared item name reader.
/// What:
///  `declared_items_in` returns every item name a code text declares.
/// Why:
///  A `crate::` path of a lifted file reaches only these declared items of
///  its library's crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { declaredItemsIn } from './the-crate-split-rounds-left-declarations-in-a-text.ts';
/// ```
use crate::split_syntax_in_code_declarations::declared_items_in;
/// Import the comment and literal blanking scan.
/// What:
///  `text_outside_its_comments_and_literals` replaces comments and literals
///  with spaces while keeping line feeds.
/// Why:
///  An item word written inside a comment or a string literal is no
///  declaration of the library's crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textOutsideItsCommentsAndLiterals } from './the-crate-split-rounds-left-code-scans.ts';
/// ```
use crate::split_syntax_in_code_scans::text_outside_its_comments_and_literals;
/// Import serde traits for the public lifted crates record.
/// What:
///  `Serialize` and `Deserialize` let both ordered maps round-trip through
///  JSON.
/// Why:
///  The public record carries `crates` and `chainsOfFiles` as typed ordered
///  maps for follow-up callers and corpus comparisons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedCrates = { crates: ReadonlyMap<string, LiftedCrate>; chainsOfFiles: ReadonlyMap<string, readonly string[]> };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import ordered maps and sets for deterministic crate answers.
/// What:
///  `BTreeMap` is the sorted sibling of `HashMap`,
///  and `BTreeSet` is the sorted sibling of `HashSet`.
/// Why:
///  Crate and file lookups are deterministic,
///  and the shared lifted crate record holds ordered sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crates = new Map<string, LiftedCrate>();
/// const chainsOfFiles = new Map<string, readonly string[]>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import borrowed and owned filesystem path types.
/// What:
///  `Path` is the borrowed source folder view,
///  and `PathBuf` owns the file keys of the chain map.
/// Why:
///  Source folders and files come from `LiftedLibrarySources` as `PathBuf`,
///  while the tree readers borrow one path at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string;
/// ```
use std::path::PathBuf;

/// What every lifted package's own crate holds and where each file stands.
///
/// What:
///  `crates` maps each library job name to its crate record,
///  and `chains_of_files` maps each absolute source path to its module chain.
/// Why:
///  Round five needs both answers from one reading of each package's sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readonly crates: ReadonlyMap<string, LiftedCrate>; readonly chainsOfFiles: ReadonlyMap<string, readonly string[]> }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiftedCrates {
    /// One crate per lifted library,
    /// keyed by its job name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crates: Map<string, LiftedCrate>;
    /// ```
    pub crates: BTreeMap<String, LiftedCrate>,
    /// The modules each package file stands inside,
    /// keyed by the file's absolute path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// chainsOfFiles: Map<string, readonly string[]>;
    /// ```
    pub chains_of_files: BTreeMap<PathBuf, Vec<String>>,
}

// Convert one lifted package's already-read sources into the placement tree record.
//
// In TS you'd write (pseudocode):
// ```ts
// placementTreeOf({ sources: one, sourceRoot: one.sourceFolder });
// ```
fn tree_sources_of(one: &LiftedLibrarySources) -> TreeSources {
    // Every file path as text.
    let files: Vec<String> = one
        .files
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    // Every Rust source path as text, in walk order.
    let sources: Vec<String> = one
        .sources
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    // Each source's text keyed by its path text.
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in &one.texts {
        let _ = texts.insert(
            path.to_string_lossy().into_owned(),
            text.clone(),
        );
    }
    return TreeSources {
        files,
        sources,
        texts,
    };
}

/// Read each lifted library's own crate and each package file's module chain.
///
/// What:
///  builds one crate per lifted library from its files' declarations and
///  module chains,
///  skipping no package the list carries.
/// Why:
///  Round five resolves a lifted file's crate paths against this record,
///  and an absent package holds empty sets rather than no entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function liftedCratesOf({ libraries, programRoots }): { readonly crates: ReadonlyMap<string, LiftedCrate>; readonly chainsOfFiles: ReadonlyMap<string, readonly string[]> }
/// ```
pub fn lifted_crates_of(
    libraries: &[LiftedLibrarySources],
    program_roots: &BTreeSet<String>,
) -> LiftedCrates {
    // One crate per library, keyed by its job name.
    let mut crates: BTreeMap<String, LiftedCrate> = BTreeMap::new();
    // Each package file's module chain, keyed by its absolute path.
    let mut chains_of_files: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for one in libraries {
        // This package's sources converted for the placement tree builder.
        let tree_sources: TreeSources = tree_sources_of(one);
        // The package's module declarations and subject facts.
        let placed = placement_tree_of(&tree_sources, one.source_folder.as_path());
        // Every module chain its files stand in.
        let mut chains: BTreeSet<String> = BTreeSet::new();
        // Every item name its files declare.
        let mut items: BTreeSet<String> = BTreeSet::new();
        for file in &one.sources {
            // This file's path under the package's `src` folder.
            let under: String = named_in_tree(one.source_folder.as_path(), file.as_path());
            // The modules this file stands inside, its own module last.
            let chain: Vec<String> = module_chain_of(under.as_str(), &placed.subjects);
            let _ = chains_of_files.insert(file.clone(), chain.clone());
            let _ = chains.insert(chain.join(CHAIN_SEPARATOR));
            // This file's text, empty when the source record holds none.
            let text: String = match one.texts.get(file) {
                Some(found) => found.clone(),
                None => String::new(),
            };
            // The file's code with comments and literals blanked.
            let code: String = text_outside_its_comments_and_literals(text.as_str());
            for name in declared_items_in(code.as_str()) {
                let _ = items.insert(name);
            }
        }
        let _ = crates.insert(
            one.library.clone(),
            LiftedCrate {
                chains,
                items,
                program_roots: program_roots.clone(),
            },
        );
    }
    return LiftedCrates {
        crates,
        chains_of_files,
    };
}
