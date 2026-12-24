//! What:
//!  Converts records between the sibling move families the composition layer joins.
//! Why:
//!  Placement,
//!  path,
//!  visibility,
//!  allow-list,
//!  index and model modules each keep their own narrow record types,
//!  so one typed conversion file keeps the glue readable.

/// Import ordered collections for allow-list inputs.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import allow-list record types.
use crate::source_move_allow_model::{
    AllowFilePlacement,
    AllowListReport as AllowListReportRecord,
    AllowSplitIndex,
    PlannedAllowList,
};
/// Import the index record family.
use crate::source_move_index_types::{
    IndexReport as IndexIndexReport,
    LeavingFiles as IndexLeavingFiles,
    PathRewrite as IndexPathRewrite,
    PlannedIndexes,
    TargetBlock as IndexTargetBlock,
    TargetBlockFile as IndexTargetBlockFile,
};
/// Import the files-leaving answer record.
use crate::source_move_model_files_a_folder_keeps::TheFilesLeaving;
/// Import the model record and report families.
use crate::source_move_model_records::{
    AllowListPlan,
    CarriedFolder,
    MadeLink,
    MovedPath,
    OldTopDocsPage,
    PathRewrite,
    TargetBlock,
    WritePlanItemList,
};
/// What:
///  The report records this module converts:
///  an added allow-list line,
///  a renamed allow-list line,
///  the allow-list report,
///  the index report,
///  a rewritten file,
///  a widened item and a widened field.
///  Their sibling the model's move report holds them together with the rest of one move.
/// Why:
///  a composition report assembles those records from the index and allow-list families.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report: IndexReport = indexReportOf({ ... });
/// ```
use crate::source_move_model_report_records::{
    AddedAllowLine,
    AllowListRenamedLine,
    AllowListReport,
    IndexReport,
    RewrittenFile,
    Widened,
    WidenedField,
};
/// Import the path record family.
use crate::source_move_path_types::{
    CarriedFolder as PathCarriedFolder,
    PathRewrite as PathPathRewrite,
    RewrittenFile as PathRewrittenFile,
    Widened as PathWidened,
    WidenedField as PathWidenedField,
};
/// Import the visibility record family.
use crate::source_move_visibility_types::{
    MadeLink as VisibilityMadeLink,
    VisibilityPlacement,
    WidenedField as VisibilityWidenedField,
    WidenedItem,
};
/// Import the shared placement records.
use crate::source_placement::{
    FilePlacement,
    SplitIndexPlacement,
};
/// Import sorted maps for ordered text and folder maps.
use std::collections::BTreeMap;

/// Convert one placed file into the visibility placement record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { source, target, targetFolder, modulePath }
/// ```
pub fn visibility_placement(placement: &FilePlacement) -> VisibilityPlacement {
    return VisibilityPlacement {
        source: placement.source.clone(),
        target: placement.target.clone(),
        target_folder: placement.target_folder.clone(),
        module_path: placement.module_path.clone(),
    };
}

/// Convert every placed file into the visibility placement records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placements.map(visibilityPlacement);
/// ```
pub fn visibility_placements(placements: &[FilePlacement]) -> Vec<VisibilityPlacement> {
    return placements
        .iter()
        .map(|placement| return visibility_placement(placement))
        .collect();
}

/// Convert ordered text pairs into a sorted map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(pairs);
/// ```
pub fn text_map(pairs: &[(String, String)]) -> BTreeMap<String, String> {
    return pairs.iter().cloned().collect();
}

/// Convert ordered text pairs into an insertion-ordered allow-list map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(pairs);
/// ```
pub fn ordered_text_map(pairs: &[(String, String)]) -> OrderedStringMap<String> {
    // The ordered map built so far.
    let mut map: OrderedStringMap<String> = OrderedStringMap::new();
    for (key, value) in pairs {
        map.insert(key.clone(), value.clone());
    }
    return map;
}

/// Convert one leaving files record into the index planner record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { folder, folderName, sources, modules, theFolderGoes }
/// ```
pub fn index_leaving_files(leaving: &TheFilesLeaving) -> IndexLeavingFiles {
    return IndexLeavingFiles {
        folder: leaving.folder.clone(),
        folder_name: leaving.folder_name.clone(),
        sources: leaving.sources.clone(),
        modules: leaving.modules.clone(),
        the_folder_goes: leaving.the_folder_goes,
    };
}

/// Convert a path family rewrite into the shared model rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, to, aWholePath, aListOfEveryTargetFolder }
/// ```
pub fn model_rewrite_from_path(rewrite: PathPathRewrite) -> PathRewrite {
    return PathRewrite {
        from: rewrite.from,
        to: rewrite.to,
        a_whole_path: rewrite.a_whole_path,
        a_list_of_every_target_folder: rewrite.a_list_of_every_target_folder,
    };
}

