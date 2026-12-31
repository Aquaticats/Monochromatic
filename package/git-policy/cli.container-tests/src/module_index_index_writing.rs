//! What:
//!  Each target folder's new index,
//!  built from the lines the reading carried and the sentence the caller handed,
//!  and every target folder the writing reports.
//! Why:
//!  Every new index opens with the caller's own sentence or the marker,
//!  carries only its folder's entries and items,
//!  and ends with the old top doc's fence renamed for its target folder.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-writing-each-index.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { writeEachIndex } from './native-one-index-per-target-folder-writing-each-index.ts';
//! ```

/// Import the line splitter used to count the new index's lines.
use crate::module_index_old_index_reading::lines_of;
/// Import the marker lines of every index.
use crate::module_index_parts::MARKER_LINES;
/// Import the parsed-index and reported-folder records.
use crate::module_index_parts::{
    ParsedOldIndex,
    ReportedBecause,
    ReportedTargetFolder,
    TargetFolderIndex,
};
/// Import the carried entries,
/// items,
/// mods and uses.
use crate::module_index_reading_parts::{
    CarriedEntry,
    CarriedMod,
    CarriedUse,
    WrittenIndexes,
};
/// Import the fence renamer.
use crate::module_index_renaming::fence_for;
/// Import the UTF-16 comparator matching JavaScript's default folder sort.
use monochromatic_javascript_text::javascript_order as compare_utf16;
/// Import ordered maps for the caller's preambles.
use std::collections::BTreeMap;

/// The one `//!` line that separates a top doc's paragraphs.
const DOC_BLANK_LINE: &str = "//!";
/// The one empty line that separates a top doc from the body below it.
const BLANK_LINE: &str = "";
/// The one character that ends every index's last line.
const LINE_END: char = '\n';

/// Each carried item's group of lines,
/// with one blank line between any two groups.
fn apart(groups: &[Vec<String>]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for group in groups {
        if !lines.is_empty() {
            lines.push(String::from(BLANK_LINE));
        }
        lines.extend(group.iter().cloned());
    }
    return lines;
}

/// One target folder's new index.
fn index_of(
    folder: &str,
    parsed: &ParsedOldIndex,
    target_folder: &str,
    preamble: &[String],
    mods: &[CarriedMod],
    uses: &[CarriedUse],
    entries: &[CarriedEntry],
) -> TargetFolderIndex {
    let mut here: Vec<&CarriedEntry> = Vec::new();
    for carried in entries {
        if carried.target_folder == target_folder {
            here.push(carried);
        }
    }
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
    let mut doc: Vec<String> = Vec::new();
    if !preamble.is_empty() {
        doc.extend(preamble.iter().cloned());
        doc.push(String::from(DOC_BLANK_LINE));
    }
    for marker_line in MARKER_LINES {
        doc.push(String::from(*marker_line));
    }
    if !here.is_empty() {
        doc.push(String::from(DOC_BLANK_LINE));
        for carried in &here {
            doc.extend(carried.lines.iter().cloned());
        }
    }
    let old_fence: &[String] = parsed.fence.as_slice();
    if !old_fence.is_empty() {
        let old_folder_name: &str = folder.rsplit('/').next().unwrap_or(folder);
        let fence: Vec<String> = fence_for(old_fence, old_folder_name, target_folder);
        doc.push(String::from(DOC_BLANK_LINE));
        doc.extend(fence);
    }
    let body: Vec<String> = apart(&items);
    let mut all_lines: Vec<String> = doc;
    all_lines.extend(body);
    let text: String = format!("{}{LINE_END}", all_lines.join("\n"));
    let text_lines: Vec<String> = lines_of(&text);
    let mut reexported_names: Vec<String> = Vec::new();
    for carried in uses {
        if carried.target_folder == target_folder {
            reexported_names.extend(carried.reexported_names.iter().cloned());
        }
    }
    return TargetFolderIndex {
        target_folder: String::from(target_folder),
        text,
        entries: here.len(),
        lines: text_lines.len(),
        reexported_names,
    };
}

/// Each target folder that receives a carried line,
/// in code unit order.
fn receiving_of(
    mods: &[CarriedMod],
    uses: &[CarriedUse],
    entries: &[CarriedEntry],
) -> Vec<String> {
    let mut folders: Vec<String> = Vec::new();
    for carried in mods {
        if !folders.contains(&carried.target_folder) {
            folders.push(carried.target_folder.clone());
        }
    }
    for carried in uses {
        if !folders.contains(&carried.target_folder) {
            folders.push(carried.target_folder.clone());
        }
    }
    for carried in entries {
        if !folders.contains(&carried.target_folder) {
            folders.push(carried.target_folder.clone());
        }
    }
    folders.sort_by(|left, right| return compare_utf16(left, right));
    return folders;
}

/// Every target folder the writing reports:
/// one the caller handed a sentence for and that receives nothing,
/// and one that receives material with no sentence handed for it.
fn reports_of(
    folder: &str,
    receiving: &[String],
    preambles: &BTreeMap<String, Vec<String>>,
) -> Vec<ReportedTargetFolder> {
    let mut mentioned: Vec<String> = Vec::new();
    for key in preambles.keys() {
        if !mentioned.contains(key) {
            mentioned.push(key.clone());
        }
    }
    for target in receiving {
        if !mentioned.contains(target) {
            mentioned.push(target.clone());
        }
    }
    mentioned.sort_by(|left, right| return compare_utf16(left, right));
    let mut reports: Vec<ReportedTargetFolder> = Vec::new();
    for target_folder in mentioned {
        let preamble: Vec<String> = preambles.get(&target_folder).cloned().unwrap_or_default();
        if !receiving.contains(&target_folder) {
            reports.push(ReportedTargetFolder {
                message: format!(
                    "The target folder '{}' of '{}' receives no declared module, so it gets no index",
                    target_folder, folder
                ),
                target_folder,
                because: ReportedBecause::ReceivesNoDeclaredModule,
            });
            continue;
        }
        if !preamble.is_empty() {
            continue;
        }
        reports.push(ReportedTargetFolder {
            message: format!(
                "The target folder '{}' of '{}' receives material and the caller handed it no sentence for its top doc, so its index opens with the marker",
                target_folder, folder
            ),
            target_folder,
            because: ReportedBecause::NoPreamble,
        });
    }
    return reports;
}

/// Each target folder's new index,
/// and every target folder this writing reports.
pub fn write_each_index(
    folder: &str,
    parsed: &ParsedOldIndex,
    mods: &[CarriedMod],
    uses: &[CarriedUse],
    entries: &[CarriedEntry],
    preambles: &BTreeMap<String, Vec<String>>,
) -> WrittenIndexes {
    let receiving: Vec<String> = receiving_of(mods, uses, entries);
    let mut indexes: Vec<TargetFolderIndex> = Vec::new();
    for target_folder in &receiving {
        let preamble: &[String] = match preambles.get(target_folder) {
            Some(found) => found.as_slice(),
            None => &[],
        };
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
    let reported_target_folders: Vec<ReportedTargetFolder> =
        reports_of(folder, &receiving, preambles);
    return WrittenIndexes {
        indexes,
        reported_target_folders,
    };
}
