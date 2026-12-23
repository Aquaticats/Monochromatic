//! What:
//! The lines and failure labels an old copy or an older managed copy is reported with.
//! Why:
//! The words name the copy and why it stayed,
//! and keeping them apart leaves the apply steps readable.

/// Imports what this module uses from `super::managed_losers`.
use super::managed_losers::{
    LoserCopy,
    LoserPlan,
};
/// Imports what this module uses from `super::old_copies`.
use super::old_copies::OldCopyPlan;
/// Imports what this module uses from `super::the_processes_using_a_copy`.
use super::the_processes_using_a_copy::processes_still_using_it;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The warning for an old copy that stays.
pub(super) fn kept_warning(
    plan: &OldCopyPlan,
    reason: &str,
) -> String {
    return format!(
        "old copy {} of {} is kept (it is not the one `install` put there): {reason}",
        shown_in_a_sentence(&plan.path),
        plan.tool_id
    );
}

/// The label of a failure about one old copy.
pub(super) fn failure_label(plan: &OldCopyPlan) -> String {
    return format!("old copy {}", shown_in_a_sentence(&plan.path));
}
/// The label of a failure about the older copies of one tool in one root.
pub(super) fn loser_label(plan: &LoserPlan) -> String {
    return format!(
        "older managed copy of {} in {}",
        plan.tool_id,
        shown_in_a_sentence(&plan.root)
    );
}

/// The warning for older managed copies that stay.
pub(super) fn loser_kept_warning(
    plan: &LoserPlan,
    reason: &str,
) -> String {
    return format!(
        "older managed copy of {} in {} is kept ({} in {} runs): {reason}",
        plan.tool_id,
        shown_in_a_sentence(&plan.root),
        plan.winner_version,
        shown_in_a_sentence(&plan.winner_root)
    );
}

/// The warning for one older managed version that stays because a process still executes or maps it.
/// Why:
/// The line names the version's directory and how many processes hold it,
/// so a person can see which copy stayed and when a later install removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loser_copy_kept_by_processes(plan: LoserPlan, copy: LoserCopy, count: number): string
/// ```
pub(super) fn loser_copy_kept_by_processes(
    plan: &LoserPlan,
    copy: &LoserCopy,
    count: usize,
) -> String {
    return format!(
        "older managed copy {} of {} in {} is kept ({} in {} runs): {}; a later install removes it once none does",
        shown_in_a_sentence(&copy.directory),
        plan.tool_id,
        shown_in_a_sentence(&plan.root),
        plan.winner_version,
        shown_in_a_sentence(&plan.winner_root),
        processes_still_using_it(count)
    );
}
