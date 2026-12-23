//! What:
//!  Building one new index per target folder from carried lines and folder sentences.
//! Why:
//!  Each target index opens with its folder sentence,
//!  the linter marker,
//!  its entries and the old fence,
//!  and its body holds this folder's `mod` lines and `use` items in old order.
//!  A target folder with no sentence or no carried line is reported rather than invented.
//!  Captured from `native-one-index-per-target-folder-writing-each-index.ts`
//!  and `native-one-index-per-target-folder.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { oneIndexPerTargetFolder } from './native-one-index-per-target-folder.ts';
//! ```

/// Import the old-index records and answer shapes.
use crate::source_placement_old_index_parts::{
    CarriedEntry,
    CarriedMod,
    CarriedUse,
    DeclaredModulePlacement,
    MARKER_LINES,
    OneIndexPerTargetFolderAnswer,
    ParsedOldIndex,
    ReportedTargetFolder,
    TargetFolderIndex,
};
/// Import the body and list carriers.
///
/// `carried_items_of` splits the index's body into carried `mod` and `use` lines,
/// `module_of_file_of` maps each listed file to the module declaring it,
/// and `carried_entries_of` moves each list entry to its module's target folder.
use crate::source_placement_old_index_carrying_body::carried_items_of;
/// Import the carrier that moves each list entry to its target folder.
///
/// What:
///     `carried_entries_of` renames every file-list entry of the old index
///     and `module_of_file_of` says which `mod` line declares each file;
///     their sibling a lookup by file name alone would miss a `#[path]` module.
/// Why:
///     an entry must name the file its module takes in the new folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { carriedEntriesOf, moduleOfFileOf } from './native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts';
/// ```
use crate::source_placement_old_index_carrying_list::{
    carried_entries_of,
    module_of_file_of,
};
/// Import the findings sentence writer.
///
/// `findings_of` turns each refused line into its one-sentence `UnsplitLine` naming the folder,
/// line and reason.
use crate::source_placement_old_index_findings::findings_of;
/// Import the parse reader.
///
/// `parse_old_index` reads one old index's text into its paragraph,
/// list,
/// fence and body items,
/// which the writer rebuilds each new index from.
use crate::source_placement_old_index_parse::parse_old_index;
/// Import the helper that rewrites the fence's folder name.
///
/// What:
///     `fence_for` replaces the old folder name in the copied pseudocode fence with the target folder's name;
///     its sibling copying the fence unchanged would name a folder the file left.
/// Why:
///     each new index keeps the old pseudocode fence and names its own folder there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fenceFor } from './native-one-index-per-target-folder-renaming.ts';
/// ```
use crate::source_placement_old_index_renaming::fence_for;
/// Import the line splitter without a trailing empty line.
use crate::source_placement_text_lines::lines_without_trailing_empty;
/// Import sorted maps and sets for deterministic folder order.
use std::collections::BTreeMap;
/// Import the sorted set that deduplicates the target folders.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings kept in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     the report iterates every target folder in a fixed order,
///     once each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mentioned = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The one line separating top-doc paragraphs.
const DOC_BLANK_LINE: &str = "//!";
/// The one empty line separating a top doc from the body.
const BLANK_LINE: &str = "";

/// Each carried line's group with one blank line between groups.
fn apart(groups: &[Vec<String>]) -> Vec<String> {
    // The lines written so far.
    let mut lines: Vec<String> = Vec::new();
    for group in groups {
        if !lines.is_empty() {
            lines.push(BLANK_LINE.to_string());
        }
        for line in group {
            lines.push(line.clone());
        }
    }
    return lines;
}

/// One target folder's new index,
/// its counts and re-exported names.
fn index_of(
    folder: &str,
    parsed: &ParsedOldIndex,
    target_folder: &str,
    preamble: &[String],
    mods: &[CarriedMod],
    uses: &[CarriedUse],
    entries: &[CarriedEntry],
) -> TargetFolderIndex {
    // The carried list entries of this target folder.
    let here: Vec<&CarriedEntry> = entries
        .iter()
        .filter(|carried| return carried.target_folder == target_folder)
        .collect();
    // Every carried body item of this target folder, mods before uses as TS builds them.
    let mut items: Vec<Vec<String>> = Vec::new();
    for carried in mods {
        if carried.target_folder == target_folder {
            items.push(carried.lines.clone());
        }
    }
    for carried in uses {
        if carried.target_folder == target_folder {
            items.push(carried.lines.clone());
        }
    }
    // The lines this index's top doc holds.
    let mut doc: Vec<String> = Vec::new();
    if !preamble.is_empty() {
        for line in preamble {
            doc.push(line.clone());
        }
        doc.push(DOC_BLANK_LINE.to_string());
    }
    for line in MARKER_LINES {
        doc.push(line.to_string());
    }
    if !here.is_empty() {
        doc.push(DOC_BLANK_LINE.to_string());
        for carried in &here {
            for line in &carried.lines {
                doc.push(line.clone());
            }
        }
    }
    if !parsed.fence.is_empty() {
        // The old folder's own name, which the fence's contract spells.
        let old_folder_name: &str = match folder.rfind('/') {
            Some(at) => &folder[at + 1..],
            None => folder,
        };
        let fence: Vec<String> = fence_for(&parsed.fence, old_folder_name, target_folder);
        doc.push(DOC_BLANK_LINE.to_string());
        for line in fence {
            doc.push(line);
        }
    }
    // The lines the index's body holds.
    let body: Vec<String> = apart(&items);
    // The index's whole text.
    let mut all: Vec<String> = doc;
    all.extend(body);
    let text: String = format!("{}\n", all.join("\n"));
    // How many lines the text holds without its trailing empty split segment.
    let text_lines: usize = lines_without_trailing_empty(&text).len();
    // The names this index's use items re-export.
    let mut reexported_names: Vec<String> = Vec::new();
    for carried in uses {
        if carried.target_folder == target_folder {
            for name in &carried.reexported_names {
                reexported_names.push(name.clone());
            }
        }
    }
    return TargetFolderIndex {
        target_folder: target_folder.to_string(),
        text,
        entries: here.len(),
        lines: text_lines,
        reexported_names,
    };
}

