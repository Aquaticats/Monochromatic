//! What:
//!  The controls of the name-description check itself:
//!  the finding code,
//!  a refused command,
//!  and every command it must leave alone.
//! Why:
//!  The policy's promise is about a command line,
//!  so the check is asked with the arguments the engine hands it,
//!  and a command that only reads a name must answer "nothing found".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkNameDescription(['worktree', 'add', '-b', 'feat/ccc-push', '../ok-name'])).toEqual(aFinding);
//! ```

/// The check,
/// its code and the answers it gives.
use super::{
    NAME_DESCRIPTION_CODE,
    check_name_description,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;

/// The one finding of a refused command,
/// as a readable pair of its code and its sentence.
fn refusal(values: &[&str]) -> (String, String) {
    // What: `check_name_description` is asked with the arguments as the engine hands them over.
    // Why:  This control is about the sentence and the code a person meets, not about the engine's events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = checkNameDescription(osArguments(values));
    // ```
    let outcome: PolicyOutcome = check_name_description(os_arguments(values).as_slice());
    let PolicyOutcome::Findings(findings) = outcome else {
        panic!("{values:?} answered no findings list");
    };
    assert_eq!(
        findings.len(),
        1,
        "{values:?} answered {} findings",
        findings.len()
    );
    let finding = &findings[0];
    assert_eq!(finding.code, NAME_DESCRIPTION_CODE, "{values:?}");
    assert!(finding.path.is_none(), "{values:?} names a path");
    return (finding.code.to_string(), finding.message.clone());
}

/// Whether one command line is refused,
/// for the commands that make no name.
fn passes(values: &[&str]) -> bool {
    return matches!(
        check_name_description(os_arguments(values).as_slice(),),
        PolicyOutcome::Findings(ref findings) if findings.is_empty()
    );
}

/// The finding's code is the policy's own name for what it found.
#[test]
fn the_finding_code_names_the_finding() {
    assert_eq!(NAME_DESCRIPTION_CODE, "non-descriptive-name");
}

/// A worktree add whose branch is a short form is refused,
/// and the sentence names that branch.
#[test]
fn a_short_branch_name_is_refused_with_its_own_name() {
    // The path on its own would pass, so the refusal is about the branch.
    let (code, message): (String, String) = refusal(&[
        "worktree",
        "add",
        "-b",
        "feat/ccc-push",
        "../feat-ccc-push-retries-on-timeout",
    ]);
    assert_eq!(code, "non-descriptive-name");
    assert!(message.contains("`feat/ccc-push`"), "{message}");
}

/// A worktree path whose last part is a short form is refused,
/// and the branch's name is not blamed.
#[test]
fn a_short_worktree_name_is_refused() {
    let (_, message): (String, String) = refusal(&[
        "worktree",
        "add",
        "-b",
        "feat/parse-the-config-file-before-the-merge",
        "../wip",
    ]);
    assert!(message.contains("`wip`"), "{message}");
}

/// The commands that only read a name,
/// and the names that already exist,
/// answer nothing found.
#[test]
fn a_read_command_makes_no_name() {
    for values in [
        vec!["branch", "--list"],
        vec!["branch", "-a"],
        vec!["worktree", "list"],
        vec!["worktree", "remove", "../wip"],
        vec!["worktree", "prune"],
        vec!["switch", "main"],
        vec!["switch", "existing-short"],
        vec!["checkout", "existing-short"],
        vec!["log", "--oneline"],
        vec!["status", "--porcelain=v1"],
    ] {
        assert!(passes(values.as_slice(),), "{values:?}");
    }
}

/// A branch-creating command is refused for the name it creates,
/// whichever spelling created it.
#[test]
fn every_explicit_creation_is_judged() {
    for values in [
        vec!["branch", "feat/ccc-push"],
        vec!["checkout", "-b", "feat/ccc-push"],
        vec!["switch", "-c", "feat/ccc-push"],
        vec!["switch", "-C", "feat/ccc-push"],
        vec!["checkout", "--orphan", "feat/ccc-push"],
        // A copy's second name is the new one.
        vec![
            "branch",
            "-c",
            "feat/parse-the-config-file-before-the-merge",
            "feat/ccc-push",
        ],
    ] {
        let (_, message): (String, String) = refusal(values.as_slice());
        assert!(message.contains("`feat/ccc-push`"), "{values:?}: {message}");
    }
}

/// A command whose created name describes its work answers nothing found.
#[test]
fn a_descriptive_name_passes() {
    for values in [
        vec!["branch", "feat/git-policy-cli-btrfs-worktree-add"],
        vec![
            "switch",
            "-c",
            "feat/parse-the-config-file-before-the-merge",
        ],
        vec![
            "worktree",
            "add",
            "-b",
            "feat/parse-the-config-file",
            "../parse-the-config-file",
        ],
        vec![
            "worktree",
            "move",
            "../pi-short",
            "../pi-a-fix-of-the-fix-of-the-parser",
        ],
        // The two exempt names pass whichever command makes them.
        vec!["branch", "main"],
        vec![
            "worktree",
            "add",
            "-b",
            "changeset-release/main",
            // The worktree's own name must pass on its own: only the two branch names are exempt.
            "../the-release-branch-of-the-bot",
        ],
    ] {
        assert!(passes(values.as_slice(),), "{values:?}");
    }
}
