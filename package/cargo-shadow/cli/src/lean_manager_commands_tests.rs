//! The tests of the reload-free manager commands:
//! the three answers of the lingering question,
//! and the one sentence a person reads when the manager keeps the older copy of the service.

use crate::lean_manager_commands::{
    LingeringAnswer,
    RELOAD_RECORD_PATH,
    the_service_runs_with_the_older_words,
    when_the_manager_next_reads_its_unit_files,
};

/// A hand-written held-unit line in the manager's list-units shape,
/// named by this package's unit.
/// No capture of this unit exists in the repository;
/// the shape is the one
/// `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md` captures for the plugin unit.
const HELD_LINE: &str = "cargo-shadow-lean.service loaded active running Remove build folders continuously (cargo-shadow lean run)";

#[test]
fn a_lingering_account_reads_the_file_at_the_next_boot_only() {
    assert_eq!(
        when_the_manager_next_reads_its_unit_files(LingeringAnswer::Yes),
        "the next boot"
    );
}

#[test]
fn an_account_that_does_not_linger_also_reads_the_file_at_the_next_login() {
    let words: &str = when_the_manager_next_reads_its_unit_files(LingeringAnswer::No);
    assert!(words.contains("the next login after every session of this account has ended"));
    assert!(words.contains("the next boot"));
}

#[test]
fn an_unreadable_lingering_answer_names_both_cases_and_says_it_did_not_answer() {
    let words: &str = when_the_manager_next_reads_its_unit_files(LingeringAnswer::Unreadable);
    assert!(words.contains("this account does not linger"));
    assert!(words.contains("this machine would not say whether it does"));
}

#[test]
fn the_older_words_sentence_names_the_held_line_when_the_file_counts_and_the_reload_record() {
    let held: Vec<String> = vec![String::from(HELD_LINE)];
    let sentence: String = the_service_runs_with_the_older_words(&held, LingeringAnswer::Yes);
    assert!(
        sentence.contains("OLDER words the manager holds"),
        "{sentence}"
    );
    assert!(sentence.contains(HELD_LINE), "{sentence}");
    assert!(sentence.contains("which is the next boot"), "{sentence}");
    assert!(
        sentence.contains("systemctl --user daemon-reload"),
        "{sentence}"
    );
    assert!(sentence.contains(RELOAD_RECORD_PATH), "{sentence}");
    assert!(!sentence.contains("login"), "{sentence}");
}

#[test]
fn the_older_words_sentence_names_the_login_for_an_account_that_does_not_linger() {
    let held: Vec<String> = vec![String::from(HELD_LINE)];
    let sentence: String = the_service_runs_with_the_older_words(&held, LingeringAnswer::No);
    assert!(
        sentence.contains("the next login after every session of this account has ended"),
        "{sentence}"
    );
    assert!(sentence.contains(RELOAD_RECORD_PATH), "{sentence}");
}
