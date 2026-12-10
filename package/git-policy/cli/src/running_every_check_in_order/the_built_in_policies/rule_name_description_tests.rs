//! What:
//!  Controls of which names one command line creates:
//!  the branch commands that create one explicitly,
//!  both names a `git worktree add` makes,
//!  the new path of `git worktree move`,
//!  and every form that makes none.
//! Why:
//!  A policy that judged a command which only reads a name would refuse a `git switch main`,
//!  and one that missed an option's value would judge the path instead of the branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(namesTheCommandCreates(['worktree', 'add', '-b', 'feat/x', '../x'])).toEqual(['feat/x', 'x']);
//! ```

/// The reading this control covers.
use super::names_the_command_creates;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;

/// The names one command line creates,
/// in the order the command writes them.
fn names(values: &[&str]) -> Vec<String> {
    return names_the_command_creates(os_arguments(values).as_slice());
}

/// Each spelling of an explicit branch creation yields the new branch's name.
#[test]
fn an_explicit_branch_creation_names_its_branch() {
    for (values, expected) in [
        (
            vec!["branch", "feat/parse-the-config"],
            vec!["feat/parse-the-config"],
        ),
        (
            vec!["branch", "feat/parse-the-config", "main"],
            vec!["feat/parse-the-config"],
        ),
        (
            vec!["branch", "-c", "feat/one-two-three", "feat/four-five-six"],
            vec!["feat/four-five-six"],
        ),
        (
            vec!["checkout", "-b", "feat/parse-the-config"],
            vec!["feat/parse-the-config"],
        ),
        (
            vec!["checkout", "-B", "feat/parse-the-config"],
            vec!["feat/parse-the-config"],
        ),
        (
            vec!["switch", "-c", "feat/parse-the-config"],
            vec!["feat/parse-the-config"],
        ),
        (
            vec!["switch", "--create", "feat/parse-the-config"],
            vec!["feat/parse-the-config"],
        ),
        (
            vec!["switch", "-C", "feat/parse-the-config"],
            vec!["feat/parse-the-config"],
        ),
        (
            vec!["checkout", "--orphan", "feat/parse-the-config"],
            vec!["feat/parse-the-config"],
        ),
        // A global option before the subcommand is not part of the command's own words.
        (
            vec![
                "-C",
                "/somewhere",
                "worktree",
                "add",
                "-b",
                "feat/parse",
                "../parse",
            ],
            vec!["feat/parse", "parse"],
        ),
    ] {
        assert_eq!(names(values.as_slice(),), expected, "{values:?}");
    }
}

/// A `git worktree add` names its new branch when an option gives one,
/// and always names its path's last part.
#[test]
fn a_worktree_add_names_its_branch_and_its_path() {
    for (values, expected) in [
        (
            vec!["worktree", "add", "-b", "feat/ccc-push", "../ccc-push"],
            vec!["feat/ccc-push", "ccc-push"],
        ),
        // A bundled short word carries its value in the rest of the token.
        (
            vec!["worktree", "add", "-bfeat/ccc-push", "../ccc-push"],
            vec!["feat/ccc-push", "ccc-push"],
        ),
        (
            vec!["worktree", "add", "-fb", "feat/ccc-push", "../ccc-push"],
            vec!["feat/ccc-push", "ccc-push"],
        ),
        (
            vec![
                "worktree",
                "add",
                "--orphan",
                "feat/ccc-push",
                "../ccc-push",
            ],
            vec!["feat/ccc-push", "ccc-push"],
        ),
        (
            vec!["worktree", "add", "--orphan=feat/ccc-push", "../ccc-push"],
            vec!["feat/ccc-push", "ccc-push"],
        ),
        // A trailing slash names the same worktree, and the name is the last part that is not empty.
        (
            vec!["worktree", "add", "-b", "feat/ccc-push", "../ccc-push/"],
            vec!["feat/ccc-push", "ccc-push"],
        ),
        // A branch that already exists is checked out, so the add names the path alone.
        (
            vec!["worktree", "add", "../cci-push", "feat/parse-the-config"],
            vec!["cci-push"],
        ),
        // A lock reason given as a separate word is not the path.
        (
            vec![
                "worktree",
                "add",
                "--lock",
                "--reason",
                "a reason",
                "../ccc-push",
            ],
            vec!["ccc-push"],
        ),
    ] {
        assert_eq!(names(values.as_slice(),), expected, "{values:?}");
    }
}

/// A `git worktree move` names the last part of its new path,
/// and nothing of the worktree it moves.
#[test]
fn a_worktree_move_names_its_new_path() {
    assert_eq!(
        names(&["worktree", "move", "../pi-short", "../pi-longer-name-here"],),
        vec!["pi-longer-name-here"]
    );
    assert_eq!(
        names(&[
            "worktree",
            "move",
            "--force",
            "../pi-short",
            "../pi-longer-name-here"
        ],),
        vec!["pi-longer-name-here"]
    );
}

/// Every command that makes no name answers nothing,
/// whatever names it reads.
#[test]
fn a_command_that_makes_no_name_answers_nothing() {
    for values in [
        vec!["branch", "--list"],
        vec!["branch", "-a"],
        vec!["branch", "-d", "feat/ccc-push"],
        vec!["branch", "-m", "feat/one", "feat/two"],
        vec!["switch", "main"],
        vec!["switch", "feat/ccc-push"],
        vec!["checkout", "feat/ccc-push"],
        vec!["checkout", "--", "feat/ccc-push"],
        vec!["worktree", "list"],
        vec!["worktree", "remove", "../ccc-push"],
        vec!["worktree", "prune"],
        vec!["worktree", "repair", "../ccc-push"],
        vec!["worktree", "lock", "../ccc-push"],
        vec!["worktree"],
        vec!["log", "--oneline"],
        vec![],
    ] {
        assert_eq!(
            names(values.as_slice(),),
            Vec::<String>::new(),
            "{values:?}"
        );
    }
}

/// A command Git itself would refuse makes no name either.
#[test]
fn a_region_git_refuses_makes_no_name() {
    for values in [
        // `--orphan` needs its value.
        vec!["worktree", "add", "--orphan"],
        // An option no table of `git branch` declares.
        vec!["branch", "--no-such-option", "feat/ccc-push"],
    ] {
        assert_eq!(
            names(values.as_slice(),),
            Vec::<String>::new(),
            "{values:?}"
        );
    }
}
