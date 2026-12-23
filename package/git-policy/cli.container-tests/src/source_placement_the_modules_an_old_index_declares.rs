//! What:
//!  What each line of an old index declares,
//!  the lines a new index carries and preambles.
//! Why:
//!  A `mod` line is looked up by its declared name,
//!  a `use` item by its first module,
//!  and a list entry by the module its file is declared by.
//!  An index whose every line declares a child folder that already has its own target is retired.
//!  Captured from `native-source-folder-placement-the-modules-an-old-index-declares.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { carriedLinesOf, declaredModulesOf, indexCarriesNothingButChildFolders, preamblesOf } from './native-source-folder-placement-the-modules-an-old-index-declares.ts';
//! ```

/// Import placement records and the group record.
use crate::source_placement::{
    FilePlacement,
    PlacementData,
    SourceFile,
};
/// Import the group record naming each target folder's shelf.
///
/// What:
///     `TheGroupOfEachTargetFolder` is the group file as the placement cycle reads it;
///     its sibling the raw group text would make every reader parse the shelves again.
/// Why:
///     a target folder's opening sentence is looked up in the group record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheGroupOfEachTargetFolder } from './source-placement-group-record.ts';
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import the directory helper,
/// source folder targets and old-index readers.
use crate::source_placement_reading_where_a_file_stands::{
    dirname_of,
    source_folder_targets_of,
};
/// Import the carrier that splits an old index's body into its items.
///
/// What:
///     `carried_items_of` carries every `mod` line and `use` item of an old index to its target folder or refuses it;
///     its sibling a loop here would repeat the carrying rules a second time.
/// Why:
///     an index that stops carrying its lines needs the carried lines to write its new indexes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { carriedItemsOf } from './native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts';
/// ```
use crate::source_placement_old_index_carrying_body::carried_items_of;
/// Import the carrier of the old index's file list.
///
/// What:
///     `carried_entries_of` moves each file-list entry to its module's target folder,
///     and `module_of_file_of` maps each listed file to the module declaring it;
///     their sibling a lookup by file name alone would miss a `#[path]` module.
/// Why:
///     the carried lines of a new index include the entries its list named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { carriedEntriesOf, moduleOfFileOf } from './native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts';
/// ```
use crate::source_placement_old_index_carrying_list::{
    carried_entries_of,
    module_of_file_of,
};
/// Import the reader of one line's `#[path]` value.
///
/// What:
///     `path_value_in` returns the `#[path]` value a line names,
///     or empty when the line carries none;
///     its sibling a hand split on `"` would miss the attribute opening.
/// Why:
///     a `mod` line with a `#[path]` attribute declares a file of the name that attribute gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathValueIn } from './native-one-index-per-target-folder-reading-the-lines.ts';
/// ```
use crate::source_placement_old_index_lines::path_value_in;
/// Import the reader that splits one index text into its parts.
///
/// What:
///     `parse_old_index` returns the paragraph,
///     list,
///     fence and body items of one old index;
///     its sibling a line-by-line scan here would read the same shape again.
/// Why:
///     the declared modules and carried lines are read from the parsed index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseOldIndex } from './native-one-index-per-target-folder-parsing-the-old-index.ts';
/// ```
use crate::source_placement_old_index_parse::parse_old_index;
/// Import the old-index record shapes the reading answers in.
///
/// `DeclaredModulePlacement` is where a module's file goes after the move,
/// `OldItem` is one body item of an old index,
/// and `OldModItem` is one `mod` line with its comment block.
use crate::source_placement_old_index_parts::{
    DeclaredModulePlacement,
    OldItem,
    OldModItem,
};
/// Import the test of whether a module name is its folder's index.
///
/// What:
///     `is_index` answers whether a module name is exactly `mod`,
///     the Rust name for a folder's index file;
///     its sibling a path ending check would also match a child folder's `mod`.
/// Why:
///     the folder's own index file is skipped when the modules a folder declares are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isIndex } from './native-source-placement-the-names-of-a-file.ts';
/// ```
use crate::source_placement_the_names_of_a_file::is_index;
/// Import sorted maps for placements and module lookups.
use std::collections::BTreeMap;

