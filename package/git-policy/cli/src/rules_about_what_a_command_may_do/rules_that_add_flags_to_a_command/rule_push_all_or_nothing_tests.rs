//! What:
//!  Every `atomic-push.unit.test.ts` case,
//!  then the spellings the incumbent missed.
//! Why:
//!  Injecting `--atomic` over an explicit `--no-at` would override the caller's choice.
//!
//! `atomic-push.unit.test.ts` was deleted on 2026-10-13 in `642b6d72cb` with the TypeScript wrapper,
//!  and `git show 642b6d72cb^:package/git-policy/cli/src/rule/atomic-push.unit.test.ts` reads it there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(atomicPush(['push', 'origin', 'main'])).toEqual(['push', '--atomic', 'origin', 'main']);
//! ```

/// The decision under test,
///  its result type and the shared argument builder.
use super::atomic_push;
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{
    OptionError,
    OptionErrorKind,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::adding_words_to_a_command_line::ArgumentRewrite;

/// Decide with no wrapper flags.
fn decide(values: &[&str]) -> Result<ArgumentRewrite, OptionError> {
    return atomic_push(os_arguments(values).as_slice(), &[]);
}

/// The expected rewritten list.
fn rewritten(values: &[&str]) -> Result<ArgumentRewrite, OptionError> {
    return Ok(ArgumentRewrite::Rewritten(os_arguments(values)));
}

/// Ported:
///  "passes non-push commands through unchanged".
#[test]
fn passes_non_push_commands_through_unchanged() {
    for values in [
        vec!["status", "--short"],
        vec![],
        vec!["--version", "push"],
        vec!["-C", "push", "status"],
        vec!["--bogus", "push"],
        vec!["-c"],
    ] {
        assert_eq!(
            decide(values.as_slice()),
            Ok(ArgumentRewrite::Unchanged),
            "{values:?}"
        );
    }
}

/// Ported:
///  "injects --atomic immediately after push" and "preserves global options before
/// push".
#[test]
fn injects_atomic_immediately_after_push() {
    assert_eq!(
        decide(&["push", "origin", "main"]),
        rewritten(&["push", "--atomic", "origin", "main"])
    );
    assert_eq!(
        decide(&["-C", "/fixture/repo", "push", "origin", "main"]),
        rewritten(&["-C", "/fixture/repo", "push", "--atomic", "origin", "main"])
    );
    assert_eq!(decide(&["push"]), rewritten(&["push", "--atomic"]));
}

/// Ported:
///  "skips injection when --atomic is already present" and "... --no-atomic ...";
/// divergence:
///  the abbreviations Git accepts are choices too.
#[test]
fn skips_injection_when_the_caller_chose() {
    for values in [
        vec!["push", "--atomic", "origin", "main"],
        vec!["push", "--no-atomic", "origin", "main"],
        vec!["push", "origin", "--at"],
        vec!["push", "--no-at", "origin"],
    ] {
        assert_eq!(
            decide(values.as_slice()),
            Ok(ArgumentRewrite::Unchanged),
            "{values:?}"
        );
    }
}

/// Divergence:
///  `--atomic` as an option value or after `--` is not a choice.
#[test]
fn injects_when_atomic_is_only_a_value_or_a_refspec() {
    assert_eq!(
        decide(&["push", "-o", "--atomic", "origin"]),
        rewritten(&["push", "--atomic", "-o", "--atomic", "origin"])
    );
    assert_eq!(
        decide(&["push", "origin", "--", "--atomic"]),
        rewritten(&["push", "--atomic", "origin", "--", "--atomic"])
    );
}

/// A push Git refuses is reported;
///  other wrapper flags are tolerated and kept.
#[test]
fn reports_refusals_and_tolerates_wrapper_flags() {
    assert_eq!(
        decide(&["push", "--unknown"]),
        Err(OptionError {
            kind: OptionErrorKind::UnknownOption,
            token: 0
        })
    );
    assert_eq!(
        atomic_push(
            os_arguments(&["push", "--cli-git-keep-going", "origin"]).as_slice(),
            &[b"--cli-git-keep-going"]
        ),
        rewritten(&["push", "--atomic", "--cli-git-keep-going", "origin"])
    );
}
