//! What:
//!  The module tree of the crate:
//!  the files its manifest starts from,
//!  every `mod` declaration followed in written order,
//!  each file's module chain and whether only tests compile it,
//!  and every unreached `.rs` file.
//! Why:
//!  The compiler decides a file's module from declarations,
//!  so resolution is against this tree and never against guessed file names.
//!  A file reached both by release and test paths is release;
//!  a file reached only through a test-gated declaration is test-only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-module-tree.ts
//! ```

/// Import the crate-root record from the manifest reader.
use crate::crate_loop_crate_manifest::CrateRoot;
/// Import the declaration reader.
use crate::crate_loop_module_declarations::declarations_of;
/// Import the compiler-style file locator.
use crate::crate_loop_module_file_location::locate;
/// Import ordered maps and sets for deterministic lookup.
use std::collections::{
    BTreeMap,
    BTreeSet,
    VecDeque,
};

/// Where the module tree puts one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreePosition = { chain: readonly string[]; testOnly: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreePosition {
    /// The module chain,
    /// module names from the root,
    /// that first reached this file.
    pub chain: Vec<String>,
    /// Whether only test-gated paths reach this file;
    /// false as soon as any release path reaches it.
    pub test_only: bool,
}

/// The crate's module tree,
/// as uses are resolved against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModuleTree = {
///   fileOfChain: Map<string, string>;
///   positionOfFile: Map<string, TreePosition>;
///   unreached: string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleTree {
    /// The file each module chain names,
    /// keyed by the chain's segments joined with `::`.
    pub file_of_chain: BTreeMap<String, String>,
    /// The insertion order of `file_of_chain` keys,
    /// so a record keeps the order the walk first reached each chain.
    pub file_of_chain_order: Vec<String>,
    /// Where each reached file stands,
    /// keyed by its path under the source folder.
    pub position_of_file: BTreeMap<String, TreePosition>,
    /// The insertion order of `position_of_file` keys.
    pub position_order: Vec<String>,
    /// Every `.rs` file under the source folder that no `mod` declaration reaches.
    pub unreached: Vec<String>,
}

/// What:
///  `impl ModuleTree` answers a file's position in the tree and the file a module chain names.
/// Why:
///  resolution asks the tree by file path or by chain,
///  while the record lists keep their first-seen order for the JSON output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tree.positionOfFile.get(file); tree.fileOfChain.get(chain);
/// ```
impl ModuleTree {
    /// The position of one file,
    /// when the tree reaches it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tree.positionOfFile.get(file);
    /// ```
    pub fn position_of(
        &self,
        file: &str,
    ) -> Option<&TreePosition> {
        return self.position_of_file.get(file);
    }

    /// The file one module chain names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tree.fileOfChain.get(chain);
    /// ```
    pub fn file_of(
        &self,
        chain: &str,
    ) -> Option<&String> {
        return self.file_of_chain.get(chain);
    }
}

/// What:
///  `PendingFile` is one file waiting in the walk to have its `mod` declarations read:
///  its path,
///  the chain that reached it,
///  whether every path reaching it is test-gated,
///  and whether it owns a folder.
/// Why:
///  the walk keeps its pending files in a queue instead of recursing,
///  so a deep module tree cannot overflow the stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingFile = { file: string; chain: string[]; testOnly: boolean; ownsFolder: boolean };
/// ```
struct PendingFile {
    /// The file's path under the source folder.
    file: String,
    /// The module chain that reached it.
    chain: Vec<String>,
    /// Whether every path that reached it so far is test-gated.
    test_only: bool,
    /// Whether the file keeps its children beside it,
    /// so `locate` searches the right folder for its declarations.
    owns_folder: bool,
}

/// Follow every `mod` declaration from the crate roots in written order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moduleTreeOf({ roots, files, textOf });
/// ```
pub fn module_tree_of(
    roots: &[CrateRoot],
    files: &[String],
    text_of: &dyn Fn(&str) -> String,
) -> ModuleTree {
    let known: BTreeSet<String> = files.iter().cloned().collect();
    let mut file_of_chain: BTreeMap<String, String> = BTreeMap::new();
    let mut file_of_chain_order: Vec<String> = Vec::new();
    let mut position_of_file: BTreeMap<String, TreePosition> = BTreeMap::new();
    let mut position_order: Vec<String> = Vec::new();
    let mut pending: VecDeque<PendingFile> = VecDeque::new();
    for root in roots {
        pending.push_back(PendingFile {
            file: root.path.clone(),
            chain: Vec::new(),
            test_only: root.test_only,
            owns_folder: true,
        });
    }
    while let Some(one) = pending.pop_front() {
        if !known.contains(&one.file) {
            continue;
        }
        let earlier: Option<TreePosition> = position_of_file.get(&one.file).cloned();
        match earlier {
            Some(earlier_position) => {
                if !earlier_position.test_only || one.test_only {
                    continue;
                }
                let updated: TreePosition = TreePosition {
                    chain: earlier_position.chain,
                    test_only: false,
                };
                let _ = position_of_file.insert(one.file.clone(), updated);
            }
            None => {
                let position: TreePosition = TreePosition {
                    chain: one.chain.clone(),
                    test_only: one.test_only,
                };
                let _ = position_of_file.insert(one.file.clone(), position);
                position_order.push(one.file.clone());
                let key: String = one.chain.join("::");
                if !file_of_chain.contains_key(&key) {
                    file_of_chain_order.push(key.clone());
                }
                let _ = file_of_chain.insert(key, one.file.clone());
            }
        }
        for declaration in declarations_of(&text_of(&one.file)) {
            let placed = locate(&declaration, &one.file, one.owns_folder, &known);
            let child_path: String = match placed.path {
                Some(path) => path,
                None => continue,
            };
            let mut child_chain: Vec<String> = one.chain.clone();
            child_chain.push(declaration.name);
            pending.push_back(PendingFile {
                file: child_path,
                chain: child_chain,
                test_only: one.test_only || declaration.test_only,
                owns_folder: placed.owns_folder,
            });
        }
    }
    let unreached: Vec<String> = files
        .iter()
        .filter(|file| return !position_of_file.contains_key(*file))
        .cloned()
        .collect();
    return ModuleTree {
        file_of_chain,
        file_of_chain_order,
        position_of_file,
        position_order,
        unreached,
    };
}
