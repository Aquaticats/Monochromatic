//! What:
//!     Printing the dry-run take-over plan numbers and kept reasons for a person.
//! Why:
//!     The plan printer lives beside the command under the repository file line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function printPlan(plan: TakeoverPlan): void
//! ```

/// What:
///     `TakeoverPlan` holds the report counts,
///     trust state and kept reasons the plan prints.
/// Why:
///     `print_plan` reads those values from the plan command's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::TakeoverPlan;

/// What:
///     `print_plan` writes the numbers and kept reasons a person reads before confirming.
/// Why:
///     Dry-run names folders,
///     rules and old files before any change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printPlan(plan: TakeoverPlan): void
/// ```
pub(crate) fn print_plan(plan: &TakeoverPlan) {
    println!(
        "folders: {} (answers {}, kept {})",
        plan.folders, plan.folder_answers, plan.folders_kept
    );
    println!(
        "single programs: {} (total programs {})",
        plan.single_programs, plan.programs
    );
    println!(
        "answers: {}; old Windows rules: {}; new Windows rules: {}",
        plan.answers, plan.old_rules, plan.new_rules
    );
    println!(
        "old rules to remove: {}; kept old rules: {}",
        plan.rules_to_remove, plan.rules_kept
    );
    for folder in &plan.kept_folders {
        println!(
            "kept folder {} ({}): {}",
            folder.root, folder.id, folder.reason
        );
    }
    for rule in &plan.kept {
        println!(
            "kept rule {} ({}): {}",
            rule.name, rule.program, rule.reason
        );
    }
    println!("old files kept as: {}", plan.old_files_kept.join(", "));
}
