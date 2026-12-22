//! What:
//! Carries out the plan for the old copies of this repository's own tools,
//! in the owner's order:
//! links that resolve to an old copy move to the managed copy first,
//! then the old copy and its cargo record are removed,
//! each action reported as a line.
//! Why:
//! The chosen option "Re-point,
//! then remove":
//! "After its own newest copy is installed:
//! links in known places ...
//! that target an old copy are re-pointed to the managed copy;
//! then the old copy and its cargo record are removed,
//! each action printed."
//! Nothing is removed while a link that could be seen still resolves to the copy,
//! so the cleanup never leaves a dangling link behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old-copy-apply.ts
//! export function retireOldCopies(ctx: Context, failed: [string, string][]): { lines: string[]; warnings: string[]; failed: [string, string][] }
//! export function previewLines(plans: OldCopyPlans): string[]
//! ```

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `atomic_symlink` from `super::install_support`.
use super::install_support::atomic_symlink;
/// Imports `is_executable` from `super::layout`.
use super::layout::is_executable;
/// Imports what this module uses from `super::managed_losers`.
use super::managed_losers::{
    LoserCopy,
    LoserPlan,
    emptied_by,
};
/// Imports what this module uses from `super::old_copies`.
use super::old_copies::{
    OldCopyPlan,
    OldCopyPlans,
    Repoint,
    plan_old_copies,
};
/// Imports `links_to_copy` from `super::old_copy_places`.
use super::old_copy_places::links_to_copy;
/// Imports what this module uses from `super::old_copy_remove`.
use super::old_copy_remove::{
    remove_copy,
    remove_version,
};

/// Imports the running processes of this account that execute or map a copy,
/// the words for how many still use it,
/// and the line naming a process whose record could not be read.
use super::the_processes_using_a_copy::{
    ProcessesUsingCopies,
    processes_still_using_it,
    the_line_about_processes_this_run_cannot_read,
};
/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What the cleanup did:
/// the action lines,
/// the old copies it kept (loud warnings),
/// and the failures.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OldCopyOutcome {
    /// One line per action taken (a link re-pointed,
    /// a copy removed).
    pub lines: Vec<String>,
    /// One warning per old copy that stays,
    /// with the reason.
    pub warnings: Vec<String>,
    /// A step that failed,
    /// as a label and a message;
    /// `install` counts these as failures.
    pub failed: Vec<(String, String)>,
}

