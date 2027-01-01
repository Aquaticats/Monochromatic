//! Controls for what the branch shows once the commit service went silent.

use super::*;

/// What:
///  The branch is read once before the silence message,
/// so the message states what it shows.
/// Why:
///   The 2026-11-09T07:44:20Z incident printed "it is not known whether the commit was made"
/// while the service still held the commit and landed it 73 s later.
/// One bounded read of the branch turns that into a fact and waits for nothing.
#[test]
fn what_the_branch_shows_is_read_from_the_branch() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().as_path(),
            "service-commit-branch-shows",
        );
    let made: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(root.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_string();
    let other: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(root.as_path(), &["rev-parse", "HEAD~0"])
            .trim()
            .to_string();
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    // An object that is not there at all: Git answers 128, which is neither "yes" nor "no", so nothing is claimed.
    let at_the_commit: WhatTheBranchShows = what_the_branch_shows(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        made.as_str(),
    );
    let no_such_commit: WhatTheBranchShows = what_the_branch_shows(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        "0000000000000000000000000000000000000000",
    );
    let no_such_branch: WhatTheBranchShows = what_the_branch_shows(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/absent"),
        other.as_str(),
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        at_the_commit,
        WhatTheBranchShows::Made,
        "the branch holds the commit this command prepared"
    );
    assert_eq!(
        no_such_commit,
        WhatTheBranchShows::Unread,
        "a commit that is not there is not a fact either way"
    );
    assert_eq!(
        no_such_branch,
        WhatTheBranchShows::Unread,
        "a branch that cannot be read is not a fact either way"
    );
}

/// What:
///  A commit a later commit sits on top of was still made by this command.
/// Why:
///   Finding 5 of the third review:
/// the service can land the prepared commit and a concurrent command then advances the branch,
/// so the tip differs although the prepared commit is in the branch's history.
/// Tip inequality establishes only that the prepared commit is not the tip.
#[test]
fn a_commit_a_later_commit_sits_on_top_of_was_made() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().as_path(),
            "service-branch-shows-on-top",
        );
    let earlier: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(root.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_string();
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        root.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=later"],
    );
    let later: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(root.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_string();
    let off_the_branch: String = {
        // A commit that is not on the branch at all.
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
            root.as_path(),
            &["checkout", "--quiet", "--detach", "HEAD~1"],
        );
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
            root.as_path(),
            &["commit", "--quiet", "--allow-empty", "--message=elsewhere"],
        );
        let made: String =
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(root.as_path(), &["rev-parse", "HEAD"])
                .trim()
                .to_string();
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
            root.as_path(),
            &["checkout", "--quiet", "main"],
        );
        made
    };
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let on_top: WhatTheBranchShows = what_the_branch_shows(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        earlier.as_str(),
    );
    let the_tip: WhatTheBranchShows = what_the_branch_shows(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        later.as_str(),
    );
    let elsewhere: WhatTheBranchShows = what_the_branch_shows(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        off_the_branch.as_str(),
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        on_top,
        WhatTheBranchShows::Made,
        "a commit the branch's tip sits on top of was made by this command"
    );
    assert_eq!(
        the_tip,
        WhatTheBranchShows::Made,
        "the tip itself is the commit this command prepared"
    );
    assert_eq!(
        elsewhere,
        WhatTheBranchShows::NotMade,
        "a commit the branch does not hold was not made by this command"
    );
}

/// The three answers say different things,
/// and the one that says the commit was made offers nothing to fix.
/// The words are the ones a give-up carries since the exchange with the service was bounded
/// (`what_the_wrapper_and_the_commit_helper_say_to_each_other/the_protocol_lines_and_the_sentence_of_each_failure/service_messages_of_a_service_that_stopped.rs`),
/// which say what did not answer and for how long before they say what the branch shows.
#[test]
fn the_silence_message_states_what_the_branch_shows() {
    let made: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::ServiceSilentAfterPreparing {
            shows: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::WhatTheBranchShows::Made,
        },
    );
    let not_made: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::ServiceSilentAfterPreparing {
            shows: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::WhatTheBranchShows::NotMade,
        },
    );
    let unread: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::ServiceSilentAfterPreparing {
            shows: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::WhatTheBranchShows::Unread,
        },
    );
    assert!(made.contains("The commit was made"), "{made}");
    assert!(
        !made.contains("not known"),
        "the answer that shows the commit was made claims no doubt: {made}"
    );
    assert!(
        made.contains("There is nothing to run"),
        "the answer that shows the commit was made offers nothing to run: {made}"
    );
    assert!(
        not_made.contains("this commit was not made by this command")
            && not_made.contains("may still land"),
        "{not_made}"
    );
    assert!(
        unread.contains("whether the commit was made is not known"),
        "{unread}"
    );
}

/// What:
///  A silence the branch shows as made is not a failure at all.
/// Why:
///   Finding 6 of the third review:
/// a commit that landed and was confirmed by the branch read still went down the failure path,
/// so the command exited nonzero and skipped the landing report and the handoff.
/// The owner's rule is that commits never fail.
#[test]
fn a_silence_the_branch_shows_as_made_is_not_a_failure() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().as_path(),
            "service-branch-shows-made",
        );
    let made: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(root.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_string();
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let at_the_commit: Option<
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = the_silent_service_after_a_prepare(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        Some(made.as_str()),
    );
    let elsewhere: Option<
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = the_silent_service_after_a_prepare(
        &context,
        root.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        Some("0000000000000000000000000000000000000000"),
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        at_the_commit.is_none(),
        "the command has nothing to report when the branch holds its commit"
    );
    assert!(
        elsewhere.is_some(),
        "a commit the branch does not show still has to be reported"
    );
}

/// What:
///  Where the service makes the commit itself the command has no commit to compare,
///  so a branch that still ends where the commit was prepared shows that it was not made,
///  and a branch that moved on shows nothing either way.
/// Why:
///  The command says by itself whether the commit landed (issue 7306).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(withNoCommit(tip).shows).toBe('notMade'); expect(withNoCommit(older).shows).toBe('unread');
/// ```
#[test]
fn a_branch_that_still_ends_at_the_base_shows_the_commit_was_not_made() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().as_path(),
            "service-branch-still-at-the-base",
        );
    let base: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(root.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_string();
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let main: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName =
        crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main");
    let unmoved: Option<ClientFailure> = the_silent_service_with_no_commit_to_look_for(
        &context,
        root.as_path(),
        &main,
        base.as_str(),
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        root.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=another"],
    );
    let moved: Option<ClientFailure> = the_silent_service_with_no_commit_to_look_for(
        &context,
        root.as_path(),
        &main,
        base.as_str(),
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        unmoved,
        Some(ClientFailure::ServiceSilentAfterPreparing {
            shows: WhatTheBranchShows::NotMade
        })
    );
    assert_eq!(
        moved,
        Some(ClientFailure::ServiceSilentAfterPreparing {
            shows: WhatTheBranchShows::Unread
        })
    );
}
