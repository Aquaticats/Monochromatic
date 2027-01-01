//! What:
//!  Which guarded forms move a submodule's worktree,
//!  and what each spelling of the option says about it.
//! Why:
//!  The guard reads the work inside a submodule only for the forms that would replace it,
//!  so a form read the wrong way either asks a question for nothing
//!  or lets a submodule's tracked edit go with no refusal.
//!  Each expectation is Git's own behaviour,
//!  measured with Git 2.56.1 in throwaway repositories holding a
//!  submodule whose worktree carried a tracked edit and whose `submodule.sub.ignore` was `all`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(recursionIntoSubmodules('ResetHard', ['--hard', '--recurse-submodules', 'topic'])).toBe('asked');
//! ```

use super::{
    RecursionIntoSubmodules,
    recursion_into_submodules,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use std::ffi::OsString;

/// What:
///  One region as the tokens the guard reads it as.
/// Why:
///  The rule reads the tokens after the command word,
///  never the whole command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const region = ['--hard', 'topic'].map((one) => Buffer.from(one));
/// ```
fn region_of(words: &[&str]) -> Vec<OsString> {
    let mut region: Vec<OsString> = Vec::<OsString>::with_capacity(words.len());
    for word in words {
        region.push(OsString::from(*word));
    }
    return region;
}

/// What:
///  The five forms Git recurses into submodules for,
///  each asked with no option in its region.
/// Why:
///  A silent region leaves the answer to `submodule.recurse`,
///  which only a Git question can read,
///  so each of them must answer `Silent` and not `Offered`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recursionIntoSubmodules('ReadTree', ['--reset', '-u', 'topic'])).toBe('silent');
/// ```
#[test]
fn a_silent_region_leaves_the_answer_to_the_configuration() {
    for (command, words) in [
        (GuardedCommand::CheckoutPaths, vec!["topic"]),
        (
            GuardedCommand::SwitchForce,
            vec!["--discard-changes", "topic"],
        ),
        (GuardedCommand::ResetHard, vec!["--hard", "topic"]),
        (GuardedCommand::ReadTree, vec!["--reset", "-u", "topic"]),
        (GuardedCommand::RestoreWorktree, vec!["--", "sub"]),
    ] {
        assert_eq!(
            recursion_into_submodules(command, region_of(words.as_slice()).as_slice()),
            RecursionIntoSubmodules::Silent,
            "{command:?}"
        );
    }
}

/// What:
///  Each spelling that asks Git to recurse answers `Asked`,
///  and each spelling that turns it off answers `Offered`.
/// Why:
///  Measured with Git 2.56.1:
///  `--recurse-submodules` and `--recurse-submodules=yes` replaced the submodule's tracked edit,
///  while `--no-recurse-submodules` and `--recurse-submodules=no` left it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recursionIntoSubmodules('ResetHard', ['--hard', '--recurse-submodules=no', 'topic'])).toBe('offered');
/// ```
#[test]
fn each_spelling_of_the_option_answers_what_it_asks_for() {
    for command in [
        GuardedCommand::CheckoutPaths,
        GuardedCommand::SwitchForce,
        GuardedCommand::ResetHard,
        GuardedCommand::ReadTree,
    ] {
        for asked in [
            "--recurse-submodules",
            "--recurse-submodules=yes",
            "--recurse-submodules=true",
        ] {
            assert_eq!(
                recursion_into_submodules(command, region_of(&[asked, "topic"]).as_slice()),
                RecursionIntoSubmodules::Asked,
                "{command:?} {asked}"
            );
        }
        for offered in [
            "--no-recurse-submodules",
            "--recurse-submodules=no",
            "--recurse-submodules=false",
        ] {
            assert_eq!(
                recursion_into_submodules(command, region_of(&[offered, "topic"]).as_slice()),
                RecursionIntoSubmodules::Offered,
                "{command:?} {offered}"
            );
        }
    }
    // The last spelling wins, as Git applies it.
    assert_eq!(
        recursion_into_submodules(
            GuardedCommand::ResetHard,
            region_of(&[
                "--hard",
                "--recurse-submodules",
                "--no-recurse-submodules",
                "topic"
            ])
            .as_slice()
        ),
        RecursionIntoSubmodules::Offered
    );
    // `git restore` has no table here, and its own long option is read the same way.
    for asked in ["--recurse-submodules", "--recurse-submodules=yes"] {
        assert_eq!(
            recursion_into_submodules(
                GuardedCommand::RestoreWorktree,
                region_of(&[asked, "--", "sub"]).as_slice()
            ),
            RecursionIntoSubmodules::Asked,
            "{asked}"
        );
    }
    assert_eq!(
        recursion_into_submodules(
            GuardedCommand::RestoreWorktree,
            region_of(&["--no-recurse-submodules", "--", "sub"]).as_slice()
        ),
        RecursionIntoSubmodules::Offered
    );
    assert_eq!(
        recursion_into_submodules(
            GuardedCommand::RestoreWorktree,
            region_of(&["--", "--recurse-submodules"]).as_slice()
        ),
        RecursionIntoSubmodules::Silent
    );
}

/// What:
///  Every form that cannot reach a submodule answers `NotThisForm`,
///  whatever its region holds.
/// Why:
///  A clean deletes untracked and ignored files of the outer worktree,
///  a stash and an abort write none of a submodule's worktree,
///  the two forms that move `HEAD` make Git itself refuse a submodule it would have to rewrite,
///  and `mv`,
///  `rm` and `checkout-index` name their own paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recursionIntoSubmodules('Clean', ['-fd', '--recurse-submodules'])).toBe('not-this-form');
/// ```
#[test]
fn a_form_that_cannot_reach_a_submodule_answers_so() {
    for command in [
        GuardedCommand::Stash,
        GuardedCommand::StashDrop,
        GuardedCommand::Clean,
        GuardedCommand::CleanIgnored,
        GuardedCommand::CleanIgnoredOnly,
        GuardedCommand::ResetMixed,
        GuardedCommand::RestoreStaged,
        GuardedCommand::CheckoutMove,
        GuardedCommand::SwitchMove,
        GuardedCommand::Remove,
        GuardedCommand::Move,
        GuardedCommand::CheckoutIndex,
        GuardedCommand::AbortMerge,
        GuardedCommand::AbortRebase,
        GuardedCommand::AbortPick,
        GuardedCommand::AbortAm,
        GuardedCommand::SkipRebase,
        GuardedCommand::SkipPick,
        GuardedCommand::SkipAm,
    ] {
        assert_eq!(
            recursion_into_submodules(
                command,
                region_of(&["--recurse-submodules", "--hard", "topic"]).as_slice()
            ),
            RecursionIntoSubmodules::NotThisForm,
            "{command:?}"
        );
    }
}

/// What:
///  A region the form's own table cannot read answers `NotThisForm`,
///  because Git refuses such a region and moves nothing.
/// Why:
///  A guard that answered `Asked` for a region Git refuses would refuse a command that discards nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recursionIntoSubmodules('ReadTree', ['--no-such-option'])).toBe('not-this-form');
/// ```
#[test]
fn a_region_git_refuses_answers_that_this_form_reaches_no_submodule() {
    assert_eq!(
        recursion_into_submodules(
            GuardedCommand::ReadTree,
            region_of(&["--no-such-option", "--recurse-submodules"]).as_slice()
        ),
        RecursionIntoSubmodules::NotThisForm
    );
}
