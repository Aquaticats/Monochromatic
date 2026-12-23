//! What:
//!  The module chains,
//!  placed modules and library files round five collects from the crate walk
//!  and the plan's placement reading.
//! Why:
//!  A `crate::` path is resolved by module name,
//!  a `super::` or `self::` path by the file's own module chain,
//!  and only a file with a placement row becomes a library file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const known = { files: [], moduleChains: new Map(), chainsByName: new Map(), treeChains: new Set() };
//! ```

/// Import the shared source walk record.
use crate::split_placement_inputs::CrateSources;
/// Import the placement reading and its refusal.
use crate::split_file_placement::{
    PlacementError,
    Placements,
};
/// Import the placement tree facts.
use crate::split_placement_tree::PlacementTree;
/// Import source path helpers.
use crate::split_rust_source_paths::{
    is_placed_by_its_own_row,
    module_chain_of,
    module_of,
};
/// Import the module chain separator.
use crate::split_rust_path_tokens_characters::CHAIN_SEPARATOR;
/// Import the path-based tree relative namer.
use crate::split_syntax_in_code_lines::name_in_tree;
/// Import ordered collections for module lookups.
use std::collections::btree_map::Entry;
/// Import the sorted map and set that keep the known names in order.
///
/// What:
///     `BTreeMap` and `BTreeSet` are sorted collections of owned values in one balanced tree;
///     their siblings `HashMap` and `HashSet` keep no order.
/// Why:
///     the known-name list a round reports is read in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const known = new Map<string, string>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the borrowed path type for the source root.
use std::path::Path;

/// What:
///  One crate file the placement reading gives a crate,
///  with its text and its module chain.
/// Why:
///  Round five counts the paths of every placed file and resolves them against its module chain and crate placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KnownFile = {
///   readonly named: string;
///   readonly text: string;
///   readonly ownChain: readonly string[];
///   readonly crate: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownFile {
    /// The file's path relative to the repository root.
    pub named: String,
    /// The file's whole text.
    pub text: String,
    /// The modules the file stands inside,
    /// its own module last.
    pub own_chain: Vec<String>,
    /// The crate the placement reading places the file in.
    pub crate_name: String,
}

/// What:
///  The placed files and module lookups one source walk gives round five.
/// Why:
///  Crate relative paths resolve against these maps,
///  and a lifted library file needs the names of the program's root modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Known = {
///   readonly files: readonly KnownFile[];
///   readonly moduleChains: ReadonlyMap<string, string>;
///   readonly chainsByName: ReadonlyMap<string, readonly string[]>;
///   readonly treeChains: ReadonlySet<string>;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownFiles {
    /// Every placed crate file in source walk order.
    pub files: Vec<KnownFile>,
    /// The crate each placed module chain belongs to.
    pub module_chains: BTreeMap<String, String>,
    /// The first module chain each module name is placed by.
    pub chains_by_name: BTreeMap<String, Vec<String>>,
    /// Every module chain the tree holds,
    /// placed or not.
    pub tree_chains: BTreeSet<String>,
}

/// What:
///  Read the placed files and module lookups from one walked crate.
/// Why:
///  Every source file contributes its chain to the tree,
///  a placed file contributes its crate and chain,
///  and only a file placed by its own row names a module a path resolves to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of sources.sources) {
///   const under = nameInTree({ root: sourceRoot, path: file });
///   const chain = moduleChainOf({ pathUnderSource: under, subjects: tree.subjects });
///   known.treeChains.add(chain.join(CHAIN_SEPARATOR));
///   const { row } = placements.rowOf(under);
///   if (row === undefined) continue;
///   known.files.push({ named: under, text: sources.texts.get(file) ?? '', ownChain: chain, crate: row.crate });
///   if (!isPlacedByItsOwnRow({ pathUnderSource: under })) continue;
///   known.moduleChains.set(chain.join(CHAIN_SEPARATOR), row.crate);
///   if (!known.chainsByName.has(moduleOf({ pathUnderSource: under })))
///     known.chainsByName.set(moduleOf({ pathUnderSource: under }), chain);
/// }
/// ```
pub fn known_files_of(
    sources: &CrateSources,
    tree: &PlacementTree,
    placements: &Placements<'_>,
    source_root: &Path,
) -> Result<KnownFiles, PlacementError> {
    // The placed files found so far.
    let mut files: Vec<KnownFile> = Vec::new();
    // The crate each placed module chain belongs to.
    let mut module_chains: BTreeMap<String, String> = BTreeMap::new();
    // The first module chain each module name is placed by.
    let mut chains_by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Every module chain the tree holds.
    let mut tree_chains: BTreeSet<String> = BTreeSet::new();
    for file in &sources.sources {
        // This file's path below the crate's `src` folder.
        let under: String = name_in_tree(source_root, file.as_path());
        // The modules this file stands inside,
        // its own module last.
        let chain: Vec<String> = module_chain_of(under.as_str(), &tree.subjects);
        // The joined chain key the tree and placement maps use.
        let chain_key: String = chain.join(CHAIN_SEPARATOR);
        let _ = tree_chains.insert(chain_key.clone());
        // Where the plan puts this file,
        // and the refusal when one path stands twice.
        let answer = placements.row_of(under.as_str())?;
        // The row that places this file,
        // when one does.
        let row = match answer.row {
            Some(found) => found,
            None => continue,
        };
        // This file's text,
        // empty when the walk holds none.
        let text: String = sources
            .texts
            .get(file)
            .cloned()
            .unwrap_or_default();
        files.push(KnownFile {
            named: under.clone(),
            text,
            own_chain: chain.clone(),
            crate_name: row.crate_name.clone(),
        });
        if !is_placed_by_its_own_row(under.as_str()) {
            continue;
        }
        let _ = module_chains.insert(chain_key, row.crate_name.clone());
        // The module name this file is read by from the crate root.
        let module: String = module_of(under.as_str());
        match chains_by_name.entry(module) {
            Entry::Vacant(vacant) => {
                let _ = vacant.insert(chain);
            }
            Entry::Occupied(_) => {}
        }
    }
    return Ok(KnownFiles {
        files,
        module_chains,
        chains_by_name,
        tree_chains,
    });
}
