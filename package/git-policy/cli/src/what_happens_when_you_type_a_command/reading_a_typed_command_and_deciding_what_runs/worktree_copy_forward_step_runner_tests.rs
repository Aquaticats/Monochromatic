//! Controls for the words the runner takes out before a rung's `--no-checkout`.

use super::take_out_the_checkout_words;
use std::ffi::OsString;

fn words(given: &[&str]) -> Vec<OsString> {
    return given.iter().map(OsString::from).collect();
}

#[test]
fn every_checkout_word_goes_and_nothing_else() {
    for (given, left) in [
        (
            vec!["worktree", "add", "--checkout", "topic", "--checko"],
            vec!["worktree", "add", "topic"],
        ),
        (
            vec![
                "worktree",
                "add",
                "--lock",
                "--reason",
                "--checkout",
                "topic",
            ],
            vec![
                "worktree",
                "add",
                "--lock",
                "--reason",
                "--checkout",
                "topic",
            ],
        ),
        (
            vec!["worktree", "add", "--no-track", "--", "--checkout"],
            vec!["worktree", "add", "--no-track", "--", "--checkout"],
        ),
    ] {
        let mut arguments: Vec<OsString> = words(given.as_slice());
        take_out_the_checkout_words(&mut arguments, 2);
        assert_eq!(arguments, words(left.as_slice()), "{given:?}");
    }
}
