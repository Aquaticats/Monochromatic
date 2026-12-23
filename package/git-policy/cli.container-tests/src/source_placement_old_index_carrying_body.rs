//! What:
//!  Carrying each old-index `mod` line and `use` item to its target folder.
//! Why:
//!  A module is looked up by the name the line gives,
//!  a use item by the module its path places,
//!  and an absolute use item whose module nothing places stays in every target index.
//!  Each refused line keeps its comment block.
//!  Captured from `native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { carriedItemsOf, pathOfBlock } from './native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts';
//! ```

/// Import the old-index records and finding shape.
use crate::source_placement_old_index_parts::{
    CarriedMod,
    CarriedUse,
    DeclaredModulePlacement,
    LineFinding,
    OldItem,
    ParsedOldIndex,
    UnsplitReason,
};
/// Import the old-index line readers and renaming helpers.
///
/// What:
///     `path_value_in` reads the `#[path]` value a line names,
///     or empty when the line carries no attribute.
///     Its sibling a hand split on `"` would miss the attribute opening.
/// Why:
///     a carried `mod` line is rewritten only where its block holds a `path` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathValueIn } from './native-one-index-per-target-folder-reading-the-lines.ts';
/// ```
use crate::source_placement_old_index_lines::path_value_in;
/// Import the helpers that rewrite a carried name.
///
/// What:
///     `declaration_renamed` swaps the module name inside a `mod` declaration,
///     `path_renamed` the file name inside a `#[path]` attribute,
///     and `use_renamed` the first module name of a `use` item;
///     their sibling a whole-text replace would also hit a second mention of the name.
/// Why:
///     every carried line must name the file and module its new folder gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { declarationRenamed, pathRenamed, useRenamed } from './native-one-index-per-target-folder-renaming.ts';
/// ```
use crate::source_placement_old_index_renaming::{
    declaration_renamed,
    path_renamed,
    use_renamed,
};
/// Import the reader of the names one `use` item re-exports.
///
/// What:
///     `reexported_names_of` lists the names a `use` item brings into its new module,
///     the alias where the item renames one;
///     its sibling the item's whole text would also name the module path.
/// Why:
///     the sweep report lists which names a moved file re-exports to its reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reexportedNamesOf } from './native-one-index-per-target-folder-reexports.ts';
/// ```
use crate::source_placement_old_index_reexports::reexported_names_of;
/// Import the use-path helpers from the sibling file.
use crate::source_placement_old_index_use_paths::{
    absolute_use_rewritten,
    placed_module_of,
    without_use_item_opening,
};
/// Import sorted maps for placements.
use std::collections::BTreeMap;

/// The `#[path]` value one declaration's block carries,
/// or empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathOfBlock({ block }: { block: string[] }): string
/// ```
pub fn path_of_block(block: &[String]) -> String {
    for line in block {
        let value: String = path_value_in(line);
        if !value.is_empty() {
            return value;
        }
    }
    return String::new();
}

/// The carried items and findings of one old index's body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedItems = { mods: CarriedMod[]; uses: CarriedUse[]; findings: LineFinding[] };
/// ```
pub struct CarriedItems {
    /// The carried `mod` lines in old order.
    pub mods: Vec<CarriedMod>,
    /// The carried `use` items in old order.
    pub uses: Vec<CarriedUse>,
    /// The lines this reading refuses.
    pub findings: Vec<LineFinding>,
}

