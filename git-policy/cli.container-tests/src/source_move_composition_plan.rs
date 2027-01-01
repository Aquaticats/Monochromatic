//! What:
//!  The reusable planMove composition over lists,
//!  indexes,
//!  top docs and the write plan.
//! Why:
//!  One call works out every list and index a move writes before disk changes.
//!  The capture from the TypeScript `planMove` is the oracle for this order and every refusal.

/// Import the allow-list planner and its input.
/// What:
///  `MovedPath` is one path before and after the move as the allow-list side writes it,
///  and `PlanAllowListInput` is the input one allow list is planned from.
///  Their sibling the model's `MovedPath` is the same pair under the model's name.
/// Why:
///  `plan_move` converts the allow-list answer's paths and passes that input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const input: PlanAllowListInput = { ... };
/// ```
use crate::source_move_allow_model::{
    MovedPath as AllowMovedPath,
    PlanAllowListInput,
};
/// What:
///  `plan_allow_list` plans the new allow-list text from the placements,
///  texts and folder graph.
///  Its sibling the index planners plan the index files the move writes.
/// Why:
///  `plan_move` builds the allow-list part of the write plan with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowList = planAllowList({ ... });
/// ```
use crate::source_move_allow_plan::plan_allow_list;
/// Import the shared conversions.
use crate::source_move_composition_conversions::{
    allow_placements,
    allow_split_indexes,
    index_blocks,
    index_leaving_files,
    model_allow_plan,
    model_item_list,
    model_made_link,
    model_old_top_docs,
    model_rewritten_from_path,
    ordered_text_map,
    planned_index_reports,
    text_map,
};
/// Import the shared error mapping.
use crate::source_move_composition_errors::from_index;
/// Import the path stage and its record.
use crate::source_move_composition_plan_paths::{
    PlannedPaths,
    ordered_folder_maps,
    ordered_set,
    plan_paths,
};
/// Import the report parts shared with the folder and file moves.
use crate::source_move_composition_report_parts::path_widening_parts;
/// What:
///  `PlanIndexesInput` is what the index planner is given,
///  and `plan_indexes` plans every index the move writes.
///  Their sibling `plan_item_list` plans the published-name list instead.
/// Why:
///  `plan_move` plans all indexes once before any disk change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indexes = planIndexes({ ... });
/// ```
use crate::source_move_index_plan::{
    PlanIndexesInput,
    plan_indexes,
};
/// Import the published-name list planner and data row rewriter.
use crate::source_move_index_published_name_list::{
    PlanItemListInput,
    plan_item_list,
    rewritten_item_rows,
};
/// What:
///  `shelf_texts` reads the texts of the shelf indexes the move rewrites.
///  Its sibling `shelf_indexes_of` reads their list rather than their texts.
/// Why:
///  `plan_move` hands the shelf texts to the index planner with the rest of its input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = await shelfTexts({ ... });
/// ```
use crate::source_move_index_shelf_indexes::shelf_texts;
/// What:
///  `PlanOldTopDocsInput` is what the top-docs planner is given,
///  and `plan_old_top_docs` plans the pages the move replaces.
///  Their sibling `plan_indexes` plans the index files instead.
/// Why:
///  `plan_move` plans the replaced top-docs pages once before any disk change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pages = planOldTopDocs({ ... });
/// ```
use crate::source_move_index_top_docs_of_replaced::{
    PlanOldTopDocsInput,
    plan_old_top_docs,
};
/// What:
///  `ItemRowsAnswer` is the rewritten item rows a plan reports,
///  and `OldTopDocsAnswer` is the replaced top-docs pages it reports.
///  Their sibling the report records hold the same facts after conversion.
/// Why:
///  `plan_move` keeps these two answers beside the write plan it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: ItemRowsAnswer = { rows, lines };
/// ```
use crate::source_move_index_types::{
    ItemRowsAnswer,
    OldTopDocsAnswer,
};
/// Import node path relative and module helpers.
/// What:
///  `node_relative` spells one path relative to another by Node's rules.
///  Its sibling `module_prefix_of` names the module path prefix of one moved file instead.
/// Why:
///  the planner names each rewrite's target folder relative to the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relative = nodeRelative({ from, to });
/// ```
use crate::source_move_model_node_paths::node_relative;
/// What:
///  `module_prefix_of` names the module path prefix of one moved file,
///  such as `crate::folder::file`.
///  Its sibling `node_relative` is a path relation rather than a module name.
/// Why:
///  the planner writes each rewritten reference's new module prefix for the target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix = modulePrefixOf({ path });
/// ```
use crate::source_move_model_path_of_each_move::module_prefix_of;
/// Import the paths-of-a-move planner options.
use crate::source_move_model_paths_a_move_writes::PlanMoveOptions;
/// Import the model plan and report records.
use crate::source_move_model_records::{
    OldTopDocsPage,
    WritePlan,
};
/// Import the sweep failure type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import sorted maps for model plan fields.
use std::collections::BTreeMap;
/// Import path types for absolute paths.
use std::path::Path;

