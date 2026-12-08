//! What:
//!  The verdict controls of issue 574:
//!  a short form is refused,
//!  a name of the kind this repository writes passes,
//!  a long name that repeats a word passes,
//!  and the two names the owner's answer exempts pass by that exemption.
//! Why:
//!  These are the four readings the owner's answer of 2026-12-04 chose,
//!  and each fails a policy that matched pieces of a name against words,
//!  dropped the exemption,
//!  or kept the repetition test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(judgeName('feat/ccc-push')).toBe('shortNamespacedTail');
//! ```

/// The verdict and the exemption this control covers.
use super::{
    NameDescriptionVerdict,
    is_exempt_name,
    judge_name,
};

/// A name whose namespace tail is shorter than the rule's floor is refused for that tail.
#[test]
fn a_short_form_after_a_namespace_is_refused() {
    // What: `feat/ccc-push` is the name issue 574 quotes, and its tail is the two words `ccc` and `push`.
    // Why:  A policy that matched words would need a list to refuse it; this one refuses it by shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(judgeName('feat/ccc-push')).toBe('shortNamespacedTail');
    // ```
    assert_eq!(
        judge_name("feat/ccc-push",),
        NameDescriptionVerdict::ShortNamespacedTail
    );
    // A tail of one word is refused the same way, and a bare abbreviation with no namespace for another reason.
    assert_eq!(
        judge_name("fix/gh009",),
        NameDescriptionVerdict::TooFewWords
    );
    assert_eq!(judge_name("wip",), NameDescriptionVerdict::TooFewWords);
}

/// A name of the kind this repository writes passes.
#[test]
fn a_descriptive_name_of_this_repository_passes() {
    for name in [
        "feat/git-policy-cli-btrfs-worktree-add",
        "fix/git-policy-cli-the-lines-a-merge-prints-beside-an-open-merge",
        "docs/decision-form-only-prose-and-moved-path-notes",
        "pi-git-policy-cli-issue-574-a-branch-or-worktree-name-is-judged-by-its-structure",
        // The owner's answer accepts this one: an abbreviation nobody can expand passes when the name around it is
        // long enough.
        "feat/ccc-push-retries-on-timeout",
    ] {
        assert_eq!(
            judge_name(name,),
            NameDescriptionVerdict::Descriptive,
            "{name}"
        );
    }
}

/// The repetition test is left out,
/// so a long name that says a word twice passes.
#[test]
fn a_long_name_that_repeats_a_word_passes() {
    assert_eq!(
        judge_name("fix/a-fix-of-the-fix-of-the-parser",),
        NameDescriptionVerdict::Descriptive
    );
    // Left out is not set aside: every test below repetition still judges the name, and this one's tail is too short.
    assert_eq!(
        judge_name("my-namespace/push-push",),
        NameDescriptionVerdict::ShortNamespacedTail
    );
}

/// The two names the owner's answer exempts pass however they are written.
#[test]
fn the_two_exempt_names_pass_by_name() {
    for name in ["main", "changeset-release/main"] {
        assert!(is_exempt_name(name,), "{name}");
        assert_eq!(
            judge_name(name,),
            NameDescriptionVerdict::Descriptive,
            "{name}"
        );
    }
    // A near miss is not exempt: the exemption names two names and nothing else.
    for name in ["main-2", "changeset-release", "origin/main", "Main"] {
        assert!(!is_exempt_name(name,), "{name}");
    }
}

/// Every branch after repetition has a representative that reaches it,
/// so no branch is dead code.
#[test]
fn every_test_that_is_left_in_is_reachable() {
    for (name, verdict) in [
        ("meow", NameDescriptionVerdict::TooFewWords),
        ("STATE IS UNKNOWN", NameDescriptionVerdict::AllUppercase),
        (
            "runWithContext",
            NameDescriptionVerdict::BareCamelIdentifier,
        ),
        ("tsdoc/no-tag", NameDescriptionVerdict::ShortNamespacedTail),
        (
            "no refs here",
            NameDescriptionVerdict::StartsWithNoWithoutMarker,
        ),
        (
            "not-a-data-row",
            NameDescriptionVerdict::StartsWithNotWithoutMarker,
        ),
        (
            "plain old value",
            NameDescriptionVerdict::ShortPhraseLacksSpecificityMarker,
        ),
        ("github token expired", NameDescriptionVerdict::Descriptive),
    ] {
        assert_eq!(judge_name(name,), verdict, "{name}");
    }
}
