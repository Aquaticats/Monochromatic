//! What:
//!  Converts the records of an allow-list between the families the composition joins.
//! Why:
//!  The allow-list is one subject of a move,
//!  read apart from the paths,
//!  visibility and indexes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { allowPlacements, allowSplitIndexes, modelAllowPlan, modelAllowReport };
//! ```

/// Import the allow-list record types.
///
/// What:
///     the records the allow-list planner takes and answers;
///     `AllowListReport` is renamed,
///     because the model has a record of the same name.
/// Why:
///     each function converts to or from one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlannedAllowList } from './source_move_allow_model.ts';
/// ```
use crate::source_move_allow_model::{
    AllowFilePlacement,
    AllowListReport as AllowListReportRecord,
    AllowSplitIndex,
    PlannedAllowList,
};
/// Import the model plan record.
///
/// What:
///     `AllowListPlan` is the plan the model keeps.
/// Why:
///     `model_allow_plan` answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AllowListPlan } from './source_move_model_records.ts';
/// ```
use crate::source_move_model_records::AllowListPlan;
/// Import the model report records.
///
/// What:
///     the report of an allow-list and its added and renamed lines.
/// Why:
///     `model_allow_report` builds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AllowListReport } from './source_move_model_report_records.ts';
/// ```
use crate::source_move_model_report_records::{
    AddedAllowLine,
    AllowListRenamedLine,
    AllowListReport,
};
/// Import the shared placement records.
///
/// What:
///     one placed file and one split index.
/// Why:
///     the allow-list reads both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FilePlacement, SplitIndexPlacement } from './source_placement.ts';
/// ```
use crate::source_placement::{
    FilePlacement,
    SplitIndexPlacement,
};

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
