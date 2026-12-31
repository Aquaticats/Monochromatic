use monochromatic_empty_home as _;

mod check_results_support;

use check_results_support::{
    read_fixture,
    scratch_dir,
    strings,
};
use git_policy_cli_container_tests::check_results_named_expectations::{
    ExpectedRanNames,
    missing_expected_names_of,
    suite_pass_records_of,
};
use git_policy_cli_container_tests::check_results_ran_what_it_says::{
    RanLines,
    ran_what_it_says_of_with_expected,
};
use serde_json::Value;
use std::fs;

/// Build the expected name record from one fixture input object.
fn expected_from_value(value: &Value) -> ExpectedRanNames {
    return ExpectedRanNames {
        suites: strings(&value["suites"]),
        tests: strings(&value["tests"]),
    };
}

/// Make a disposable package holding one unit test file and answer its root path.
fn package_with_one_file(prefix: &str) -> tempfile::TempDir {
    let scratch = scratch_dir(prefix);
    let package_directory: std::path::PathBuf = scratch.path().join("package").join("a");
    fs::create_dir_all(package_directory.as_path()).expect("fixture package folder is created");
    fs::write(
        package_directory.join("only.unit.test.ts"),
        "// fixture unit test file\n",
    )
    .expect("fixture unit test file is written");
    return scratch;
}

#[test]
fn missing_expected_names_match_every_captured_case() {
    let fixture: Value = read_fixture("named-expectations.json");
    let cases = fixture["cases"].as_array().expect("named cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let output: &str = input["output"].as_str().expect("output is text");
        let expected: ExpectedRanNames = expected_from_value(&input["expected"]);
        let missing: Vec<String> = missing_expected_names_of(output, &expected);
        assert_eq!(
            missing,
            strings(&test_case["expected"]["missing"]),
            "{name}"
        );
    }
}

#[test]
fn a_passing_run_with_every_expected_name_is_not_refused() {
    let scratch = package_with_one_file("named-expected-pass-");
    let root_string: String = scratch.path().to_string_lossy().into_owned();
    let output = "[info] [2026-12-21T00:00:00.000Z] [only] [PASS] a test (1ms)\n";
    let expected = ExpectedRanNames {
        suites: vec![String::from("only")],
        tests: vec![String::from("a test")],
    };
    let ran: RanLines = ran_what_it_says_of_with_expected(
        "//package/a:test.unit",
        output,
        root_string.as_str(),
        &expected,
    )
    .expect("expected names are checked");
    assert!(!ran.refused);
    assert_eq!(
        ran.lines,
        vec![String::from(
            "//package/a:test.unit: 1 unit test file, and 1 suite reported [PASS]"
        )]
    );
}

#[test]
fn a_passing_run_missing_an_expected_suite_or_test_is_refused() {
    let scratch = package_with_one_file("named-expected-missing-");
    let root_string: String = scratch.path().to_string_lossy().into_owned();
    let output = "[info] [2026-12-21T00:00:00.000Z] [only] [PASS] a test (1ms)\n";
    let expected = ExpectedRanNames {
        suites: vec![String::from("only"), String::from("missing suite")],
        tests: vec![String::from("a test"), String::from("missing test")],
    };
    let ran: RanLines = ran_what_it_says_of_with_expected(
        "//package/a:test.unit",
        output,
        root_string.as_str(),
        &expected,
    )
    .expect("expected names are checked");
    assert!(ran.refused);
    let printed: String = ran.lines.join("\n");
    assert!(printed.contains(
        "//package/a:test.unit: exit 0, but its output lacks the expected suite or test names: missing suite, missing test"
    ));
    assert!(printed.contains("//package/a:test.unit: this run does not count as passed"));
}

#[test]
fn truncated_suite_output_cannot_satisfy_expected_names() {
    let scratch = package_with_one_file("named-expected-truncated-");
    let root_string: String = scratch.path().to_string_lossy().into_owned();
    let output = "[info] [2026-12-21T00:00:00.000Z] [only] [PASS] a test (1ms";
    let expected = ExpectedRanNames {
        suites: vec![String::from("only")],
        tests: vec![String::from("a test")],
    };
    let ran: RanLines = ran_what_it_says_of_with_expected(
        "//package/a:test.unit",
        output,
        root_string.as_str(),
        &expected,
    )
    .expect("expected names are checked");
    assert!(ran.refused);
    let printed: String = ran.lines.join("\n");
    assert!(printed.contains("lacks the expected suite or test names: only, a test"));
    assert!(printed.contains("this run does not count as passed"));
}

#[test]
fn malformed_suite_output_cannot_satisfy_expected_names() {
    let scratch = package_with_one_file("named-expected-malformed-");
    let root_string: String = scratch.path().to_string_lossy().into_owned();
    let output = "[info] [2026-12-21T00:00:00.000Z] [only] [PASS] (1ms)\n";
    let expected = ExpectedRanNames {
        suites: vec![String::from("only")],
        tests: vec![String::from("a test")],
    };
    let ran: RanLines = ran_what_it_says_of_with_expected(
        "//package/a:test.unit",
        output,
        root_string.as_str(),
        &expected,
    )
    .expect("expected names are checked");
    assert!(ran.refused);
    assert!(
        ran.lines
            .join("\n")
            .contains("lacks the expected suite or test names: a test")
    );
}

#[test]
fn suite_record_parser_rejects_every_malformed_tag_and_body_shape() {
    let malformed = [
        "not a line",
        "[info] [truncated",
        "[info] [2026-12-21T00:00:00.000Z] [tag-without-close [PASS] child (1ms)",
        "[info] [2026-12-21T00:00:00.000Z] [PASS] child (1ms)",
        "[info] [2026-12-21T00:00:00.000Z] [suite]",
        "[info] [2026-12-21T00:00:00.000Z] [suite] [PASS] child",
        "[info] [2026-12-21T00:00:00.000Z] [suite] [PASS]  (1ms)",
        "[info] [2026-12-21T00:00:00.000Z] [suite] [PASS] (1ms) extra",
    ];
    for line in malformed {
        assert_eq!(
            suite_pass_records_of(line),
            Vec::new(),
            "malformed line {line:?}"
        );
    }
    let records = suite_pass_records_of(
        "[info] [2026-12-21T00:00:00.000Z] [outer] [inner] [PASS] alpha, beta (12ms)\r",
    );
    assert_eq!(records.len(), 1);
    assert_eq!(
        records[0].tags,
        vec![String::from("outer"), String::from("inner")]
    );
    assert_eq!(records[0].suite, "inner");
    assert_eq!(
        records[0].children,
        vec![String::from("alpha"), String::from("beta")]
    );
    let empty = suite_pass_records_of("[info] [2026-12-21T00:00:00.000Z] [solo] [PASS] (2ms)");
    assert_eq!(empty.len(), 1);
    let no_children: Vec<String> = Vec::new();
    assert_eq!(empty[0].children, no_children);
}
