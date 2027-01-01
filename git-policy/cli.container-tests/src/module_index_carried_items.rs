//! What:
//!  One old index's body,
//!  each `mod` line and `use` item carried to the target folder the placement gives it.
//! Why:
//!  The splitter needs every carried item renamed and re-exported per target folder,
//!  and every unplaceable line kept as a finding.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { carriedItemsOf } from './native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts';
//! ```

/// Import the helper functions that read paths and rewrite absolute use lines.
use crate::module_index_item_carrying::{
    absolute_use_rewritten,
    after_use_item_opening,
    path_of_block,
    placed_module_of,
};
/// Import the placement record.
use crate::module_index_parts::DeclaredModulePlacement;
/// Import the finding,
/// old-item and parsed-index records.
use crate::module_index_parts::{
    LineFinding,
    OldItem,
    ParsedOldIndex,
    UnsplitReason,
};
/// Import the carried item records and their answer.
use crate::module_index_reading_parts::{
    CarriedItemsAnswer,
    CarriedMod,
    CarriedUse,
};
/// Import the re-export name reader.
use crate::module_index_reexports::reexported_names_of;
/// Import the renaming helpers for declarations,
/// paths and use items.
use crate::module_index_renaming::{
    declaration_renamed,
    path_renamed,
    use_renamed,
};
/// Import ordered maps for placements.
use std::collections::BTreeMap;

/// One old index's `mod` lines and `use` items,
/// each carried to its target folder or refused by name.
pub fn carried_items_of(
    parsed: &ParsedOldIndex,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
    every_target_folder: &[String],
    folder_path: &str,
) -> CarriedItemsAnswer {
    let mut mods: Vec<CarriedMod> = Vec::new();
    let mut uses: Vec<CarriedUse> = Vec::new();
    let mut findings: Vec<LineFinding> = Vec::new();
    for (at, item) in parsed.items.iter().enumerate() {
        match item {
            OldItem::Mod {
                line,
                declaration,
                block,
                name,
            } => {
                let placement: &DeclaredModulePlacement = match placements.get(name) {
                    Some(found) => found,
                    None => {
                        findings.push(LineFinding {
                            line: *line,
                            text: declaration.clone(),
                            block: block.clone(),
                            reason: UnsplitReason::NamesNoPlacedModule,
                        });
                        continue;
                    }
                };
                if placement.a_folder_of_its_own {
                    continue;
                }
                let path: String = path_of_block(block);
                let target_module: String = if path.is_empty() {
                    placement.target_module.clone()
                } else {
                    name.clone()
                };
                let mut block_lines: Vec<String> = Vec::new();
                for block_line in block {
                    if path.is_empty() {
                        block_lines.push(block_line.clone());
                    } else {
                        block_lines.push(path_renamed(block_line, &placement.target_module));
                    }
                }
                block_lines.push(declaration_renamed(declaration, name, &target_module));
                mods.push(CarriedMod {
                    target_folder: placement.target_folder.clone(),
                    order: at,
                    lines: block_lines,
                });
            }
            OldItem::Use {
                line,
                block,
                lines: item_lines,
                module,
            } => {
                let walked: Option<String> = placed_module_of(item_lines, placements);
                let walked_or_own: String = match walked {
                    Some(found) => found,
                    None => module.clone(),
                };
                let named: String = if placements.contains_key(module) {
                    module.clone()
                } else {
                    walked_or_own
                };
                let placement: Option<&DeclaredModulePlacement> = placements.get(&named);
                let item_text: String = item_lines.join("\n");
                let placement_found: &DeclaredModulePlacement = match placement {
                    Some(found) => found,
                    None => {
                        let stripped: String = after_use_item_opening(&item_text);
                        let is_absolute: bool = stripped.starts_with("crate::");
                        if is_absolute && !every_target_folder.is_empty() {
                            let mut absolute: Vec<String> = Vec::new();
                            for item_line in item_lines {
                                absolute.push(absolute_use_rewritten(
                                    item_line,
                                    folder_path,
                                    placements,
                                ));
                            }
                            for every in every_target_folder {
                                let mut lines_for_folder: Vec<String> = block.clone();
                                lines_for_folder.extend(absolute.iter().cloned());
                                uses.push(CarriedUse {
                                    target_folder: every.clone(),
                                    order: at,
                                    lines: lines_for_folder,
                                    reexported_names: Vec::new(),
                                });
                            }
                            continue;
                        }
                        findings.push(LineFinding {
                            line: *line,
                            text: item_text,
                            block: block.clone(),
                            reason: UnsplitReason::NamesNoPlacedModule,
                        });
                        continue;
                    }
                };
                let mut rewritten: Vec<String> = Vec::new();
                for item_line in item_lines {
                    rewritten.push(absolute_use_rewritten(item_line, folder_path, placements));
                }
                let renamed: Vec<String> =
                    use_renamed(&rewritten, &named, &placement_found.target_module);
                let names: Vec<String> = reexported_names_of(item_lines, module);
                let mut lines_for_folder: Vec<String> = block.clone();
                lines_for_folder.extend(renamed);
                uses.push(CarriedUse {
                    target_folder: placement_found.target_folder.clone(),
                    order: at,
                    lines: lines_for_folder,
                    reexported_names: names,
                });
            }
        }
    }
    return CarriedItemsAnswer {
        mods,
        uses,
        findings,
    };
}
