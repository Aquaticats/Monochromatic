//! What:
//!  Shared replay support for the committed source-move-apply fixtures.
//! Why:
//!  Each captured case runs in its own disposable folder with native stand-ins
//!  for Git,
//!  the formatter and the check command,
//!  and compares its JSON outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { run_case } from './source_move_apply_support/mod.ts';
//! ```

/// Fixture tree materialization and snapshots.
mod source_move_apply_tree;
/// Recorded program call records and matching.
mod source_move_apply_recorded_calls;
/// Scripted Git backend stand-in.
mod source_move_apply_git_stand_in;
/// Scripted formatter and check stand-ins.
mod source_move_apply_program_stand_ins;
/// Link target and disagreement helper stand-ins.
mod source_move_apply_helper_stand_ins;
/// Shared outcome normalization and comparison helpers.
mod source_move_apply_values;
/// Captured plan,
/// undo and formatter case runners.
mod source_move_apply_plan_cases;
/// Captured Git,
/// staging and commit case runners.
mod source_move_apply_git_cases;
/// Captured small lookup and text case runners.
mod source_move_apply_small_cases;
/// Operation name dispatch over one case.
mod source_move_apply_operations;

/// Replay one captured source-move-apply case by name.
pub fn run_case(case_name: &str) {
    return source_move_apply_operations::run_case(case_name);
}