/// The warning for an old copy that stays.
fn kept_warning(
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
fn failure_label(plan: &OldCopyPlan) -> String {
    return format!("old copy {}", shown_in_a_sentence(&plan.path));
}

/// Re-points one link,
/// recording the line or the failure under `label`.
/// A link that could not move still resolves to the copy,
/// and the search before the removal keeps the copy for that reason.
fn repoint(
    label: &str,
    link: &Repoint,
    outcome: &mut OldCopyOutcome,
) {
    match atomic_symlink(&link.link, &link.target) {
        Ok(()) => outcome.lines.push(format!(
            "re-pointed {} -> {}",
            shown_in_a_sentence(&link.link),
            shown_in_a_sentence(&link.target)
        )),
        Err(error) => outcome.failed.push((
            label.to_string(),
            format!(
                "cannot re-point {}: {error}",
                shown_in_a_sentence(&link.link)
            ),
        )),
    }
}

/// What:
/// Applies one plan:
/// moves its links,
/// then removes the copy when nothing that could be seen still resolves to it.
/// Why:
/// The links are searched for again after they moved,
/// and the managed copy must still be executable,
/// so a link made meanwhile or a managed copy removed meanwhile keeps the old copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyPlan(ctx: Context, plans: OldCopyPlans, plan: OldCopyPlan, outcome: OldCopyOutcome): void
/// ```
fn apply_plan(
    ctx: &Context,
    plans: &OldCopyPlans,
    plan: &OldCopyPlan,
    processes: &ProcessesUsingCopies,
    outcome: &mut OldCopyOutcome,
) {
    for link in &plan.repoints {
        repoint(&failure_label(plan), link, outcome);
    }
    if let Some(reason) = &plan.kept {
        outcome.warnings.push(kept_warning(plan, reason));
        return;
    }
    let Some(managed) = &plan.managed else {
        outcome
            .warnings
            .push(kept_warning(plan, "there is no managed copy to take over"));
        return;
    };
    if !is_executable(managed) {
        outcome.warnings.push(kept_warning(
            plan,
            &format!(
                "the managed copy {} is no longer executable",
                shown_in_a_sentence(managed)
            ),
        ));
        return;
    }
    let remaining = links_to_copy(&plans.places, &plan.path);
    if !remaining.found.is_empty() || !remaining.unreadable.is_empty() {
        outcome.warnings.push(kept_warning(
            plan,
            "a link to it still resolves to it, so removing it would leave that link dangling",
        ));
        return;
    }
    let held_by: usize = processes.count_holding(&plan.path);
    if held_by > 0 {
        outcome.warnings.push(kept_warning(
            plan,
            &format!(
                "{}; a later install removes it once none does",
                processes_still_using_it(held_by)
            ),
        ));
        return;
    }
    match remove_copy(ctx, plan) {
        Ok(record_note) => outcome.lines.push(format!(
            "removed {} (old copy of {}; the managed copy is {}; {record_note})",
            shown_in_a_sentence(&plan.path),
            plan.tool_id,
            shown_in_a_sentence(managed)
        )),
        Err(message) => outcome.failed.push((failure_label(plan), message)),
    }
}

/// The label of a failure about the older copies of one tool in one root.
fn loser_label(plan: &LoserPlan) -> String {
    return format!(
        "older managed copy of {} in {}",
        plan.tool_id,
        shown_in_a_sentence(&plan.root)
    );
}

/// The warning for older managed copies that stay.
fn loser_kept_warning(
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
fn loser_copy_kept_by_processes(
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

/// What:
/// Applies the plan for the older managed copies of one tool in one root:
/// moves the links that resolve to them,
/// removes the versions when nothing that could be seen still resolves to one and no process uses it,
/// and leaves the root's `current` forwarding to the winner's whenever the planned older copies are the only finished
/// versions in it,
/// whether they go now or stay only for a running process.
/// Why:
/// The forwarding link is why a launcher record or a link that names that root's `current` keeps running the winner.
/// A version a running process executes or maps stays on disk for that process,
/// while every later start through the root's `current` reaches the winner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyLoser(plans: OldCopyPlans, plan: LoserPlan, processes: ProcessesUsingCopies, outcome: OldCopyOutcome): void
/// ```
fn apply_loser(
    ctx: &Context,
    plans: &OldCopyPlans,
    plan: &LoserPlan,
    processes: &ProcessesUsingCopies,
    outcome: &mut OldCopyOutcome,
) {
    for link in &plan.repoints {
        repoint(&loser_label(plan), link, outcome);
    }
    if let Some(reason) = &plan.kept {
        outcome.warnings.push(loser_kept_warning(plan, reason));
        return;
    }
    for copy in &plan.copies {
        for (_, file) in &copy.bins {
            let remaining = links_to_copy(&plans.places, file);
            if !remaining.found.is_empty() || !remaining.unreadable.is_empty() {
                outcome.warnings.push(loser_kept_warning(plan, "a link to it still resolves to it, so removing it would leave that link dangling"));
                return;
            }
        }
    }
    // What: the copies this run keeps because a process still executes or maps them.
    // Why: an active older copy stays on disk for the process that already opened it,
    //  while the other older copies still go and the forward below still serves later starts.
    let mut kept_by_processes: Vec<&LoserCopy> = Vec::new();
    for copy in &plan.copies {
        let held_by: usize = processes.count_holding(&copy.directory);
        if held_by > 0 {
            kept_by_processes.push(copy);
            outcome
                .warnings
                .push(loser_copy_kept_by_processes(plan, copy, held_by));
        }
    }
    // The forward comes first, so no launcher or link that names this root's `current` ever sees it dangle,
    // and it runs while every finished version in the root is one of the planned older ones,
    // even when a process keeps one of them: another tree's newer finished version owns its `current` instead.
    if let Some((link, target)) = &plan.forward
        && emptied_by(ctx, plan)
    {
        match atomic_symlink(link, target) {
            Ok(()) => outcome.lines.push(format!(
                "{} now forwards to {}",
                shown_in_a_sentence(link),
                shown_in_a_sentence(target)
            )),
            Err(error) => outcome.failed.push((
                loser_label(plan),
                format!("cannot forward {}: {error}", shown_in_a_sentence(link)),
            )),
        }
    }
    for copy in &plan.copies {
        if kept_by_processes
            .iter()
            .any(|kept| return kept.version == copy.version)
        {
            continue;
        }
        match remove_version(plan, &copy.directory, &copy.version) {
            Ok(()) => outcome.lines.push(format!(
                "removed {} (older managed copy of {}; {} in {} runs)",
                shown_in_a_sentence(&copy.directory),
                plan.tool_id,
                plan.winner_version,
                shown_in_a_sentence(&plan.winner_root)
            )),
            Err(message) => outcome.failed.push((loser_label(plan), message)),
        }
    }
}

/// What:
/// Carries out every plan in order.
/// Why:
/// Separate from planning so `list` can print the plan without touching anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyOldCopies(ctx: Context, plans: OldCopyPlans): OldCopyOutcome
/// ```
pub fn apply_old_copies(
    ctx: &Context,
    plans: &OldCopyPlans,
) -> OldCopyOutcome {
    let processes: ProcessesUsingCopies = ProcessesUsingCopies::read();
    let mut outcome: OldCopyOutcome = apply_old_copies_with_processes(ctx, plans, &processes);
    if let Some(line) = the_line_about_processes_this_run_cannot_read(&processes) {
        outcome.warnings.push(line);
    }
    return outcome;
}

/// What:
/// Carries out every plan in order with the process table this install run already read.
/// Why:
/// One read of the process table answers both the old copies and the managed copies of a system-supplied row,
/// so a run that names an unreadable process says it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyOldCopiesWithProcesses(ctx: Context, plans: OldCopyPlans, processes: ProcessesUsingCopies): OldCopyOutcome
/// ```
pub(super) fn apply_old_copies_with_processes(
    ctx: &Context,
    plans: &OldCopyPlans,
    processes: &ProcessesUsingCopies,
) -> OldCopyOutcome {
    let mut outcome: OldCopyOutcome = OldCopyOutcome::default();
    for plan in &plans.plans {
        apply_plan(ctx, plans, plan, processes, &mut outcome);
    }
    for loser in &plans.losers {
        apply_loser(ctx, plans, loser, processes, &mut outcome);
    }
    return outcome;
}

/// What:
/// Plans and carries out the cleanup of the old copies for the tools of `ctx`.
/// `failed` is what the install of this run reported as failed.
/// Why:
/// `install` calls this after its own installs and links are done,
/// so the managed copies and this tree's own links exist when the old copies are judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireOldCopies(ctx: Context, failed: [string, string][]): OldCopyOutcome
/// ```
pub fn retire_old_copies(
    ctx: &Context,
    failed: &[(String, String)],
) -> OldCopyOutcome {
    return apply_old_copies(ctx, &plan_old_copies(ctx, failed));
}

/// What:
/// Plans and carries out the cleanup of the old copies with the process table this install run already read.
/// Why:
/// `install` reads the process table once for the old copies and the managed copies of a system-supplied row,
/// so both are judged by the same state and an unreadable process is named once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireOldCopiesWithProcesses(ctx: Context, failed: [string, string][], processes: ProcessesUsingCopies): OldCopyOutcome
/// ```
pub(super) fn retire_old_copies_with_processes(
    ctx: &Context,
    failed: &[(String, String)],
    processes: &ProcessesUsingCopies,
) -> OldCopyOutcome {
    return apply_old_copies_with_processes(ctx, &plan_old_copies(ctx, failed), processes);
}

/// What:
/// The lines `list` prints for the old copies:
/// what `install` would do with each,
/// or why it would keep it.
/// Why:
/// A person can see the cleanup coming before running it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function previewLines(plans: OldCopyPlans): string[]
/// ```
pub fn preview_lines(plans: &OldCopyPlans) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for plan in &plans.plans {
        let mut links: Vec<String> = Vec::new();
        for link in &plan.repoints {
            links.push(shown_in_a_sentence(&link.link));
        }
        let moves: String = if links.is_empty() {
            "no link to re-point".to_string()
        } else {
            format!("re-point {} link(s) ({})", links.len(), links.join(", "))
        };
        match &plan.kept {
            Some(reason) => lines.push(format!(
                "old copy {} of {} stays: {reason}; `install` would {moves}",
                shown_in_a_sentence(&plan.path),
                plan.tool_id
            )),
            None => lines.push(format!(
                "old copy {} of {} would be removed by `install` after it did: {moves}",
                shown_in_a_sentence(&plan.path),
                plan.tool_id
            )),
        }
    }
    for plan in &plans.losers {
        let mut versions: Vec<String> = Vec::new();
        for copy in &plan.copies {
            versions.push(copy.version.clone());
        }
        let moves: String = format!("re-point {} link(s)", plan.repoints.len());
        match &plan.kept {
            Some(reason) => lines.push(format!(
                "older managed copy of {} in {} ({}) stays: {reason}; `install` would {moves}",
                plan.tool_id,
                shown_in_a_sentence(&plan.root),
                versions.join(", ")
            )),
            None => lines.push(format!(
                "older managed copy of {} in {} ({}) would be removed by `install` after it did: {moves}; {} in {} runs",
                plan.tool_id,
                shown_in_a_sentence(&plan.root),
                versions.join(", "),
                plan.winner_version,
                shown_in_a_sentence(&plan.winner_root)
            )),
        }
    }
    return lines;
}
