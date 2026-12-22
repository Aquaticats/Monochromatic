//! What:
//!  The reusable moveSourceFolder composition over layout,
//!  placement,
//!  plan and make operations.
//! Why:
//!  A whole-folder move reports a dry run or reads,
//!  plans,
//!  writes and commits one folder.
//!  The capture from the TypeScript `moveSourceFolder` fixes every report field and refusal.

/// Import paths for the crate root.
use std::path::Path;
/// Import the shared layout facts record.
use crate::source_move_model_boundaries::SourceLayoutFacts;
/// Import the model error converter.
use crate::source_move_model_reading_the_placement::{
    ReadPlacementWithInput,
    read_group,
    read_placement_with,
};
use crate::source_move_model_reading_the_target_blocks::{
    read_target_blocks,
    reported_indexes,
};
use crate::source_move_model_files_a_folder_keeps::{
    TheFilesKept,
    the_files_a_folder_keeps,
};
use crate::source_move_model_paths_a_move_writes::PlanMoveOptions;
use crate::source_move_model_records::{
    MovedPath,
    MoveOptions,
    WritePlan,
};
use crate::source_move_model_report_records::{
    IndexReport,
    LevelTake,
    MoveCommitReport,
    MoveReport,
    WideningSummary,
};
/// Import the placement readers and walking helper.
use crate::source_placement::{
    PlacementAnswer,
    PlacementData,
};
use crate::source_placement_reading_the_planning_data::read_placement_data;
use crate::source_move_path_files_to_rewrite::every_entry_under;
/// Import the visibility widening reader and converters.
use crate::source_move_visibility_widenings_of_move::widening_of_the_move;
/// Import the concrete boundary implementations.
use crate::source_move_composition_boundaries::ConcreteMoveTargetChecks;
use crate::source_move_composition_errors::{
    from_io,
    from_model,
};
use crate::source_move_composition_conversions::visibility_placements;
use crate::source_move_composition_plan::plan_move;
use crate::source_move_composition_report_parts::{
    item_list_report,
    widening_parts,
};
use crate::source_move_composition_apply::{
    MoveRuntime,
    make_the_move,
};
use crate::source_move_composition_layout::load_layout;
use crate::source_move_sweep_failure::SweepFailure;

/// Build the shared model index report list from one plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plan.index;
/// ```
fn index_reports_of(plan: &WritePlan) -> Vec<IndexReport> {
    return plan.index.clone();
}

/// Build the report a folder move that found nothing to move returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { dryRun, nothingToMove: true, ..., widened: [], widenedFields: [], widening: { lines: 0, outsideTests: 0, fields: 0 } }
/// ```
fn nothing_to_move_report(
    options: &MoveOptions,
    answer: &PlacementAnswer,
) -> MoveReport {
    // Every placement's identity path pair.
    let moved: Vec<MovedPath> = answer
        .placements
        .iter()
        .map(|placement| {
            return MovedPath {
                from: format!("src/{}", placement.source),
                to: format!("src/{}", placement.target),
            };
        })
        .collect();
    return MoveReport {
        dry_run: options.dry_run,
        level_take: None,
        nothing_to_move: true,
        source_folder: options.source_folder.clone(),
        target_folders: answer.target_folders.clone(),
        placements: answer.placements.clone(),
        refused: Vec::new(),
        moved,
        rewritten: Vec::new(),
        allow_list: None,
        item_list: None,
        index: Vec::new(),
        reported_target_folders: Vec::new(),
        split_indexes: Vec::new(),
        removed: Vec::new(),
        formatted: Vec::new(),
        widened: Vec::new(),
        widened_fields: Vec::new(),
        widening: WideningSummary {
            lines: 0,
            outside_tests: 0,
            fields: 0,
        },
        start_commit: None,
        check: None,
        commit: None,
    };
}