/// Convert an index family rewrite into the shared model rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, to, aWholePath, aListOfEveryTargetFolder }
/// ```
pub fn model_rewrite_from_index(rewrite: IndexPathRewrite) -> PathRewrite {
    return PathRewrite {
        from: rewrite.from,
        to: rewrite.to,
        a_whole_path: rewrite.a_whole_path,
        a_list_of_every_target_folder: rewrite.a_list_of_every_target_folder,
    };
}

/// Convert a shared model rewrite into the path family rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, to, aWholePath, aListOfEveryTargetFolder }
/// ```
pub fn path_rewrite_from_model(rewrite: &PathRewrite) -> PathPathRewrite {
    return PathPathRewrite {
        from: rewrite.from.clone(),
        to: rewrite.to.clone(),
        a_whole_path: rewrite.a_whole_path,
        a_list_of_every_target_folder: rewrite.a_list_of_every_target_folder,
    };
}

/// Convert a shared model carried folder into the path family carried folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, pathUnderSrc, to, under }
/// ```
pub fn path_carried_from_model(folder: &CarriedFolder) -> PathCarriedFolder {
    return PathCarriedFolder {
        from: folder.from.clone(),
        path_under_src: folder.path_under_src.clone(),
        to: folder.to.clone(),
        under: folder.under.clone(),
    };
}

/// Convert a path family carried folder into the shared model carried folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, pathUnderSrc, to, under }
/// ```
pub fn model_carried_from_path(folder: PathCarriedFolder) -> CarriedFolder {
    return CarriedFolder {
        from: folder.from,
        path_under_src: folder.path_under_src,
        to: folder.to,
        under: folder.under,
    };
}

/// Convert a path family rewritten file into the shared report record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, lines }
/// ```
pub fn model_rewritten_from_path(file: PathRewrittenFile) -> RewrittenFile {
    return RewrittenFile {
        path: file.path,
        lines: file.lines,
    };
}

/// Convert a path family widened item into the shared report record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { file, line, item, usedBy, folder }
/// ```
pub fn model_widened_from_path(item: PathWidened) -> Widened {
    return Widened {
        file: item.file,
        line: item.line,
        item: item.item,
        used_by: item.used_by,
        folder: item.folder,
    };
}

/// Convert a path family widened field into the shared report record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { file, line, type }
/// ```
pub fn model_widened_field_from_path(field: PathWidenedField) -> WidenedField {
    return WidenedField {
        file: field.file,
        line: field.line,
        type_name: field.field_type,
    };
}

/// Convert a visibility widened item into the shared report record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { file, line, item, usedBy, folder }
/// ```
pub fn model_widened_from_visibility(item: WidenedItem) -> Widened {
    return Widened {
        file: item.file,
        line: item.line,
        item: item.item,
        used_by: item.used_by,
        folder: item.folder,
    };
}

/// Convert a visibility widened field into the shared report record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { file, line, type }
/// ```
pub fn model_widened_field_from_visibility(field: VisibilityWidenedField) -> WidenedField {
    return WidenedField {
        file: field.file,
        line: field.line,
        type_name: field.type_name,
    };
}

/// Convert a visibility made link into the shared model made link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, to }
/// ```
pub fn model_made_link(made: VisibilityMadeLink) -> MadeLink {
    return MadeLink {
        path: made.path,
        to: made.to,
    };
}

/// Convert one index report into the shared model index report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, blockOrder, writtenOrder, wroteList, jobSentence, usesRow }
/// ```
pub fn model_index_report(report: IndexIndexReport) -> IndexReport {
    return IndexReport {
        path: report.path,
        block_order: report.block_order,
        written_order: report.written_order,
        wrote_list: report.wrote_list,
        job_sentence: report.job_sentence,
        uses_row: report.uses_row,
    };
}

/// Convert one model target block into the index planner block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { jobSentence, usesRow, files }
/// ```
pub fn index_block(block: &TargetBlock) -> IndexTargetBlock {
    // Each file row, with its name and sentence.
    let mut files: Vec<IndexTargetBlockFile> = Vec::new();
    for file in &block.files {
        files.push(IndexTargetBlockFile {
            name: file.name.clone(),
            sentence: file.sentence.clone(),
        });
    }
    return IndexTargetBlock {
        job_sentence: block.job_sentence.clone(),
        uses_row: block.uses_row.clone(),
        files,
    };
}

