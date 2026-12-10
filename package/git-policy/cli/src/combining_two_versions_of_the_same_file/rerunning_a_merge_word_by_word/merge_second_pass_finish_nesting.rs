//! What:
//!  How deep one finish may start the next:
//!  the finishes entered and not yet answered,
//!  the budget the outermost one set,
//!  and the todo lines that budget is read from.
//! Why:
//!  A rebase or a sequence of picks ends one conflicting step and runs the rest,
//!  and that step can stop again,
//!  so a finish nests inside a finish.
//!  The steps still to do bound them:
//!  a rebase's remaining todo list plus the finish that is running,
//!  a pick sequence's todo list (one for a single pick),
//!  and one for a merge,
//!  which has no further step.
//!  The depth and the budget were two atomics of the whole process
//!  (`NESTED_FINISHES` and `FINISH_BUDGET`) until the round that made a finish a step;
//!  a finish is entered and answered on the top level's own thread,
//!  whose stack holds every finish that is running,
//!  so the depth is a value the loop carries
//!  (`doc/planning/cli-git-crate-split-round-5-run-this-next.md`).
//!  A run that used its budget stops instead of nesting for ever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class FinishingDepth { running = 0; budget: number | undefined;
//!   allows(operation, gitDir) { if (this.running === 0) { this.budget = finishBudget(operation, gitDir); } return nestingAllows(this.running, this.budget ?? 0); }
//!   entered() { this.running += 1; } left() { this.running -= 1; } }
//! ```

/// Which operation is being ended,
/// whose remaining steps bound the budget.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_stops::Operation;
use std::path::Path;

/// The commands of a todo file:
/// its lines that are neither blank nor comments.
///  The file is read as a plain one and to a bound
///  (`crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT`,
/// one line per commit,
/// so a list past it is more than 13,000 commits),
/// because a named pipe at a todo file holds the finish for ever otherwise.
fn todo_commands(path: &Path) -> usize {
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
        path,
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    ) else {
        return 0;
    };
    let mut commands: usize = 0;
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('#') {
            commands += 1;
        }
    }
    return commands;
}

/// What:
///  How many finishes the outermost one may nest,
/// from the input of the operation.
/// Why:
///   Each finish ends one conflicting step and runs the rest,
/// so the steps still to do bound the finishes:
/// a rebase's remaining
///  todo list plus the finish that is running,
/// a cherry-pick or revert sequence's todo list (one for a single pick),
/// and one for
///  a merge,
/// which has no further step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishBudget(operation: Operation, gitDir: string): number;
/// ```
pub(super) fn finish_budget(
    operation: Operation,
    git_dir: &Path,
) -> usize {
    return match operation {
        Operation::Rebase => {
            todo_commands(git_dir.join("rebase-merge/git-rebase-todo").as_path()) + 1
        }
        Operation::Pick => todo_commands(git_dir.join("sequencer/todo").as_path()).max(1),
        Operation::Merge => 1,
    };
}

/// Whether one more finish may be nested inside `running` others,
/// under a budget of `budget` finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nestingAllows(running: number, budget: number): boolean
/// ```
pub(super) fn nesting_allows(
    running: usize,
    budget: usize,
) -> bool {
    return running < budget;
}

/// What:
///  The finishes entered and not yet answered,
///  and the budget the outermost of them set.
/// Why:
///   A finish may start commands that stop again,
///   so the depth is what says whether another finish may be entered,
///   and the outermost finish's own remaining steps are the budget every finish under it is held to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FinishingDepth { running = 0; budget?: number }
/// ```
pub(crate) struct FinishingDepth {
    /// The finishes entered and not yet answered.
    running: usize,
    /// The budget the outermost finish set,
    /// and nothing before one was entered.
    budget: Option<usize>,
}

impl FinishingDepth {
    /// What:
    ///  A run with no finish entered.
    /// Why:
    ///   The outermost invocation enters the top level's loop with nothing running,
    ///  and a nested command entered through another loop starts there too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static nothing(): FinishingDepth
    /// ```
    pub(crate) fn nothing() -> FinishingDepth {
        return FinishingDepth {
            running: 0,
            budget: None,
        };
    }

    /// What:
    ///  Whether one more finish may be entered,
    ///  setting the budget when this finish is the outermost.
    /// Why:
    ///   The budget comes from the outermost operation's own remaining steps,
    ///  and a spent budget leaves the operation stopped with the files staged,
    ///  which is what `plan_finish` answers `None` for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allows(operation, gitDir): boolean
    /// ```
    pub(crate) fn allows(
        &mut self,
        operation: Operation,
        git_dir: &Path,
    ) -> bool {
        if self.running == 0 {
            self.budget = Some(finish_budget(operation, git_dir));
        }
        let budget: usize = self.budget.unwrap_or(0);
        return nesting_allows(self.running, budget);
    }

    /// What:
    ///  One finish is entered.
    /// Why:
    ///   A finish's commands run while it is entered,
    ///  and a finish they start is one deeper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entered(): void
    /// ```
    pub(crate) fn entered(&mut self) {
        self.running += 1;
    }

    /// What:
    ///  One finish answered.
    /// Why:
    ///   A finish that has answered is no longer on the stack,
    ///  so the one below it is the deepest that is running.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// left(): void
    /// ```
    pub(crate) fn left(&mut self) {
        self.running = self.running.saturating_sub(1);
    }
}

/// Controls for the budget and for the depth.
#[cfg(test)]
#[path = "merge_second_pass_finish_nesting_tests.rs"]
mod tests;
