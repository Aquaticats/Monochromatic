//! What:
//!  The reusable moveSourceFiles composition:
//!  leaves the source folder standing and moves named files.
//! Why:
//!  A file-keyed move follows sidecars,
//!  writes both folders' indexes and makes one commit.
//!  The capture from the TypeScript `moveSourceFiles` fixes every report field and refusal.

/// Import sorted sets for the moved source set and maps for decided rows.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import paths for the crate root.
use std::path::Path;
/// Import the model boundary trait for the layout facts.
use crate::source_move_model_boundaries::SourceLayoutFacts;
/// Import the model placement and file-leaving readers.
use crate::source_move_model_files_a_folder_leaves::{
    FilesLeavingWithInput,
    files_leaving_with,
};
/// What:
///  `read_group` reads the group record of each target folder,
///  `read_placement_with` reads one placement from records already loaded
///  and `ReadPlacementWithInput` is the input that read takes.
///  Their sibling `read_placement` reads the files itself from the crate root.
/// Why:
///  the file mover loads the layout and group once and passes them to the placement read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await readPlacementWith({ crateRoot, sourceFolder, dataPath, decidedPath, layout, group });
/// ```
use crate::source_move_model_reading_the_placement::{
    read_group,
};
/// What:
///  `read_target_blocks` reads the target blocks file the index report is made from.
///  Its sibling `reported_indexes` only picks which split indexes the report lists.
/// Why:
///  the file mover reads the target blocks once before planning its move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blocks = await readTargetBlocks({ path: targetTreeFilesPath });
/// ```
use crate::source_move_model_reading_the_target_blocks::{
    read_target_blocks,
};
/// What:
///  `FilesLeavingAnswer` is the placement answer with the list of files that leave the folder,
///  which `files_leaving_with` computes.
///  Its sibling `the_files_a_folder_keeps` answers the opposite side.
/// Why:
///  moving named files needs the leaving list of the folder they stand in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaving = await filesLeavingWith({ crateRoot, folder, files, layout, group, data, decided });
/// ```
use crate::source_move_model_files_a_folder_keeps::FilesLeavingAnswer;
/// What:
///  `PlanMoveOptions` carries the options,
///  placement answer,
///  target blocks,
///  layout and group one plan is built from.
///  Its sibling `MoveOptions` is only the command line the move runs with.
/// Why:
///  `plan_move` takes this one record of everything one move is planned from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan: PlanMoveOptions = { options, answer, blocks, layout, group, data, levelTake, leaving };
/// ```
use crate::source_move_model_paths_a_move_writes::PlanMoveOptions;
/// What:
///  `MoveOptions` is the command line of the move,
///  `MovedPath` is one path before and after the move,
///  and `WritePlan` is the move's write plan with its write order.
///  Their sibling the report records hold what the move answered rather than what it planned.
/// Why:
///  the file mover reads the options and the write plan and lists the moved paths in its report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan: WritePlan = writePlanOf({ ... });
/// ```
use crate::source_move_model_records::{
    MoveOptions,
    MovedPath,
    WritePlan,
};
/// What:
///  The report records the file mover fills:
///  the index report,
///  the commit report,
///  the whole move report and the widening summary.
///  Their sibling the plan records hold what was planned rather than what happened.
/// Why:
///  `move_source_files` answers one `MoveReport` built from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report: MoveReport = { dryRun, sourceFolder, ... };
/// ```
use crate::source_move_model_report_records::{
    IndexReport,
    MoveCommitReport,
    MoveReport,
    WideningSummary,
};
/// Import the placement data and decided row readers.
use crate::source_placement::{
    PlacementData,
    PlacementRow,
};
/// What:
///  `read_every_decided_row` reads the rows this repository's layout round has already decided,
///  which the planning data is read beside.
///  Its sibling `read_placement_data` holds the proposed rows.
/// Why:
///  a decided row decides a file's target without asking the planning rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decided = await readEveryDecidedRow({ folder: decidedPath });
/// ```
use crate::source_placement_reading_the_decided_rows::read_every_decided_row;
/// What:
///  `read_placement_data` reads the planning data file the placement rules come from,
///  which the already-decided rows are read beside.
///  Its sibling `read_every_decided_row` holds the rows this run decided.
/// Why:
///  a move reads both before asking the placement rule about any file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data = await readPlacementData({ path: dataPath });
/// ```
use crate::source_placement_reading_the_planning_data::read_placement_data;
/// Import the visibility widening reader.
use crate::source_move_visibility_widenings_of_move::widening_of_the_move;
/// Import the concrete target checks.
use crate::source_move_composition_boundaries::ConcreteMoveTargetChecks;
/// Import the shared conversions.
use crate::source_move_composition_conversions::visibility_placements;
/// Import the shared error mapping.
use crate::source_move_composition_errors::{
    from_io,
    from_model,
};
/// Import the plan and apply compositions.
use crate::source_move_composition_plan::plan_move;
/// What:
///  `item_list_report` builds the item-list report part for one plan,
///  and `widening_parts` builds the widened items,
///  widened fields and widening summary parts.
///  Their sibling `MoveReport` holds those parts together with the rest of one move.
/// Why:
///  the file mover fills the item list and widening sections of its report with these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parts = wideningParts({ plan });
/// ```
use crate::source_move_composition_report_parts::{
    item_list_report,
    widening_parts,
};
/// What:
///  `MoveRuntime` holds the Git,
///  formatter and check runners a move runs with,
///  and `make_the_move` writes one plan and makes its commit.
///  Their sibling `plan_move` only composes the plan those two write.
/// Why:
///  the file mover hands its completed plan to `make_the_move` with the runtime it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = await makeTheMove({ options, plan, edition }, runtime);
/// ```
use crate::source_move_composition_apply::{
    MoveRuntime,
    make_the_move,
};
/// What:
///  `load_layout` reads the crate's layout once from the crate root,
///  planning file and lifts file.
///  Its sibling `read_layout_callback` is the same read shaped for a sweep callback.
/// Why:
///  `move_source_files` reads the layout once before reading the placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = await loadLayout({ crateRoot, dataPath, liftsPath });
/// ```
use crate::source_move_composition_layout::load_layout;
/// What:
///  `SweepFailure` is the failure a mover reports:
///  a refusal,
///  an operating-system failure or a native gate failure.
///  Its sibling `SourceMoveError` is the model's error before mapping.
/// Why:
///  `move_source_files` returns this type so the binary's sweep loop prints one kind of failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError(message);
/// ```
use crate::source_move_sweep_failure::SweepFailure;

