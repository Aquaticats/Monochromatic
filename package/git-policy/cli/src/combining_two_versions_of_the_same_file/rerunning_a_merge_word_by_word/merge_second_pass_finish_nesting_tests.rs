//! Controls for the depth a run holds:
//! the budget the outermost finish sets,
//! the refusal at a spent budget,
//! and the depth a finish entered and answered moves.
//! Why:
//!  The two figures were atomics of the whole process until a finish became a step,
//!  and nothing said whether the depth could be a value one caller holds.
//!  What holds that here is one control per fact the loop relies on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const depth = FinishingDepth.nothing();
//! expect(depth.allows(Operation.Rebase, gitDir)).toBe(true);   // the outermost sets the budget
//! depth.entered(); expect(depth.allows(Operation.Pick, gitDir)).toBe(true);
//! ```

use super::{
    FinishingDepth,
    Operation,
    finish_budget,
    nesting_allows,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::Path;

/// One todo file of a fixture,
/// whose lines are the commands a finish may still nest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function todoFile(root, directory, name, lines): void
/// ```
fn todo_file(
    root: &Path,
    directory: &str,
    name: &str,
    lines: &[&str],
) {
    std::fs::create_dir_all(root.join(directory)).expect("directory");
    std::fs::write(root.join(directory).join(name), lines.join("\n") + "\n")
        .expect("the todo list");
}

/// One more finish is nested while fewer than the budget run,
/// and not at the budget.
#[test]
fn nesting_stops_at_the_budget() {
    assert!(nesting_allows(0, 1));
    assert!(!nesting_allows(1, 1), "a merge has one finish");
    assert!(nesting_allows(2, 3));
    assert!(!nesting_allows(3, 3));
}

/// The number of finishes one outermost finish may nest comes from the input:
/// a rebase's remaining todo length plus one,
/// a pick's sequencer todo length (one for a single pick),
/// one for a merge;
/// comments and blank lines are not commands.
#[test]
fn the_nesting_bound_is_derived_from_the_todo_list() {
    let root: std::path::PathBuf = fixture("finish-budget");
    assert_eq!(finish_budget(Operation::Merge, root.as_path()), 1);
    assert_eq!(
        finish_budget(Operation::Rebase, root.as_path()),
        1,
        "no remaining todo: the finish itself"
    );
    assert_eq!(
        finish_budget(Operation::Pick, root.as_path()),
        1,
        "a single pick has no sequencer todo"
    );
    todo_file(
        root.as_path(),
        "rebase-merge",
        "git-rebase-todo",
        &[
            "pick 1a subject",
            "# a comment",
            "",
            "pick 2b subject",
            "exec true",
        ],
    );
    assert_eq!(
        finish_budget(Operation::Rebase, root.as_path()),
        4,
        "three commands plus one"
    );
    todo_file(
        root.as_path(),
        "sequencer",
        "todo",
        &["pick 1a subject", "pick 2b subject", "# comment"],
    );
    assert_eq!(finish_budget(Operation::Pick, root.as_path()), 2);
    assert_eq!(
        finish_budget(Operation::Merge, root.as_path()),
        1,
        "a merge is one finish whatever else is there"
    );
    remove(root.as_path());
}

/// What:
///  The budget the outermost finish sets is the one the todo list of the operation gives,
///  and the depth it was set from is nothing.
/// Why:
///   A budget read from anywhere else would hold the wrong number of finishes,
///   and a wrong number either stops a clean run or nests for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(budgetOf(aRebaseWithTwoSteps())).toBe(3);
/// ```
#[test]
fn the_outermost_finish_sets_its_budget_from_its_own_remaining_steps() {
    let root = fixture("nesting-budget-from-the-todo");
    let git_dir: &Path = root.as_path();
    std::fs::create_dir_all(git_dir.join("rebase-merge")).expect("the rebase state");
    std::fs::write(
        git_dir.join("rebase-merge/git-rebase-todo"),
        "# a comment\n\npick one\npick two\n",
    )
    .expect("the todo list");
    let mut depth: FinishingDepth = FinishingDepth::nothing();
    assert!(
        depth.allows(Operation::Rebase, git_dir),
        "a finish with no other running may be entered"
    );
    // What: a second finish is allowed while the budget of three holds one entered.
    // Why:  The depth is what the budget is compared with, not the count of plans.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // depth.entered(); expect(depth.allows(Operation.Rebase, gitDir)).toBe(true);
    // ```
    depth.entered();
    assert!(
        depth.allows(Operation::Pick, git_dir),
        "one finish inside a budget of three is allowed"
    );
    remove(root.as_path());
}

/// What:
///  A depth that has reached the budget refuses the next finish,
///  and answers nothing about a budget it did not set.
/// Why:
///   The refusal is what leaves an operation stopped with its files staged
///   (`plan_finish` answers `None`),
///   and the budget must come from the outermost finish alone:
///   a finish nested inside one takes the budget it was entered under,
///   never its own remaining steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(depth.allows(aMerge(), aMerge())).toBe(false) once running === 1;
/// ```
#[test]
fn a_depth_that_reached_its_budget_refuses_the_next_finish() {
    let root = fixture("nesting-budget-spent");
    let git_dir: &Path = root.as_path();
    let mut depth: FinishingDepth = FinishingDepth::nothing();
    // What: a merge has no further step, so the outermost finish of one may not nest at all.
    // Why:  A merge that started another finish would be a program defect, and the budget says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(depth.allows(Operation.Merge, gitDir)).toBe(true);
    // depth.entered(); expect(depth.allows(Operation.Merge, gitDir)).toBe(false);
    // ```
    assert!(
        depth.allows(Operation::Merge, git_dir),
        "the outermost finish of a merge is entered"
    );
    depth.entered();
    assert!(
        !depth.allows(Operation::Merge, git_dir),
        "a merge's budget is one finish, so no second finish may be entered under it"
    );
    // What: a pick sequence's own todo list cannot raise the budget a merge set.
    // Why:  The budget is the outermost finish's, and a nested finish answers under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTodo(gitDir, 'sequencer/todo', ['pick one', 'pick two']);
    // expect(depth.allows(Operation.Pick, gitDir)).toBe(false);
    // ```
    std::fs::create_dir_all(git_dir.join("sequencer")).expect("the pick state");
    std::fs::write(git_dir.join("sequencer/todo"), "pick one\npick two\n").expect("the todo list");
    assert!(
        !depth.allows(Operation::Pick, git_dir),
        "a nested finish keeps the budget of the outermost one, whatever its own list holds"
    );
    // What: a finish that answered leaves the depth it was entered at.
    // Why:  A depth that never came down would refuse every later finish of the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // depth.left(); expect(depth.allows(Operation::Pick, gitDir)).toBe(true);
    // ```
    depth.left();
    assert!(
        depth.allows(Operation::Pick, git_dir),
        "the depth a finish left is the one it found"
    );
    remove(root.as_path());
}
