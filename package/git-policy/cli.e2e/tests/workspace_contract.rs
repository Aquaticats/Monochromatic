//! Verify the test harness can never be selected for publication as a second Git executable.
//! The Cargo workspace must stay independent of every ancestor manifest.

use monochromatic_empty_home as _;

#[test]
fn the_verification_workspace_is_private_and_independent() {
    let package: toml::Value =
        toml::from_str(include_str!("../Cargo.toml")).expect("the sidecar manifest is TOML");
    assert_eq!(package["package"]["publish"].as_bool(), Some(false));
    assert!(package["workspace"].is_table());
}

/// The helper must call the exact Git wrapper release it was built with.
#[test]
fn the_service_words_use_the_same_shipped_command() {
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
    use git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS;
    assert_eq!(SERVICE_WORDS.first(), Some(&COMMAND_WORD.current));
}
