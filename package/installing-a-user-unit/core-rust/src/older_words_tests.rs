//! The tests of the three answers of the lingering question,
//! and of the sentence a person reads when the manager keeps the older copy of a unit.

use crate::older_words::{
    LingeringAnswer,
    RELOAD_RECORD_PATH,
    WhatRuns,
    the_older_words_sentence,
    when_the_manager_next_reads_its_unit_files,
};

/// A hand-written stand-in for a held-unit line in the manager's list-units shape,
/// the one `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md` captures for the plugin unit.
const HELD_LINE: &str = "example.service loaded active running Example";

/// A program's three parts of the sentence.
const RUNS: WhatRuns<'static> = WhatRuns {
    now: "the service runs again, with the OLDER words the manager holds as it read them",
    consequence: "the work keeps running under those words",
    written: "the file this install wrote is read",
};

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
    let sentence: String = the_older_words_sentence(&RUNS, &held, LingeringAnswer::Yes);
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
    let sentence: String = the_older_words_sentence(&RUNS, &held, LingeringAnswer::No);
    assert!(
        sentence.contains("the next login after every session of this account has ended"),
        "{sentence}"
    );
    assert!(sentence.contains(RELOAD_RECORD_PATH), "{sentence}");
}