/// What:
///  Moves one source folder into its target folders,
///  or reports what a dry run would do.
/// Why:
///  Whole-folder moves rewrite paths,
///  lists and indexes and make one commit as a unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFolder(options);
/// ```
pub fn move_source_folder(
    options: &MoveOptions,
    runtime: &MoveRuntime<'_>,
) -> Result<MoveReport, SweepFailure> {
    // The crate's own source layout.
    let layout = load_layout(
        options.crate_root.as_str(),
        options.data_path.as_str(),
        options.lifts_path.as_deref(),
    )?;
    // The shelf each target folder stands under.
    let group = read_group(options.crate_root.as_str(), options.group_path.as_deref())
        .map_err(from_model)?;
    // The planning data.
    let data: PlacementData =
        read_placement_data(Path::new(options.data_path.as_str())).map_err(|error| {
            return SweepFailure::PlacementData(error.message().to_string());
        })?;
    // The placement answer for this folder.
    let answer: PlacementAnswer = read_placement_with(
        &ReadPlacementWithInput {
            crate_root: options.crate_root.as_str(),
            source_folder: options.source_folder.as_str(),
            data_path: options.data_path.as_str(),
            decided_path: options.decided_path.as_str(),
            layout: &layout,
            group: &group,
        },
        &ConcreteMoveTargetChecks,
    )
    .map_err(from_model)?;
    // Each target folder's block on the target tree page.
    let blocks = read_target_blocks(Path::new(options.target_tree_files_path.as_str()))
        .map_err(from_model)?;
    // The count of source root entries when the level take applies.
    let level_take_entries: Option<usize> = if !layout.source_folder().is_empty()
        && answer
            .placements
            .iter()
            .any(|placement| return placement.shelf.is_some())
    {
        let folder = Path::new(options.crate_root.as_str())
            .join("src")
            .join(layout.source_folder());
        let entries = every_entry_under(folder.as_path(), "").map_err(from_io)?;
        Some(entries.len())
    } else {
        None
    };
    if options.dry_run {
        // Whether no file stays behind in the folder.
        let no_files_kept: bool = matches!(
            the_files_a_folder_keeps(&answer, options.source_folder.as_str()),
            TheFilesKept::NoFilesKept(_sentinel)
        );
        // The widenings the dry run reports.
        let widening_answer = widening_of_the_move(
            Path::new(options.crate_root.as_str()),
            visibility_placements(answer.placements.as_slice()).as_slice(),
            None,
        )
        .map_err(from_io)?;
        // The widening report fields.
        let (widened, widened_fields, widening) = widening_parts(widening_answer);
        // Each placement as a moved path pair.
        let moved: Vec<MovedPath> = answer
            .placements
            .iter()
            .map(|placement| {
                return MovedPath {
                    from: format!("src/{}", placement.source),
                    to: format!("src/{}", placement.target),
                };
            })
            .collect();
        // Each split index this dry run reports, when the whole folder goes.
        let split_indexes = if no_files_kept {
            reported_indexes(answer.split_indexes.as_slice())
        } else {
            Vec::new()
        };
        // Each removed index path this dry run reports, when the whole folder goes.
        let removed: Vec<String> = if no_files_kept {
            answer
                .removed_indexes
                .iter()
                .map(|path| return format!("src/{path}"))
                .collect()
        } else {
            Vec::new()
        };
        return Ok(MoveReport {
            dry_run: true,
            level_take: level_take_entries.map(|entries| return LevelTake { entries }),
            nothing_to_move: false,
            source_folder: options.source_folder.clone(),
            target_folders: answer.target_folders.clone(),
            placements: answer.placements.clone(),
            refused: answer.refused.clone(),
            moved,
            rewritten: Vec::new(),
            allow_list: None,
            item_list: None,
            index: Vec::new(),
            reported_target_folders: answer.reported_target_folders.clone(),
            split_indexes,
            removed,
            formatted: Vec::new(),
            widened,
            widened_fields,
            widening,
            start_commit: None,
            check: None,
            commit: None,
        });
    }
    if !answer.refused.is_empty() {
        // Every refusal sentence, one per line.
        let sentences: Vec<String> = answer
            .refused
            .iter()
            .map(|refused| return refused.message.clone())
            .collect();
        return Err(SweepFailure::Refusal(sentences.join("\n")));
    }
    // Whether every file already stands where its row sends it.
    let nothing_to_move: bool = !answer.placements.is_empty()
        && answer
            .placements
            .iter()
            .all(|placement| return placement.source == placement.target);
    if nothing_to_move {
        return Ok(nothing_to_move_report(options, &answer));
    }
    if options
        .message
        .as_deref()
        .is_none_or(|message| return message.trim().is_empty())
    {
        return Err(SweepFailure::Refusal(
            "A real move owes the commit message the folder's commit is made with, and none was given"
                .to_string(),
        ));
    }
    // Everything this move writes, worked out before disk changes.
    let input = PlanMoveOptions {
        options,
        answer: &answer,
        blocks: &blocks,
        layout: &layout,
        group: &group,
        data: &data,
        level_take: level_take_entries.is_some(),
        leaving: None,
    };
    // The planned move.
    let plan = plan_move(&input)?;
    // What writing the plan and making its commit answered.
    let made = make_the_move(options, &plan, layout.edition(), runtime)?;
    // The shared model plan.
    let write_plan: &WritePlan = &plan.write_plan;
    return Ok(MoveReport {
        dry_run: false,
        level_take: level_take_entries.map(|entries| return LevelTake { entries }),
        nothing_to_move: false,
        source_folder: options.source_folder.clone(),
        target_folders: answer.target_folders.clone(),
        placements: answer.placements.clone(),
        refused: answer.refused.clone(),
        moved: write_plan.moved.clone(),
        rewritten: write_plan.rewritten.clone(),
        allow_list: write_plan
            .allow_list
            .as_ref()
            .map(|list| return list.report.clone()),
        item_list: item_list_report(write_plan),
        index: index_reports_of(write_plan),
        reported_target_folders: answer.reported_target_folders.clone(),
        split_indexes: reported_indexes(write_plan.split_indexes.as_slice()),
        removed: write_plan.removed.clone(),
        formatted: made.formatted.clone(),
        widened: write_plan.widened.clone(),
        widened_fields: write_plan.widened_fields.clone(),
        widening: write_plan.widening.clone(),
        start_commit: Some(made.start_commit),
        check: made.check.clone(),
        commit: Some(MoveCommitReport {
            message: options.message.clone().unwrap_or_default(),
            paths: made.paths,
            hash: made.hash,
        }),
    });
}
