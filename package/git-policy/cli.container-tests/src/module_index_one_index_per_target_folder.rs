//! What:
//!  One old index read as one index for each target folder that receives a module of it,
//!  and every line it cannot split.
//! Why:
//!  Each target folder of a moved source folder owes its own index holding only its lines,
//!  while every refused item keeps its line number,
//!  whole text and reason so no line is lost.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { oneIndexPerTargetFolder } from './native-one-index-per-target-folder.ts';
//! ```

/// Import the carried body reader.
use crate::module_index_carried_items::carried_items_of;
/// Import the carried list reader and its module-of-file map.
use crate::module_index_entry_carrying::{
    carried_entries_of,
    module_of_file_of,
};
/// Import the target-folder index writer.
use crate::module_index_index_writing::write_each_index;
/// Import the parsed index reader.
use crate::module_index_old_index_reading::parse_old_index;
/// Import the finding,
/// parsed-index and answer records.
use crate::module_index_parts::{
    LineFinding,
    ParsedOldIndex,
};
/// Import the refusal sentence builder.
use crate::module_index_refusal_sentences::findings_of;
/// Import ordered maps for placements.
use std::collections::BTreeMap;

/// The public split answer and record types re-exported from the parts module.
pub use crate::module_index_parts::{
    DeclaredModulePlacement,
    OneIndexPerTargetFolderAnswer,
    OneIndexPerTargetFolderOptions,
    ReportedTargetFolder,
    TargetFolderIndex,
    UnsplitLine,
    UnsplitReason,
};

/// Splits one old index across its target folders and answers one index for each.
pub fn one_index_per_target_folder(
    options: &OneIndexPerTargetFolderOptions<'_>
) -> OneIndexPerTargetFolderAnswer {
    let parsed: ParsedOldIndex = parse_old_index(options.text);
    let mut every_target_folder: Vec<String> = Vec::new();
    for placement in options.placements.values() {
        if !every_target_folder.contains(&placement.target_folder) {
            every_target_folder.push(placement.target_folder.clone());
        }
    }
    let folder_segments: Vec<&str> = options.folder.split('/').collect();
    let folder_path: String = folder_segments.join("::");
    let items = carried_items_of(
        &parsed,
        options.placements,
        &every_target_folder,
        &folder_path,
    );
    let module_of_file: BTreeMap<String, String> = module_of_file_of(&parsed);
    let entries = carried_entries_of(&parsed, options.placements, &module_of_file);
    let written = write_each_index(
        options.folder,
        &parsed,
        &items.mods,
        &items.uses,
        &entries.carried,
        options.preambles,
    );
    let mut all_findings: Vec<LineFinding> = Vec::new();
    all_findings.extend(items.findings.iter().cloned());
    all_findings.extend(entries.findings.iter().cloned());
    all_findings.extend(parsed.findings.iter().cloned());
    let unsplit: Vec<UnsplitLine> = findings_of(&all_findings, options.folder);
    return OneIndexPerTargetFolderAnswer {
        indexes: written.indexes,
        unsplit,
        reported_target_folders: written.reported_target_folders,
        old_paragraph: parsed.paragraph.join("\n"),
        old_note_after_the_list: parsed.note_after_the_list.join("\n"),
    };
}

/// Marker constant contract test matching its captured TypeScript test.
#[cfg(test)]
#[path = "module_index_marker_constant_tests.rs"]
mod marker_constant_tests;
/// Captured corpus comparison tests.
#[cfg(test)]
#[path = "module_index_reference_corpus_tests.rs"]
mod reference_corpus_tests;
/// Captured corpus helper-operation comparison dispatch.
#[cfg(test)]
#[path = "module_index_reference_helper_cases.rs"]
mod reference_helper_cases;
/// Rejection contract tests matching the captured TypeScript test names.
#[cfg(test)]
#[path = "module_index_refusal_contract_tests.rs"]
mod refusal_contract_tests;
/// Retired top-doc contract test matching its captured TypeScript test.
#[cfg(test)]
#[path = "module_index_retired_top_doc_tests.rs"]
mod retired_top_doc_tests;
/// Split contract tests matching the captured TypeScript test names.
#[cfg(test)]
#[path = "module_index_split_contract_tests.rs"]
mod split_contract_tests;
/// Tests for the reference corpus and the captured TypeScript behaviors.
#[cfg(test)]
#[path = "module_index_test_cases.rs"]
mod test_cases;
