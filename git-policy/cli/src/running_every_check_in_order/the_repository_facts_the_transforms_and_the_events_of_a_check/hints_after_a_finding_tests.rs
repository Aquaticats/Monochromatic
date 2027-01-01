//! What:
//!  The guard that every finding code and every engine failure code carries a hint,
//! and the wording of the hints.
//! Why:
//!  A new code added without a hint would ship a block that leaves the next move to guesswork;
//! the exhaustive match makes adding a variant a compile error here until the new code is listed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const code of allCodes) expect(hintFor(code) ?? selfHinted(code)).toBeDefined();
//! ```

use super::{
    CommitCorrection,
    SELF_HINTED,
    finding_hint,
    manual_push_failure_hint,
};
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::BULK_ADD_CODE;
/// The hint of one engine-failure code,
/// which the missing-content cause answers with.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::engine_failure_hint;
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::dependent_version_policy::{
    DEPENDENT_VERSION_STALE_CODE,
    DEPENDENT_VERSION_UNSUPPORTED_CODE,
};
use crate::running_every_check_in_order::fixing_markdown_in_process::policy_markdown::{
    MARKDOWN_AUTOFIX_CODE,
    MARKDOWN_VIOLATION_CODE,
};
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::why_a_push_scope_is_unknown::ManualPushCause;
use crate::running_every_check_in_order::the_built_in_policies::policy_final_newline::FINAL_NEWLINE_CODE;
use crate::running_every_check_in_order::the_built_in_policies::policy_forbidden_strings_scan_outcomes::FORBIDDEN_STRING_CODE;
use crate::running_every_check_in_order::the_built_in_policies::policy_root_context::ROOT_CONTEXT_CODE;

/// Every finding code of every policy has a hint,
/// or its message carries its own and is listed as self-hinted,
///  whatever a commit does with the bytes it names.
#[test]
fn every_finding_code_has_a_hint_or_its_own() {
    let hinted: [(&str, &str); 15] = [
        ("add-explicit", BULK_ADD_CODE),
        ("final-newline", FINAL_NEWLINE_CODE),
        ("markdown/autofix", MARKDOWN_AUTOFIX_CODE),
        ("markdown/autofix", MARKDOWN_VIOLATION_CODE),
        ("mono/forbidden-root-context", ROOT_CONTEXT_CODE),
        ("mono/dependent-version-bump", DEPENDENT_VERSION_STALE_CODE),
        (
            "mono/dependent-version-bump",
            DEPENDENT_VERSION_UNSUPPORTED_CODE,
        ),
        ("mono/catalog-specifiers", "unsupported-manifest-format"),
        ("mono/catalog-specifiers", "invalid-manifest"),
        ("mono/catalog-specifiers", "malformed-section"),
        ("mono/catalog-specifiers", "duplicate-key"),
        ("mono/catalog-specifiers", "non-string-specifier"),
        ("mono/catalog-specifiers", "disallowed-specifier"),
        ("mono/catalog-specifiers", "missing-catalog-entry"),
        ("security/forbidden-strings", FORBIDDEN_STRING_CODE),
    ];
    for (policy, code) in hinted {
        // What: every answer a finding can carry about a commit, so a new case cannot print nothing.
        // Why:  the hint is chosen from that fact, and a case without words would leave the person guessing.
        //       Whether the finding offers a patch decides no wording: a lifecycle that may apply a correction
        //       reports the pass after it, which holds no such finding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const correction of [undefined, 'corrects-what-the-index-holds-unless-the-selection-is-read-only', 'corrects-what-nothing-has-staged-unless-the-selection-is-read-only', 'nothing-corrects-what-the-index-holds', 'nothing-corrects-what-a-commit-holds']) { /* ... */ }
        // ```
        for commit_correction in [
            None,
            Some(CommitCorrection::CorrectsWhatTheIndexHoldsUnlessTheSelectionIsReadOnly),
            Some(CommitCorrection::CorrectsWhatNothingHasStagedUnlessTheSelectionIsReadOnly),
            Some(CommitCorrection::NothingCorrectsWhatTheIndexHolds),
            Some(CommitCorrection::NothingCorrectsWhatACommitHolds),
        ] {
            let hint: &str = finding_hint(policy, code, commit_correction).unwrap_or_else(|| {
                panic!("{policy}/{code} (commit {commit_correction:?}) has no hint")
            });
            assert!(hint.starts_with("Hint: "), "{policy}/{code}: {hint}");
        }
    }
    for (policy, code) in SELF_HINTED {
        assert_eq!(
            finding_hint(policy, code, None),
            None,
            "{policy}/{code} would get two hints"
        );
    }
    assert_eq!(finding_hint("final-newline", "unknown", None), None);
}

