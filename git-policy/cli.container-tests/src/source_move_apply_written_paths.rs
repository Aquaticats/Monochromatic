//! What:
//!  Every path one apply plan writes,
//!  in the order the move touches them.
//! Why:
//!  A stop passes this list to the Git unstage query and the caller names it in its report.
//!  Captured from `native-source-folder-move-undoing-a-stopped-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // everyWrittenPath({ plan });
//! ```

/// Import the narrow plan record.
use crate::source_move_apply_plan_types::ApplyPlan;

/// What:
///  `every_written_path` lists both rename ends,
///  written texts,
///  removals,
///  links and both lists.
///  Its sibling a deduplicated set would lose the repeat the TypeScript list keeps.
/// Why:
///  The move records each touched path in this order before Git unstages held ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// everyWrittenPath({ plan });
/// ```
pub fn every_written_path(plan: &ApplyPlan) -> Vec<String> {
    // What: Every path in the plan's section order.
    // Why: The caller keeps the list as written, including repeated paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...moved.map(to), ...moved.map(from), ...texts.keys(), ...];
    // ```
    let mut paths: Vec<String> = Vec::new();
    for moved in &plan.moved {
        paths.push(moved.to.clone());
    }
    for moved in &plan.moved {
        paths.push(moved.from.clone());
    }
    for text in &plan.texts {
        paths.push(text.path.clone());
    }
    paths.extend(plan.removed.iter().cloned());
    for made in &plan.links_made {
        paths.push(made.path.clone());
    }
    paths.extend(plan.removed_links.iter().cloned());
    if let Some(allow_list) = plan.allow_list.as_ref() {
        paths.push(allow_list.path.clone());
    }
    if let Some(item_list) = plan.item_list.as_ref() {
        paths.push(item_list.path.clone());
    }
    return paths;
}
