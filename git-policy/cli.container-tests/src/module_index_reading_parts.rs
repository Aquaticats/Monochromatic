//! What:
//!  The working shapes the index reading,
//!  carrying and writing answer beside the public split answer.
//! Why:
//!  The body and list readers return typed items and findings,
//!  and the writer groups carried material by target folder without duplicating those records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { CarriedMod, CarriedUse, CarriedEntry } from './native-one-index-per-target-folder-parts.ts';
//! ```

/// Import old items and refused-line findings.
use crate::module_index_parts::{
    LineFinding,
    OldItem,
    ReportedTargetFolder,
    TargetFolderIndex,
};
/// Import serialization traits for fixture reference records.
use serde::{
    Deserialize,
    Serialize,
};

/// What reading one old index's body answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadBodyAnswer = { items: readonly OldItem[]; findings: readonly LineFinding[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadBodyAnswer {
    /// The carried items,
    /// in the old order.
    pub items: Vec<OldItem>,
    /// The findings,
    /// in line order.
    pub findings: Vec<LineFinding>,
}

/// One carried `mod` line,
/// ready for its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedMod = { targetFolder: string; order: number; lines: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarriedMod {
    /// The target folder's name.
    pub target_folder: String,
    /// The declaration's own order among the old body's items.
    pub order: usize,
    /// The lines the new index holds for it:
    /// its block and its renamed declaration.
    pub lines: Vec<String>,
}

/// One carried `use` item,
/// ready for its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedUse = { targetFolder: string; order: number; lines: readonly string[]; reexportedNames: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarriedUse {
    /// The target folder's name.
    pub target_folder: String,
    /// The item's own order among the old body's items.
    pub order: usize,
    /// The lines the new index holds for it:
    /// its block and its renamed item.
    pub lines: Vec<String>,
    /// Every name the item re-exports in its target folder.
    pub reexported_names: Vec<String>,
}

/// One carried list entry,
/// ready for its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedEntry = { targetFolder: string; order: number; lines: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarriedEntry {
    /// The target folder's name.
    pub target_folder: String,
    /// The entry's own order among the old list's entries.
    pub order: usize,
    /// The lines the new index holds for it:
    /// the renamed entry line and its continuation lines.
    pub lines: Vec<String>,
}

/// What carrying one old body's `mod` lines and `use` items answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedItemsAnswer = { mods: readonly CarriedMod[]; uses: readonly CarriedUse[]; findings: readonly LineFinding[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarriedItemsAnswer {
    /// The carried `mod` lines.
    pub mods: Vec<CarriedMod>,
    /// The carried `use` items.
    pub uses: Vec<CarriedUse>,
    /// The lines this reading refuses.
    pub findings: Vec<LineFinding>,
}

/// What carrying one old list's entries answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedEntriesAnswer = { carried: readonly CarriedEntry[]; findings: readonly LineFinding[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarriedEntriesAnswer {
    /// The carried list entries.
    pub carried: Vec<CarriedEntry>,
    /// The lines this reading refuses.
    pub findings: Vec<LineFinding>,
}

/// Each target folder's new index and every target folder the writing reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenIndexes = { indexes: readonly TargetFolderIndex[]; reportedTargetFolders: readonly ReportedTargetFolder[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WrittenIndexes {
    /// One index for each target folder that receives material,
    /// in code unit order by the folder's name.
    pub indexes: Vec<TargetFolderIndex>,
    /// Every target folder the writing reports,
    /// in code unit order by the folder's name.
    pub reported_target_folders: Vec<ReportedTargetFolder>,
}

/// Every name an old `pub use` item re-exports,
/// with the module its item names first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReexportedItem = { module: string; names: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReexportedItem {
    /// The module the item names first.
    pub module: String,
    /// Every name the item makes available,
    /// in the order it writes them.
    pub names: Vec<String>,
}
