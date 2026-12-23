//! What:
//!  Applying an apply plan to one disposable crate root.
//! Why:
//!  The steps run in the TypeScript order:
//!  links re-aimed and files renamed,
//!  texts checked and written,
//!  both lists written,
//!  removals executed,
//!  emptied folders removed,
//!  `uses` links made and unused links removed,
//!  with every change recorded in the undo log as it is made.
//!  Captured from `native-source-folder-move-applying-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // applyPlan({ options, plan, undo });
//! ```

/// Import the narrow apply options.
use crate::source_move_apply_options::ApplyOptions;
/// Import the narrow plan and the two integration traits.
use crate::source_move_apply_plan_types::{
    ApplyPlan,
    LinkTargetAfterMove,
    TextDisagreements,
};
/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the move-renaming step.
use crate::source_move_apply_plan_moves::apply_moved_paths;
/// Import the remaining disk write steps.
use crate::source_move_apply_plan_files::{
    apply_emptied_folders,
    apply_lists,
    apply_links_made,
    apply_removed_files,
    apply_removed_links,
    apply_text_writes,
};
/// Import the undo log record.
use crate::source_move_apply_undo_log::UndoLog;

/// What:
///  `apply_plan` executes every planned disk change in order and records each in the undo log.
///  Its sibling planning a move would only describe the changes without touching disk.
/// Why:
///  A real move writes only after its plan is complete and a stop can restore every recorded step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await applyPlan({ options, plan, undo });
/// ```
pub fn apply_plan(
    options: &ApplyOptions,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
    link_targets: &dyn LinkTargetAfterMove,
    disagreements: &dyn TextDisagreements,
) -> Result<(), SourceMoveApplyError> {
    // What: Every moved link's target read before any link moves.
    // Why: One link renamed once and created for several targets needs its original target kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkTargets = new Map<string, string>();
    // ```
    apply_moved_paths(options, plan, undo, link_targets)?;
    // What: Every planned text is checked for folder spelling disagreement then written.
    // Why: A disagreement refuses the file before any half rewrite is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [path, text] of plan.texts) { ... await writeFile(...); }
    // ```
    apply_text_writes(options.crate_root.as_path(), plan, undo, disagreements)?;
    // What: The allow list and published-name list are written in plan order.
    // Why: They are the two owned list files outside the text map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const list of [plan.allowList, plan.itemList]) { ... }
    // ```
    apply_lists(options.crate_root.as_path(), plan, undo)?;
    // What: Removed paths are read for their before text then unlinked.
    // Why: A split's old index is removed and a stop writes it back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of plan.removed) { ... }
    // ```
    apply_removed_files(options.crate_root.as_path(), plan, undo)?;
    // What: Folders the move emptied are removed when empty, deepest first.
    // Why: The old folder and its `uses` child disappear when nothing remains in them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of emptiedFolders({ sourceFolder, moved })) { ... }
    // ```
    apply_emptied_folders(options, plan, undo)?;
    // What: Every `uses` link the plan creates is made under its new path.
    // Why: A partial move writes target links beside the links the source folder keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const made of plan.linksMade) { ... }
    // ```
    apply_links_made(options.crate_root.as_path(), plan, undo)?;
    // What: Every unused `uses` link is read for its target then removed.
    // Why: A stopped move can write each link back with the target it held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of plan.removedLinks) { ... }
    // ```
    return apply_removed_links(options.crate_root.as_path(), plan, undo);
}
