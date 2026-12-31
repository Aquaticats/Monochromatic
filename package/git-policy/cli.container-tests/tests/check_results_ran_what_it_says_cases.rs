use monochromatic_empty_home as _;

mod check_results_support;
mod check_results_tree_support;

use check_results_support::{
    read_fixture,
    scratch_dir,
    strings,
};
use check_results_tree_support::{
    assert_error_text,
    case_path,
    materialize,
    text_value,
};
use git_policy_cli_container_tests::check_results_ran_what_it_says::{
    RanLines,
    UNIT_TEST_FILE_PATTERN,
    ran_what_it_says_of,
    suite_pass_count_of,
    unit_test_files_of,
};
use serde_json::Value;
use std::path::Path;

#[test]
fn unit_test_file_pattern_matches_the_captured_value() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    assert_eq!(
        UNIT_TEST_FILE_PATTERN,
        fixture["cases"]["unitTestFilePattern"]
            .as_str()
            .expect("pattern is text")
    );
}

#[test]
fn unit_test_file_discovery_matches_every_captured_case() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    let cases = fixture["cases"]["unitTestFilesOf"]
        .as_array()
        .expect("discovery cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let scratch = scratch_dir("ran-glob-");
        let root: &Path = scratch.path();
        materialize(root, input);
        let package_directory: String = case_path(
            root,
            input["packageDirectory"]
                .as_str()
                .expect("package directory is text"),
        );
        let expected: &Value = &test_case["expected"];
        match unit_test_files_of(package_directory.as_str()) {
            Ok(files) => {
                assert_eq!(
                    expected["kind"],
                    text_value("files"),
                    "{name} expected kind"
                );
                assert_eq!(files, strings(&expected["files"]), "{name}");
            }
            Err(error) => {
                assert_eq!(
                    expected["kind"],
                    text_value("refused"),
                    "{name} expected kind"
                );
                assert_error_text(
                    error.message(),
                    expected["message"]
                        .as_str()
                        .expect("refusal message is text"),
                    root,
                );
            }
        }
    }
}

#[test]
fn suite_pass_count_matches_every_captured_case() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    let cases = fixture["cases"]["suitePassCountOf"]
        .as_array()
        .expect("suite count cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let output: &str = test_case["input"]["output"]
            .as_str()
            .expect("output is text");
        let expected: usize = test_case["output"]
            .as_u64()
            .expect("expected count is a number") as usize;
        assert_eq!(suite_pass_count_of(output), expected, "{name}");
    }
}

#[test]
fn ran_what_it_says_matches_every_captured_case() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    let cases = fixture["cases"]["ranWhatItSaysOf"]
        .as_array()
        .expect("ran cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let scratch = scratch_dir("ran-what-");
        let root: &Path = scratch.path();
        materialize(root, input);
        let worktree: String =
            case_path(root, input["worktree"].as_str().expect("worktree is text"));
        let task: &str = input["task"].as_str().expect("task is text");
        let output: &str = input["output"].as_str().expect("output is text");
        let result = ran_what_it_says_of(task, output, worktree.as_str());
        if expected["kind"] == text_value("refused") {
            match result {
                Ok(_) => panic!("{name} must be refused"),
                Err(error) => assert_error_text(
                    error.message(),
                    expected["message"]
                        .as_str()
                        .expect("refusal message is text"),
                    root,
                ),
            }
            continue;
        }
        let ran: RanLines =
            result.unwrap_or_else(|error| panic!("{name} failed: {}", error.message()));
        let lines: Vec<String> = ran
            .lines
            .iter()
            .map(|line| return line.replace(root.to_string_lossy().as_ref(), "<case>"))
            .collect();
        assert_eq!(lines, strings(&expected["lines"]), "{name} lines");
        assert_eq!(
            ran.refused,
            expected["refused"].as_bool().expect("refused is a boolean"),
            "{name} refused"
        );
    }
}