/// Carry every `mod` line and `use` item of an old index to its target folder or refuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function carriedItemsOf({ parsed, placements, everyTargetFolder, folderPath }: ...): CarriedItems
/// ```
pub fn carried_items_of(
    parsed: &ParsedOldIndex,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
    every_target_folder: &[String],
    folder_path: &str,
) -> CarriedItems {
    // The carried `mod` lines.
    let mut mods: Vec<CarriedMod> = Vec::new();
    // The carried `use` items.
    let mut uses: Vec<CarriedUse> = Vec::new();
    // The lines this reading refuses.
    let mut findings: Vec<LineFinding> = Vec::new();
    for (at, item) in parsed.items.iter().enumerate() {
        match item {
            OldItem::Mod(module_item) => {
                // The placement of the module this line declares.
                let placement = match placements.get(&module_item.name) {
                    Some(found) => found,
                    None => {
                        findings.push(LineFinding {
                            line: module_item.line,
                            text: module_item.declaration.clone(),
                            block: module_item.block.clone(),
                            reason: UnsplitReason::NamesNoPlacedModule,
                        });
                        continue;
                    }
                };
                if placement.a_folder_of_its_own {
                    continue;
                }
                // The `#[path]` value above the declaration, when present.
                let path: String = path_of_block(&module_item.block);
                // The module name the line declares after the move.
                let target_module: String = if path.is_empty() {
                    placement.target_module.clone()
                } else {
                    module_item.name.clone()
                };
                // The block with a `#[path]` value following the new file name.
                let mut block: Vec<String> = Vec::new();
                for line in &module_item.block {
                    if path.is_empty() {
                        block.push(line.clone());
                    } else {
                        block.push(path_renamed(line, &placement.target_module));
                    }
                }
                block.push(declaration_renamed(
                    &module_item.declaration,
                    &module_item.name,
                    &target_module,
                ));
                mods.push(CarriedMod {
                    target_folder: placement.target_folder.clone(),
                    order: at,
                    lines: block,
                });
            }
            OldItem::Use(use_item) => {
                // The placed module the item's path names, when one is found.
                let walked: Option<String> = placed_module_of(use_item, placements);
                // The module name the placement is looked up by.
                let named: String = if placements.contains_key(&use_item.module) {
                    use_item.module.clone()
                } else {
                    match &walked {
                        Some(found) => found.clone(),
                        None => use_item.module.clone(),
                    }
                };
                let placement = placements.get(&named);
                // The item's whole text over its lines.
                let item_text: String = use_item.lines.join("\n");
                match placement {
                    None => {
                        let absolute_use: bool =
                            without_use_item_opening(&item_text).starts_with("crate::");
                        if absolute_use && !every_target_folder.is_empty() {
                            // The item's lines with its own folder rewritten.
                            let mut absolute: Vec<String> = Vec::new();
                            for line in &use_item.lines {
                                absolute.push(absolute_use_rewritten(
                                    line,
                                    folder_path,
                                    placements,
                                ));
                            }
                            for every in every_target_folder {
                                let mut lines: Vec<String> = use_item.block.clone();
                                lines.extend(absolute.clone());
                                uses.push(CarriedUse {
                                    target_folder: every.clone(),
                                    order: at,
                                    lines,
                                    reexported_names: Vec::new(),
                                });
                            }
                            continue;
                        }
                        findings.push(LineFinding {
                            line: use_item.line,
                            text: item_text,
                            block: use_item.block.clone(),
                            reason: UnsplitReason::NamesNoPlacedModule,
                        });
                    }
                    Some(found_placement) => {
                        // The item's lines with the absolute path rewritten first.
                        let mut rewritten: Vec<String> = Vec::new();
                        for line in &use_item.lines {
                            rewritten.push(absolute_use_rewritten(
                                line,
                                folder_path,
                                placements,
                            ));
                        }
                        let renamed: Vec<String> = use_renamed(
                            &rewritten,
                            &named,
                            &found_placement.target_module,
                        );
                        let mut lines: Vec<String> = use_item.block.clone();
                        lines.extend(renamed);
                        uses.push(CarriedUse {
                            target_folder: found_placement.target_folder.clone(),
                            order: at,
                            lines,
                            reexported_names: reexported_names_of(
                                &use_item.lines,
                                &use_item.module,
                            ),
                        });
                    }
                }
            }
        }
    }
    return CarriedItems {
        mods,
        uses,
        findings,
    };
}