/// The placement of every module one old index looks up,
/// keyed by its declared name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaredModulesOf({ file, placements, data }: ...): Map<string, DeclaredModulePlacement>
/// ```
pub fn declared_modules_of(
    file: &SourceFile,
    placements: &[FilePlacement],
    data: &PlacementData,
) -> BTreeMap<String, DeclaredModulePlacement> {
    // The placement of each module of the folder by module name.
    let mut by_module: BTreeMap<String, &FilePlacement> = BTreeMap::new();
    for placement in placements {
        by_module.insert(placement.module.clone(), placement);
    }
    // The placement of each name the old index looks up.
    let mut declared: BTreeMap<String, DeclaredModulePlacement> = BTreeMap::new();
    for (module, placement) in &by_module {
        if is_index(module) {
            continue;
        }
        declared.insert(
            module.clone(),
            DeclaredModulePlacement {
                target_folder: placement.target_folder.clone(),
                target_module: placement.target_module.clone(),
                module_path: Some(placement.module_path.clone()),
                a_folder_of_its_own: false,
            },
        );
    }
    // The folder the old index stands in.
    let index_folder: String = dirname_of(&file.path);
    // The parsed old index, whose mod lines drive the folder and path lookups.
    let parsed = parse_old_index(&file.text);
    for item in &parsed.items {
        let module_item: &OldModItem = match item {
            OldItem::Mod(found) => found,
            OldItem::Use(_) => continue,
        };
        // The prefix every path beside the index carries.
        let beside: String = if index_folder == "." {
            String::new()
        } else {
            format!("{index_folder}/")
        };
        // The first placed file standing below a folder of the line's own name.
        let mut folder_file: Option<&FilePlacement> = None;
        for placement in placements {
            let prefix: String = format!("{}{}/", beside, module_item.name);
            if placement.source.starts_with(&prefix) {
                folder_file = Some(placement);
                break;
            }
        }
        if let Some(found) = folder_file {
            declared.insert(
                module_item.name.clone(),
                DeclaredModulePlacement {
                    target_folder: found.target_folder.clone(),
                    target_module: module_item.name.clone(),
                    module_path: Some(found.module_path.clone()),
                    a_folder_of_its_own: true,
                },
            );
            continue;
        }
        // The file the declaration's `#[path]` attribute names.
        let mut named: String = String::new();
        for line in &module_item.block {
            let value: String = path_value_in(line);
            if !value.is_empty() {
                named = value;
                break;
            }
        }
        if named.is_empty() {
            // Whether any placed file stands where the declaration names one.
            let mut stands_here: bool = false;
            for placement in placements {
                if placement.source == format!("{beside}{}.rs", module_item.name)
                    || placement
                        .source
                        .starts_with(&format!("{beside}{}/", module_item.name))
                {
                    stands_here = true;
                    break;
                }
            }
            // Whether the data gives the named folder a target of its own.
            let one_of_its_own: bool = !source_folder_targets_of(
                data,
                &format!("{beside}{}", module_item.name),
            )
            .is_empty();
            if !stands_here && one_of_its_own {
                declared.insert(
                    module_item.name.clone(),
                    DeclaredModulePlacement {
                        target_folder: module_item.name.clone(),
                        target_module: module_item.name.clone(),
                        module_path: None,
                        a_folder_of_its_own: true,
                    },
                );
            }
            continue;
        }
        // The module name the path's file name gives.
        let module: String = named
            .strip_suffix(".rs")
            .unwrap_or(named.as_str())
            .to_string();
        if let Some(placement) = by_module.get(&module) {
            declared.insert(
                module_item.name.clone(),
                DeclaredModulePlacement {
                    target_folder: placement.target_folder.clone(),
                    target_module: placement.target_module.clone(),
                    module_path: Some(placement.module_path.clone()),
                    a_folder_of_its_own: false,
                },
            );
        }
    }
    return declared;
}

/// The child folders one old index declares and nothing else,
/// if it is to retire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexCarriesNothingButChildFolders({ data, file, placements }: ...): string[] | NOT_AN_INDEX_TO_RETIRE
/// ```
pub fn index_carries_nothing_but_child_folders(
    data: &PlacementData,
    file: &SourceFile,
    placements: &[FilePlacement],
) -> Option<Vec<String>> {
    // The old index read into items and list.
    let parsed = parse_old_index(&file.text);
    // The mod lines it declares.
    let mut mods: Vec<&OldModItem> = Vec::new();
    for item in &parsed.items {
        if let OldItem::Mod(found) = item {
            mods.push(found);
        }
    }
    if mods.is_empty() {
        return None;
    }
    // The placement of every name the index looks up.
    let declared: BTreeMap<String, DeclaredModulePlacement> =
        declared_modules_of(file, placements, data);
    // Whether every mod line declares a child folder with its own target.
    for item in &mods {
        let is_a_child_folder: bool = declared
            .get(&item.name)
            .map(|entry| return entry.a_folder_of_its_own)
            .unwrap_or(false);
        if !is_a_child_folder {
            return None;
        }
    }
    // The carried items and entries the index would hold.
    let items = carried_items_of(&parsed, &declared, &[], "");
    let entries = carried_entries_of(&parsed, &declared, &module_of_file_of(&parsed));
    if !parsed.findings.is_empty()
        || !items.findings.is_empty()
        || !entries.findings.is_empty()
        || !items.mods.is_empty()
        || !items.uses.is_empty()
        || !entries.carried.is_empty()
    {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for item in mods {
        names.push(item.name.clone());
    }
    return Some(names);
}

/// Each target folder's opening sentence line,
/// keyed by the folder's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preamblesOf({ placements, group }: ...): Map<string, string[]>
/// ```
pub fn preambles_of(
    placements: &[FilePlacement],
    group: &TheGroupOfEachTargetFolder,
) -> BTreeMap<String, Vec<String>> {
    // The first line of each target folder's index.
    let mut preambles: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for placement in placements {
        if preambles.contains_key(&placement.target_folder) {
            continue;
        }
        // The sentence the target folder's row gives.
        let sentence: Option<String> = group
            .rows
            .get(&format!(
                "{}/{}",
                placement.crate_name, placement.target_folder
            ))
            .and_then(|row| return row.what_it_holds.clone());
        match sentence {
            Some(text) => {
                preambles.insert(
                    placement.target_folder.clone(),
                    vec![format!("//! {text}")],
                );
            }
            None => {
                preambles.insert(placement.target_folder.clone(), Vec::new());
            }
        }
    }
    return preambles;
}

/// The `mod` lines and `use` items of one new index's text,
/// without its top doc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function carriedLinesOf({ text }: { text: string }): string[]
/// ```
pub fn carried_lines_of(text: &str) -> Vec<String> {
    // The body's lines in the order the text writes them.
    let mut carried: Vec<String> = Vec::new();
    // Whether the walk has left the top doc.
    let mut in_the_body: bool = false;
    for line in text.split('\n') {
        if !in_the_body && line.starts_with("//!") {
            continue;
        }
        in_the_body = true;
        carried.push(line.to_string());
    }
    while carried.last().map(String::as_str) == Some("") {
        carried.pop();
    }
    return carried;
}