/// Every place of the final-newline finding says what changes the bytes there,
///  and each says a step that works where it is printed.
#[test]
fn the_final_newline_hint_says_what_corrects_the_file() {
    let unless_the_selection_is_read_only: &str = finding_hint(
        "final-newline",
        FINAL_NEWLINE_CODE,
        Some(CommitCorrection::CorrectsWhatTheIndexHoldsUnlessTheSelectionIsReadOnly),
    )
    .expect("hint");
    let what_a_check_read: &str = finding_hint(
        "final-newline",
        FINAL_NEWLINE_CODE,
        Some(CommitCorrection::CorrectsWhatNothingHasStagedUnlessTheSelectionIsReadOnly),
    )
    .expect("hint");
    let when_the_index_holds_them: &str = finding_hint(
        "final-newline",
        FINAL_NEWLINE_CODE,
        Some(CommitCorrection::NothingCorrectsWhatTheIndexHolds),
    )
    .expect("hint");
    let when_a_commit_holds_them: &str = finding_hint(
        "final-newline",
        FINAL_NEWLINE_CODE,
        Some(CommitCorrection::NothingCorrectsWhatACommitHolds),
    )
    .expect("hint");
    // What: the place where a commit still corrects the bytes names the fix and the commit that takes them.
    // Why:  an `add` may be refused and stage nothing, so the fix and the staging after it lead (issue 6627's
    //       read, Low 3), and a commit corrects the ending only when its selection takes the bytes rather than
    //       recording them as they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(unlessReadOnly).toContain('git monochromatic-git-policy-cli fix -- <path>'); expect(unlessReadOnly).not.toContain('edit it');
    // ```
    assert!(
        unless_the_selection_is_read_only
            .contains("git monochromatic-git-policy-cli fix -- <path>"),
        "{unless_the_selection_is_read_only}"
    );
    assert!(
        !unless_the_selection_is_read_only.contains("edit it"),
        "{unless_the_selection_is_read_only}"
    );
    assert!(
        unless_the_selection_is_read_only.starts_with(
            "Hint: to correct the ending now, run `git monochromatic-git-policy-cli fix -- <path>`"
        ),
        "{unless_the_selection_is_read_only}"
    );
    assert!(
        unless_the_selection_is_read_only.contains("then stage the file with `git add -- <path>`"),
        "{unless_the_selection_is_read_only}"
    );
    assert!(
        unless_the_selection_is_read_only
            .contains("a commit whose selection is read-only (`-p`, `-i` or `--include`) records"),
        "{unless_the_selection_is_read_only}"
    );
    // What: the commit the hint names is one this wrapper accepts, and it is named as a command.
    // Why:  a commit that names no path is refused (`commit-only/pathspec-required`), so "a plain commit" named
    //       a form a person cannot use (issue 6627's read, Low 4).
    assert!(
        unless_the_selection_is_read_only.contains("`git commit -- <path>`"),
        "{unless_the_selection_is_read_only}"
    );
    assert!(
        !unless_the_selection_is_read_only.contains("plain commit"),
        "{unless_the_selection_is_read_only}"
    );
    // What: a lifecycle whose bytes nothing corrects tells the person to edit the file, and names the step after it.
    // Why:  an `add` was told to edit a file the next commit corrected, which is issue 6627, and a push was told
    //       to stage bytes it had already recorded.
    assert!(
        when_the_index_holds_them
            .contains("edit it so it ends with exactly one newline, then stage it again"),
        "{when_the_index_holds_them}"
    );
    assert!(
        !when_the_index_holds_them.contains("corrects the ending"),
        "{when_the_index_holds_them}"
    );
    assert!(
        when_a_commit_holds_them.contains(
            "edit the file so it ends with exactly one newline, then commit the correction"
        ),
        "{when_a_commit_holds_them}"
    );
    assert!(
        !when_a_commit_holds_them.contains("corrects the ending"),
        "{when_a_commit_holds_them}"
    );
    assert!(
        !when_a_commit_holds_them.contains("stage it again"),
        "{when_a_commit_holds_them}"
    );
    // What: the three answers that tell the person a step are different sentences, so nothing printed reads as
    //       another place's promise.
    // Why:  one text reused would tell a person the wrong thing at one of the lifecycles, and the direct check's
    //       text said an index already held bytes it had staged nowhere (the alpha.53 behaviour read's L5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(new Set([unlessReadOnly, whatACheckRead, index, commit])).toHaveLength(4);
    // ```
    // What: the direct check's steps are the same two and its reason is not the index's.
    // Why:  a check stages nothing, so an index that holds the bytes is no reason to say there.
    assert!(
        what_a_check_read.contains("this check staged nothing"),
        "{what_a_check_read}"
    );
    assert!(
        what_a_check_read.contains("`git add -- <path>`")
            && what_a_check_read.contains("`git commit -- <path>`"),
        "{what_a_check_read}"
    );
    assert!(
        !what_a_check_read.contains("an index that already holds these bytes"),
        "{what_a_check_read}"
    );
    let distinct: [&str; 4] = [
        unless_the_selection_is_read_only,
        what_a_check_read,
        when_the_index_holds_them,
        when_a_commit_holds_them,
    ];
    for (position, hint) in distinct.iter().enumerate() {
        for other in distinct.iter().skip(position + 1) {
            assert_ne!(hint, other);
        }
    }
    assert_eq!(
        when_the_index_holds_them,
        finding_hint("final-newline", FINAL_NEWLINE_CODE, None).expect("hint")
    );
}

