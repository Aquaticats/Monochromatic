//! Controls for which starts of `wfwc` wait for Enter before their window closes.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// Turns words into the arguments a program gets.
fn arguments(words: &[&str]) -> Vec<String> {
    return words.iter().map(|word| return word.to_string()).collect();
}

/// A double click gives no words,
/// and Installed apps gives `uninstall`:
/// both have a person who wants to read the end.
#[test]
fn a_person_can_read_the_end() {
    assert!(waits_before_its_window_closes(&arguments(&["wfwc.exe"])));
    assert!(waits_before_its_window_closes(&arguments(&[
        "wfwc.exe",
        "uninstall"
    ])));
}

/// With `--yes` nothing is asked,
/// so nothing waits for a key either.
#[test]
fn a_script_is_not_kept_waiting() {
    assert!(!waits_before_its_window_closes(&arguments(&[
        "wfwc.exe", "--yes"
    ])));
    assert!(!waits_before_its_window_closes(&arguments(&[
        "wfwc.exe",
        "uninstall",
        "--yes"
    ])));
}

/// The name of the program is no option,
/// whatever the file is called.
#[test]
fn the_name_of_the_program_does_not_count() {
    assert!(waits_before_its_window_closes(&arguments(&["--yes"])));
}