/// Convert every model target block into the index planner blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map([...blocks].map(([name, block]) => [name, indexBlock(block)]));
/// ```
pub fn index_blocks(blocks: &BTreeMap<String, TargetBlock>) -> BTreeMap<String, IndexTargetBlock> {
    // The converted block map.
    let mut converted: BTreeMap<String, IndexTargetBlock> = BTreeMap::new();
    for (name, block) in blocks {
        converted.insert(name.clone(), index_block(block));
    }
    return converted;
}

/// Convert every placed file into an allow-list placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placements.map((p) => ({ source, module, target, targetModule, targetFolder, modulePath }));
/// ```
pub fn allow_placements(placements: &[FilePlacement]) -> Vec<AllowFilePlacement> {
    // The allow-list placements in placement order.
    let mut converted: Vec<AllowFilePlacement> = Vec::new();
    for placement in placements {
        converted.push(AllowFilePlacement {
            source: placement.source.clone(),
            module: placement.module.clone(),
            target: placement.target.clone(),
            target_module: placement.target_module.clone(),
            target_folder: placement.target_folder.clone(),
            module_path: placement.module_path.clone(),
        });
    }
    return converted;
}

/// Convert every split index into an allow-list split index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// splitIndexes.map((s) => ({ source, targetFolder, target, modulePath, reexportedNames }));
/// ```
pub fn allow_split_indexes(splits: &[SplitIndexPlacement]) -> Vec<AllowSplitIndex> {
    // The allow-list split records in split order.
    let mut converted: Vec<AllowSplitIndex> = Vec::new();
    for split in splits {
        converted.push(AllowSplitIndex {
            source: split.source.clone(),
            target_folder: split.target_folder.clone(),
            target: split.target.clone(),
            module_path: split.module_path.clone(),
            reexported_names: split.reexported_names.clone(),
        });
    }
    return converted;
}

/// Convert one allow-list plan into the shared model plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, text, report }
/// ```
pub fn model_allow_plan(planned: PlannedAllowList) -> AllowListPlan {
    return AllowListPlan {
        path: planned.path,
        text: planned.text,
        report: model_allow_report(planned.report),
    };
}

/// Convert one allow-list report into the shared model report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, beforeLines, afterLines, beforeByFirstWord, afterByFirstWord, renamed, deleted, added }
/// ```
pub fn model_allow_report(report: AllowListReportRecord) -> AllowListReport {
    // Each renamed line in report order.
    let renamed: Vec<AllowListRenamedLine> = report
        .renamed
        .into_iter()
        .map(|line| {
            return AllowListRenamedLine {
                from: line.from,
                to: line.to,
            };
        })
        .collect();
    // Each added line in report order.
    let added: Vec<AddedAllowLine> = report
        .added
        .into_iter()
        .map(|line| {
            return AddedAllowLine {
                line: line.line,
                used_by: line.used_by,
                stood_before: line.stood_before,
            };
        })
        .collect();
    return AllowListReport {
        path: report.path,
        before_lines: report.before_lines,
        after_lines: report.after_lines,
        before_by_first_word: report
            .before_by_first_word
            .iter()
            .map(|(key, value)| return (key.clone(), *value))
            .collect(),
        after_by_first_word: report
            .after_by_first_word
            .iter()
            .map(|(key, value)| return (key.clone(), *value))
            .collect(),
        renamed,
        deleted: report.deleted,
        added,
    };
}

/// Convert one index planned item list into the shared model list record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, text, lines, renamed }
/// ```
pub fn model_item_list(
    path: String,
    text: String,
    lines: usize,
    renamed: usize,
) -> WritePlanItemList {
    return WritePlanItemList {
        path,
        text,
        lines,
        renamed,
    };
}

/// Convert one index old top docs page into the shared model page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, text, paragraphs }
/// ```
pub fn model_old_top_docs(page: crate::source_move_index_types::OldTopDocsPage) -> OldTopDocsPage {
    return OldTopDocsPage {
        path: page.path,
        text: page.text,
        paragraphs: page.paragraphs,
    };
}

/// Convert one visibility moved path into the shared model moved path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, to }
/// ```
pub fn model_moved_from_visibility(
    path: crate::source_move_visibility_types::MovedPath
) -> MovedPath {
    return MovedPath {
        from: path.from,
        to: path.to,
    };
}

/// Convert one planned index set into a report's split index list and texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// indexes.texts.forEach((text, path) => texts.set(path, text));
/// ```
pub fn planned_index_reports(
    planned: PlannedIndexes
) -> (
    Vec<IndexReport>,
    Vec<(String, String)>,
    Vec<SplitIndexPlacement>,
) {
    // Each converted report in planner order.
    let reports: Vec<IndexReport> = planned
        .reports
        .into_iter()
        .map(|report| return model_index_report(report))
        .collect();
    return (reports, planned.texts, planned.merged);
}