/// Every cause of a manual-push discovery failure is listed here,
/// so a new cause cannot be added without a decision about its hint.
fn every_manual_push_cause() -> Vec<ManualPushCause> {
    let mut all: Vec<ManualPushCause> = Vec::new();
    for cause in [
        ManualPushCause::ContentMissing,
        ManualPushCause::RemoteMoved,
        ManualPushCause::RemoteUnreachable,
        ManualPushCause::GitNotStarted,
        ManualPushCause::GitSilent,
        ManualPushCause::UnexpectedOutput,
        ManualPushCause::UnsupportedObject,
        ManualPushCause::SelfExplained,
    ] {
        // An exhaustive match: a new variant fails to compile until it is listed above.
        match cause {
            ManualPushCause::ContentMissing
            | ManualPushCause::RemoteMoved
            | ManualPushCause::RemoteUnreachable
            | ManualPushCause::GitNotStarted
            | ManualPushCause::GitSilent
            | ManualPushCause::UnexpectedOutput
            | ManualPushCause::UnsupportedObject
            | ManualPushCause::SelfExplained => all.push(cause),
        }
    }
    return all;
}

/// Each cause of a manual-push discovery failure has its own hint,
/// except the one whose message says what to do,
/// and only the missing-content cause keeps the hint of the `content-unavailable` code.
#[test]
fn each_manual_push_cause_has_its_own_hint() {
    let by_code: &str = engine_failure_hint("content-unavailable").expect("the code's hint");
    let mut seen: Vec<&str> = Vec::new();
    for cause in every_manual_push_cause() {
        let hint: Option<&str> = manual_push_failure_hint(cause);
        match cause {
            ManualPushCause::SelfExplained => assert_eq!(hint, None, "{cause:?}"),
            ManualPushCause::ContentMissing => assert_eq!(hint, Some(by_code)),
            ManualPushCause::RemoteMoved
            | ManualPushCause::RemoteUnreachable
            | ManualPushCause::GitNotStarted
            | ManualPushCause::GitSilent
            | ManualPushCause::UnexpectedOutput
            | ManualPushCause::UnsupportedObject => {
                let text: &str = hint.unwrap_or_else(|| panic!("{cause:?} has no hint"));
                assert!(text.starts_with("Hint: "), "{cause:?}: {text}");
                assert_ne!(
                    text, by_code,
                    "{cause:?} must not claim that content is missing"
                );
                assert!(
                    !seen.contains(&text),
                    "{cause:?} repeats another cause's hint: {text}"
                );
                seen.push(text);
            }
        }
    }
}

/// The remedy each hint names is the one for its cause:
/// run again,
/// check the network and credentials,
/// run Git's own dry run,
/// report the defect with the Git version,
/// push a commit.
#[test]
fn each_hint_names_the_remedy_of_its_cause() {
    let hint = |cause: ManualPushCause| -> &'static str {
        return manual_push_failure_hint(cause).expect("a hint");
    };
    assert!(hint(ManualPushCause::RemoteMoved).contains("again"));
    assert!(
        hint(ManualPushCause::RemoteUnreachable).contains("credentials")
            && hint(ManualPushCause::RemoteUnreachable).contains("ls-remote")
    );
    assert!(hint(ManualPushCause::GitNotStarted).contains("installation"));
    assert!(hint(ManualPushCause::GitSilent).contains("--dry-run"));
    assert!(hint(ManualPushCause::UnexpectedOutput).contains("git --version"));
    assert!(hint(ManualPushCause::UnsupportedObject).contains("commit"));
}
