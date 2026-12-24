//! Sidecar unit controls for the gate test filter.

use super::{
    ACCEPTED_GATE_OPTIONS,
    GateTestFilter,
    SuiteCommandChoice,
    TEST_FILTER_OPTION,
    gate_test_filter_of,
    suite_command_of,
    unknown_option_refusal,
};

/// Own the borrowed fixture words.
fn words(input: &[&str]) -> Vec<String> {
    return input
        .iter()
        .map(|word| return (*word).to_string())
        .collect();
}

/// A filter and its adjacent unknown option are kept apart and in order.
#[test]
fn reads_filter_and_unknown_pairs() {
    let options: Vec<String> = words(&[
        TEST_FILTER_OPTION,
        "the-first",
        "--unknown",
        "its-value",
        TEST_FILTER_OPTION,
        "the-last",
    ]);
    let parsed: GateTestFilter = gate_test_filter_of(options.as_slice()).expect("filter line");
    assert_eq!(parsed.filter.as_deref(), Some("the-last"));
    assert_eq!(parsed.unknown, vec!["--unknown", "its-value"]);
    let absent: GateTestFilter = gate_test_filter_of(&[]).expect("absent filter");
    assert_eq!(absent.filter, None);
    assert!(absent.unknown.is_empty());
}

/// Missing and empty filter values are refused,
/// and every repeat is checked.
#[test]
fn refuses_missing_and_empty_filters() {
    let missing: Vec<String> = words(&[TEST_FILTER_OPTION]);
    let missing_error = gate_test_filter_of(missing.as_slice()).expect_err("missing refused");
    assert_eq!(missing_error.name(), "NativeVerificationError");
    assert!(missing_error.message().contains(TEST_FILTER_OPTION));
    let empty: Vec<String> = words(&[TEST_FILTER_OPTION, ""]);
    assert!(
        gate_test_filter_of(empty.as_slice())
            .expect_err("empty refused")
            .message()
            .contains("empty test name filter")
    );
    let repeated: Vec<String> = words(&[TEST_FILTER_OPTION, "first", TEST_FILTER_OPTION, ""]);
    assert!(
        gate_test_filter_of(repeated.as_slice())
            .expect_err("earlier repeat checked")
            .message()
            .contains("empty test name filter")
    );
}

/// The unknown option refusal names the accepted grammar and the unknown words.
#[test]
fn unknown_option_refusal_names_the_grammar() {
    let unknown: Vec<String> = words(&["--unknown", "its-value"]);
    let sentence: String = unknown_option_refusal(unknown.as_slice());
    assert!(sentence.contains("--unknown its-value"));
    assert!(sentence.contains(ACCEPTED_GATE_OPTIONS));
    assert!(sentence.contains(TEST_FILTER_OPTION));
}

/// The suite command adds one filter word after the image run words.
#[test]
fn suite_command_adds_the_filter_as_one_word() {
    assert!(
        suite_command_of(&SuiteCommandChoice {
            filter: None
        })
        .is_empty()
    );
    let filter_with_shell = "a control's \"name\"; $HOME\nsecond line";
    let words_out: Vec<String> = suite_command_of(&SuiteCommandChoice {
        filter: Some(filter_with_shell),
    });
    assert_eq!(
        words_out.last().map(|word| return word.as_str()),
        Some(filter_with_shell)
    );
    let prefix_len: usize = words_out.len() - 1;
    let run_words = crate::container_image_containerfile::RUN_ARGUMENTS;
    assert_eq!(prefix_len, run_words.len());
    for (index, argument) in run_words.iter().enumerate() {
        assert_eq!(words_out[index], *argument);
    }
}