/// What:
///  The planned move with its text writes kept in the TypeScript Map insertion order.
/// Why:
///  The model `WritePlan` keys its texts in a sorted map,
///  while apply and commit records name text paths in the order the new-text pass read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { plan: WritePlan; orderedTexts: [string, string][] }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositionPlan {
    /// The shared model plan the report and callers read.
    pub write_plan: WritePlan,
    /// Every text write in insertion order.
    pub ordered_texts: Vec<(String, String)>,
}

/// What:
///  Works out every text a move writes before anything on disk changes.
/// Why:
///  Placements,
///  rewrites,
///  links,
///  lists,
///  indexes and top docs all read one plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await planMove({ options, answer, blocks, layout, group, data, levelTake, leaving });
/// ```
pub fn plan_move(input: &PlanMoveOptions<'_>) -> Result<CompositionPlan, SweepFailure> {
    // The move's own words.
    let options = input.options;
    // The path stage answer in its typed fields.
    let PlannedPaths {
        move_paths,
        move_texts,
        mut ordered_texts,
        link_links,
        link_made,
        link_removed,
        moved,
    } = plan_paths(input)?;
    // The ordered folder path and module path maps.
    let (folder_paths, module_paths) = ordered_folder_maps(move_paths.placements.as_slice());
    // Every source file's text after the move.
    let new_source_text: BTreeMap<String, String> = text_map(&move_texts.new_source_text);
    // The allow-list planner input.
    let allow_input = PlanAllowListInput {
        crate_root: options.crate_root.clone(),
        old_folder: move_paths.old_folder.clone(),
        source_folder: options.source_folder.clone(),
        placements: allow_placements(move_paths.placements.as_slice()),
        links: link_links
            .iter()
            .map(|link| {
                return AllowMovedPath {
                    from: link.from.clone(),
                    to: link.to.clone(),
                };
            })
            .collect(),
        removed: move_paths.removed.clone(),
        old_source_text: ordered_text_map(&move_texts.old_source_text),
        new_source_text: ordered_text_map(&move_texts.new_source_text),
        folder_paths,
        module_paths,
        level_take: input.level_take,
        source_root: move_paths.source_root.clone(),
        group: input.group.clone(),
        split_indexes: allow_split_indexes(move_paths.split_indexes.as_slice()),
    };
    // The allow-list plan and report.
    let allow_plan = plan_allow_list(&allow_input)
        .map_err(|error| return SweepFailure::Refusal(error.message.to_string()))?;
    // The allow-list plan in the shared model shape.
    let allow_model = model_allow_plan(allow_plan);
    if allow_model
        .report
        .added
        .iter()
        .any(|line| return line.used_by.is_empty() || line.stood_before.is_empty())
    {
        // The added lines whose proof is missing.
        let named: Vec<String> = allow_model
            .report
            .added
            .iter()
            .map(|line| return line.line.clone())
            .collect();
        return Err(SweepFailure::Refusal(format!(
            "'{}' would gain a line for a use no file pair of the tree proves: {}",
            allow_model.path,
            named.join("; ")
        )));
    }
    // The crate path a partial file move publishes its items under.
    let old_module_path: Option<String> = move_paths.leaving_files.as_ref().map(|_files| {
        let source_root: &str = move_paths.source_root.as_str();
        let relative: String = if source_root.is_empty() {
            options.source_folder.clone()
        } else if options.source_folder == source_root {
            String::new()
        } else {
            options.source_folder[source_root.len() + 1..].to_string()
        };
        return module_prefix_of(relative.as_str());
    });
    // The published-name list plan.
    let planned_item = plan_item_list(&PlanItemListInput {
        crate_root: Path::new(options.crate_root.as_str()),
        old_folder: move_paths.old_folder.as_str(),
        placements: move_paths.placements.as_slice(),
        source_root: move_paths.source_root.as_str(),
        new_path_of: &move_paths.new_path_of,
        level_take: input.level_take,
        old_module_path: old_module_path.as_deref(),
    })
    .map_err(from_index)?;
    // The published-name list in plan shape.
    let item_list_model = Some(model_item_list(
        planned_item.path,
        planned_item.text,
        planned_item.lines,
        planned_item.renamed,
    ));
    // The rerouted planning data rows, when one names a renamed module.
    let rows = rewritten_item_rows(
        Path::new(options.data_path.as_str()),
        &move_paths.placements,
    )
    .map_err(from_index)?;
    if let ItemRowsAnswer::Text(new_text) = rows {
        let relative: String =
            node_relative(options.crate_root.as_str(), options.data_path.as_str());
        ordered_set(&mut ordered_texts, relative, new_text);
    }
    // The texts after the data row rewrite.
    let texts_before_shelves: BTreeMap<String, String> = text_map(&ordered_texts);
    // The shelf index writes this move adds.
    let shelves = shelf_texts(
        Path::new(options.crate_root.as_str()),
        move_paths.placements.as_slice(),
        input.group,
        &texts_before_shelves,
    )
    .map_err(from_index)?;
    for (path, text) in shelves {
        ordered_set(&mut ordered_texts, path, text);
    }
    // The texts the index planner reads.
    let texts_for_indexes: BTreeMap<String, String> = text_map(&ordered_texts);
    // The target blocks in the index planner's shape.
    let blocks = index_blocks(input.blocks);
    // The leaving record in the index planner's shape.
    let index_leaving = move_paths.leaving_files.as_ref().map(index_leaving_files);
    // Each target folder's planned index.
    let planned_indexes = plan_indexes(&PlanIndexesInput {
        crate_root: Path::new(options.crate_root.as_str()),
        placements: move_paths.placements.as_slice(),
        blocks: &blocks,
        new_source_text: &new_source_text,
        split_indexes: move_paths.split_indexes.as_slice(),
        group: input.group,
        data: input.data,
        rewritten_texts: &texts_for_indexes,
        leaving: index_leaving.as_ref(),
    })
    .map_err(from_index)?;
    // The converted index reports, written texts and merged indexes.
    let (index_reports, index_texts, merged) = planned_index_reports(planned_indexes);
    for (path, text) in index_texts {
        ordered_set(&mut ordered_texts, path, text);
    }
    // Every index this move replaced.
    let mut replaced_indexes = move_paths.split_indexes.clone();
    replaced_indexes.extend(merged);
    // The retired index top docs, when the whole folder leaves.
    let empty_retired: Vec<crate::source_placement::RetiredIndexTopDoc> = Vec::new();
    let retired: &[crate::source_placement::RetiredIndexTopDoc] =
        if move_paths.leaving_files.is_none() {
            input.answer.retired_index_top_docs.as_slice()
        } else {
            empty_retired.as_slice()
        };
    // The page that keeps the replaced indexes' top docs.
    let old_answer = plan_old_top_docs(&PlanOldTopDocsInput {
        crate_root: Path::new(options.crate_root.as_str()),
        old_folder: options.source_folder.as_str(),
        split_indexes: replaced_indexes.as_slice(),
        retired_index_top_docs: retired,
        message: options.message.as_deref().unwrap_or(""),
    })
    .map_err(from_index)?;
    // The page record, when a page was written.
    let mut old_top_docs: Option<OldTopDocsPage> = None;
    if let OldTopDocsAnswer::Page(page) = old_answer {
        let converted: OldTopDocsPage = model_old_top_docs(page);
        ordered_set(
            &mut ordered_texts,
            converted.path.clone(),
            converted.text.clone(),
        );
        old_top_docs = Some(converted);
    }
    // The paths the move removes, leaving out paths it also writes.
    let removed_paths: Vec<String> = move_paths
        .removed
        .iter()
        .filter(|path| {
            return !ordered_texts
                .iter()
                .any(|(held, _text)| return held == *path);
        })
        .cloned()
        .collect();
    // The widened items, widened fields and widening totals.
    let (widened, widened_fields, widening) =
        path_widening_parts(move_texts.widened, move_texts.widened_fields);
    // The rewritten files in the shared report shape.
    let rewritten = move_texts
        .rewritten
        .into_iter()
        .map(model_rewritten_from_path)
        .collect();
    // The links this move writes where none stood.
    let links_made = link_made.into_iter().map(model_made_link).collect();
    // Every text write in sorted model map form.
    let texts: BTreeMap<String, String> = text_map(&ordered_texts);
    // The shared model plan.
    let write_plan = WritePlan {
        source_root: move_paths.source_root,
        level_take: move_paths.level_take,
        folder_paths: move_paths.folder_paths,
        moved,
        rewritten,
        texts,
        allow_list: Some(allow_model),
        item_list: item_list_model,
        index: index_reports,
        split_indexes: replaced_indexes,
        removed: removed_paths,
        links_made,
        removed_links: link_removed,
        widened,
        widened_fields,
        widening,
        old_top_docs,
        carried: move_paths.carried,
        rewrites: move_paths.paths,
        child_folders: move_paths.child_folders,
    };
    return Ok(CompositionPlan {
        write_plan,
        ordered_texts,
    });
}
