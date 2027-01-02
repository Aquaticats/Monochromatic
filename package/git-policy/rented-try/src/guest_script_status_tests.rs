//! Sidecar tests for detached script status-line parsing.

use super::*;

#[test]
fn reads_a_status_line_whatever_status_it_carries() {
    assert!(ended_line_holds("DONE=0\n"));
    assert!(ended_line_holds("DONE=1\n"));
}

#[test]
fn reads_a_line_that_is_not_a_status_line_as_a_script_still_working() {
    assert!(!ended_line_holds("Compiling zbus\n"));
    assert!(!ended_line_holds(""));
}

#[test]
fn reads_the_digits_of_the_first_status_line() {
    assert_eq!(
        done_status_of("building\nDONE=1\nmore\n"),
        DoneStatus::Ended(String::from("1"))
    );
    assert_eq!(
        done_status_of("DONE=0\nDONE=1\n"),
        DoneStatus::Ended(String::from("0"))
    );
}

#[test]
fn reads_a_status_that_is_more_than_one_digit() {
    assert_eq!(
        done_status_of("DONE=17\n"),
        DoneStatus::Ended(String::from("17"))
    );
}

#[test]
fn answers_that_a_log_with_no_status_line_names_no_status() {
    assert_eq!(done_status_of("building\n"), DoneStatus::WithoutStatus);
    assert_eq!(done_status_of(""), DoneStatus::WithoutStatus);
}

#[test]
fn refuses_a_status_word_that_is_not_only_decimal_digits() {
    assert_eq!(done_status_of("DONE=x\n"), DoneStatus::WithoutStatus);
    assert_eq!(done_status_of("DONE=1x\n"), DoneStatus::WithoutStatus);
    assert_eq!(done_status_of("xDONE=1\n"), DoneStatus::WithoutStatus);
    assert_eq!(done_status_of("DONE=\n"), DoneStatus::WithoutStatus);
}

#[test]
fn reads_the_first_status_line_that_names_a_whole_number() {
    assert_eq!(
        done_status_of("DONE=0x1\nDONE=2\n"),
        DoneStatus::Ended(String::from("2"))
    );
}

#[test]
fn does_not_read_a_status_from_a_line_that_only_mentions_one() {
    assert_eq!(
        done_status_of("the script wrote DONE=0\n"),
        DoneStatus::WithoutStatus
    );
}

#[test]
fn step_start_status_constant_is_the_launcher_exit_value() {
    assert_eq!(STEP_START_NEVER_RECORDED_STATUS, 3);
}