/// What:
///  Runs the reader on a Rust package once with an empty log and once with a real nextest log.
/// Why:
///  a passing `test.unit` that ran nextest three times must be accepted,
///  and one whose log is empty must still be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(ranWhatItSaysOf({ task: '//package/a:test.unit', output: '', worktree }).refused).toBe(true);
/// expect(ranWhatItSaysOf({ task: '//package/a:test.unit', output: realNextestLog, worktree }).refused).toBe(false);
/// ```
#[test]
fn a_rust_package_refuses_an_empty_test_unit_log_and_accepts_a_real_nextest_log() {
    // What: `scratch` holds a disposable package folder with a Rust manifest.
    // Why:  a Cargo manifest makes the reader use nextest summaries for the package.
    let scratch = scratch_dir("ran-nextest-");
    let package_directory = scratch.path().join("package").join("a");
    // What: `create_dir_all` makes the package folder and its parents.
    // Why:  the manifest is written inside it before the reader looks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(packageDirectory, { recursive: true });
    // ```
    std::fs::create_dir_all(package_directory.as_path())
        .expect("fixture package folder is created");
    // What: `fs::write` writes the minimal Cargo manifest.
    // Why:  the reader reads its presence as the Rust package marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(packageDirectory, 'Cargo.toml'), manifestText);
    // ```
    std::fs::write(
        package_directory.join("Cargo.toml"),
        "[package]\nname = \"a\"\nversion = \"0.0.0\"\n",
    )
    .expect("fixture manifest is written");
    // What: `root_string` is the disposable worktree path as owned text.
    // Why:  the reader's task lookup searches upward from this folder.
    let root_string: String = scratch.path().to_string_lossy().into_owned();
    // What: `empty` is the reader's answer to an empty passing log.
    // Why:  a check that ran nothing must be refused.
    let empty = ran_what_it_says_of("//package/a:test.unit", "", root_string.as_str())
        .expect("empty log is answered");
    assert!(empty.refused);
    assert!(
        empty.lines.join("\n").contains("no nextest summary line"),
        "empty log refusal names missing summary: {:?}",
        empty.lines
    );
    // What: `real_nextest_log` holds three summary lines copied from real nextest captures.
    // Why:  `//package/git-policy/cli:test.unit` starts nextest three times, once per crate.
    // Captured from:
    //   package/git-policy/cli/doc/the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound-evidence/green-1-the-control-alone-on-de-r1-2026-12-06.txt:40
    //   package/git-policy/cli/doc/the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound-evidence/green-2-the-module-long-runtime-directory-on-de-r1-2026-12-06.txt:49
    //   package/git-policy/cli/doc/the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound-evidence/green-5-the-whole-source-guard-module-after-the-child-ledger-fix-2026-12-06.txt:316
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realNextestLog = [summaryOne, summaryTwo, summaryThree].join('\n') + '\n';
    // ```
    let real_nextest_log: String = format!(
        "{}\n{}\n{}\n",
        "     Summary [   0.569s] 1 test run: 1 passed, 1531 skipped",
        "     Summary [   0.611s] 4 tests run: 4 passed, 1528 skipped",
        "     Summary [  21.537s] 271 tests run: 271 passed, 12258 skipped",
    );
    // What: `ran` is the reader's answer to the real nextest log.
    // Why:  the reader must accept a real passing nextest output.
    let ran = ran_what_it_says_of(
        "//package/a:test.unit",
        real_nextest_log.as_str(),
        root_string.as_str(),
    )
    .expect("real log is answered");
    assert!(!ran.refused);
    assert_eq!(
        ran.lines,
        vec![String::from(
            "//package/a:test.unit: 3 nextest runs reported 276 tests passed"
        )]
    );
    // What: `zero_tests_summary` is a made-up boundary summary that reports no test run.
    // Why:  a summary without a test run must be refused like an empty log.
    let zero_tests_summary = "     Summary [   0.001s] 0 tests run: 0 passed\n";
    // What: `zero` is the reader's answer to that zero-test summary.
    // Why:  the refusal must name the missing test run.
    let zero = ran_what_it_says_of(
        "//package/a:test.unit",
        zero_tests_summary,
        root_string.as_str(),
    )
    .expect("zero-test log is answered");
    assert!(zero.refused);
    assert!(
        zero.lines.join("\n").contains("no test run"),
        "zero-test refusal names the missing run: {:?}",
        zero.lines
    );
}

#[test]
fn unit_test_file_discovery_refuses_an_unreadable_folder() {
    let scratch = scratch_dir("ran-glob-absent-");
    let package_directory = scratch.path().join("absent");
    match unit_test_files_of(package_directory.to_string_lossy().as_ref()) {
        Ok(_) => panic!("an absent package folder must be refused"),
        Err(error) => assert!(error.message().contains("could not be read")),
    }
}

#[test]
fn expectation_refuses_a_path_lookup_with_a_nul_byte() {
    let result =
        git_policy_cli_container_tests::check_results_ran_expectations::expectation_of_task(
            "//bad\0package:test.unit",
            "/repo",
        );
    assert!(result.is_err());
}