/// Each target folder that receives a carried line,
/// sorted.
fn receiving_of(
    mods: &[CarriedMod],
    uses: &[CarriedUse],
    entries: &[CarriedEntry],
) -> Vec<String> {
    // The target folders receiving material.
    let mut receiving: BTreeSet<String> = BTreeSet::new();
    for carried in mods {
        receiving.insert(carried.target_folder.clone());
    }
    for carried in uses {
        receiving.insert(carried.target_folder.clone());
    }
    for carried in entries {
        receiving.insert(carried.target_folder.clone());
    }
    return receiving.into_iter().collect();
}

/// Every target folder the writing reports,
/// sorted by target folder.
fn reports_of(
    folder: &str,
    receiving: &[String],
    preambles: &BTreeMap<String, Vec<String>>,
) -> Vec<ReportedTargetFolder> {
    // Every target folder the caller named or that receives material.
    let mut mentioned: BTreeSet<String> = BTreeSet::new();
    for key in preambles.keys() {
        mentioned.insert(key.clone());
    }
    for name in receiving {
        mentioned.insert(name.clone());
    }
    // The reports written so far.
    let mut reports: Vec<ReportedTargetFolder> = Vec::new();
    for target_folder in mentioned {
        // The sentence the caller handed for this target folder.
        let preamble: &[String] = preambles
            .get(&target_folder)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if !receiving.contains(&target_folder) {
            reports.push(ReportedTargetFolder {
                message: format!(
                    "The target folder '{target_folder}' of '{folder}' receives no declared module, so it gets no index"
                ),
                target_folder,
                because: "receives no declared module".to_string(),
            });
            continue;
        }
        if !preamble.is_empty() {
            continue;
        }
        reports.push(ReportedTargetFolder {
            message: format!(
                "The target folder '{target_folder}' of '{folder}' receives material and the caller handed it no sentence for its top doc, so its index opens with the marker"
            ),
            target_folder,
            because: "no preamble".to_string(),
        });
    }
    return reports;
}

/// One target folder's new index and every target folder reported.
pub struct WrittenIndexes {
    /// One index for each target folder receiving material.
    pub indexes: Vec<TargetFolderIndex>,
    /// Every target folder the writing reports.
    pub reported_target_folders: Vec<ReportedTargetFolder>,
}

/// Write one index for each target folder that receives material,
/// and report the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeEachIndex({ folder, parsed, mods, uses, entries, preambles }: ...): WrittenIndexes
/// ```
pub fn write_each_index(
    folder: &str,
    parsed: &ParsedOldIndex,
    mods: &[CarriedMod],
    uses: &[CarriedUse],
    entries: &[CarriedEntry],
    preambles: &BTreeMap<String, Vec<String>>,
) -> WrittenIndexes {
    // The target folders that receive material.
    let receiving: Vec<String> = receiving_of(mods, uses, entries);
    // One index for each receiving target folder.
    let mut indexes: Vec<TargetFolderIndex> = Vec::new();
    for target_folder in &receiving {
        let preamble: &[String] = preambles
            .get(target_folder)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        indexes.push(index_of(
            folder,
            parsed,
            target_folder,
            preamble,
            mods,
            uses,
            entries,
        ));
    }
    return WrittenIndexes {
        indexes,
        reported_target_folders: reports_of(folder, &receiving, preambles),
    };
}

/// Split one old index across its target folders and answer one index for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneIndexPerTargetFolder({ text, folder, placements, preambles }: ...): OneIndexPerTargetFolderAnswer
/// ```
pub fn one_index_per_target_folder(
    text: &str,
    folder: &str,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
    preambles: &BTreeMap<String, Vec<String>>,
) -> OneIndexPerTargetFolderAnswer {
    // The old index read into the parts a new index is built from.
    let parsed: ParsedOldIndex = parse_old_index(text);
    // Every target folder the move writes, sorted once.
    let mut every_target_set: BTreeSet<String> = BTreeSet::new();
    for placement in placements.values() {
        every_target_set.insert(placement.target_folder.clone());
    }
    let every_target_folder: Vec<String> = every_target_set.into_iter().collect();
    // The old folder as a crate path spells its segments.
    let folder_path: String = folder.split('/').collect::<Vec<&str>>().join("::");
    // Each carried mod line and use item, and the findings they give.
    let items = carried_items_of(
        &parsed,
        placements,
        &every_target_folder,
        &folder_path,
    );
    // The module each file of the index is declared by.
    let module_of_file: BTreeMap<String, String> = module_of_file_of(&parsed);
    // Each carried list entry, and the findings it gives.
    let entries = carried_entries_of(&parsed, placements, &module_of_file);
    // Each target folder's index and every reported folder.
    let written = write_each_index(
        folder,
        &parsed,
        &items.mods,
        &items.uses,
        &entries.carried,
        preambles,
    );
    // Every refused line of the body, the list and the parse.
    let mut all_findings = items.findings;
    all_findings.extend(entries.findings);
    all_findings.extend(parsed.findings.clone());
    return OneIndexPerTargetFolderAnswer {
        indexes: written.indexes,
        unsplit: findings_of(&all_findings, folder),
        reported_target_folders: written.reported_target_folders,
        old_paragraph: parsed.paragraph.join("\n"),
        old_note_after_the_list: parsed.note_after_the_list.join("\n"),
    };
}