/// Convert answer placements into report moved path pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placements.map((p) => ({ from: `src/${p.source}`, to: `src/${p.target}` }));
/// ```
fn moved_pairs(
    placements: &[crate::source_placement::FilePlacement],
) -> Vec<MovedPath> {
    // Each placement as one moved path pair.
    let mut moved: Vec<MovedPath> = Vec::new();
    for placement in placements {
        moved.push(MovedPath {
            from: format!("src/{}", placement.source),
            to: format!("src/{}", placement.target),
        });
    }
    return moved;
}

/// What:
///  Moves the files one folder leaves into the folders their rows name.
/// Why:
///  A file row that changed after a folder move needs a file-keyed move
///  that keeps the source folder standing and follows each file's sidecars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFiles(options);
/// ```
pub fn move_source_files(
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
    // Every decided row of the placement records.
    let decided: BTreeMap<String, PlacementRow> =
        read_every_decided_row(Path::new(options.decided_path.as_str())).map_err(|error| {
            return SweepFailure::PlacementData(error.message().to_string());
        })?;
    // What placing the files that leave answered.
    let read: FilesLeavingAnswer = files_leaving_with(
        &FilesLeavingWithInput {
            crate_root: options.crate_root.as_str(),
            folder: options.source_folder.as_str(),
            files: options.files.as_deref(),
            layout: &layout,
            group: &group,
            data: &data,
            decided: &decided,
        },
        &ConcreteMoveTargetChecks,
    )
    .map_err(from_model)?;
    // The placement answer of the files that leave.
    let answer = read.answer;
    // The files that leave and their sidecars.
    let leaving = read.leaving;
    // Whether no file leaves the folder.
    let nothing_to_move: bool = answer.placements.is_empty();
    if options.dry_run {
        // The moved source paths as one sorted set.
        let moved_sources: BTreeSet<String> = leaving.sources.iter().cloned().collect();
        // The widenings the dry run reports.
        let widening_answer = widening_of_the_move(
            Path::new(options.crate_root.as_str()),
            visibility_placements(leaving.every_placement.as_slice()).as_slice(),
            Some(&moved_sources),
        )
        .map_err(from_io)?;
        // The widening report fields.
        let (widened, widened_fields, widening) = widening_parts(widening_answer);
        return Ok(MoveReport {
            dry_run: true,
            level_take: None,
            nothing_to_move,
            source_folder: options.source_folder.clone(),
            target_folders: answer.target_folders.clone(),
            placements: answer.placements.clone(),
            refused: answer.refused.clone(),
            moved: moved_pairs(answer.placements.as_slice()),
            rewritten: Vec::new(),
            allow_list: None,
            item_list: None,
            index: Vec::new(),
            reported_target_folders: answer.reported_target_folders.clone(),
            split_indexes: Vec::new(),
            removed: Vec::new(),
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
    if nothing_to_move {
        return Ok(MoveReport {
            dry_run: false,
            level_take: None,
            nothing_to_move: true,
            source_folder: options.source_folder.clone(),
            target_folders: answer.target_folders.clone(),
            placements: Vec::new(),
            refused: Vec::new(),
            moved: Vec::new(),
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
        });
    }
    if options
        .message
        .as_deref()
        .is_none_or(|message| return message.trim().is_empty())
    {
        return Err(SweepFailure::Refusal(
            "A real move owes the commit message the move is made with, and none was given"
                .to_string(),
        ));
    }
    // Each target folder's block on the target tree page.
    let blocks = read_target_blocks(Path::new(options.target_tree_files_path.as_str()))
        .map_err(from_model)?;
    // Everything this move writes, worked out before disk changes.
    let input = PlanMoveOptions {
        options,
        answer: &answer,
        blocks: &blocks,
        layout: &layout,
        group: &group,
        data: &data,
        level_take: false,
        leaving: Some(&leaving),
    };
    // The planned move.
    let plan = plan_move(&input)?;
    // What writing the plan and making its commit answered.
    let made = make_the_move(options, &plan, layout.edition(), runtime)?;
    // The shared model plan.
    let write_plan: &WritePlan = &plan.write_plan;
    // Each target folder's index report.
    let index: Vec<IndexReport> = write_plan.index.clone();
    return Ok(MoveReport {
        dry_run: false,
        level_take: None,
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
        index,
        reported_target_folders: answer.reported_target_folders.clone(),
        split_indexes: Vec::new(),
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
