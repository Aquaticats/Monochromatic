//! What:
//!  Unit checks of a try call's log reader,
//!  its bare-machine red list,
//!  its refusals and its verdict.
//! Why:
//!  The call prints and judges what a real run's log holds;
//!  these controls hold the reading and refusal branches to captured lines.

use crate::remote_try_guest_script::guest_script_of;
use crate::remote_try_log::{
    LogReport,
    first_message_lines,
    log_report_of,
    strip_ansi,
};
use crate::remote_try_mask::mask_line;
use crate::remote_try_providers::attempt_text_of;
use crate::remote_try_reds::{
    MESSAGE_LINES_IN_OUTPUT,
    RED_ONLY_ON_A_BARE_MACHINE,
    TryStep,
    entry_of,
    name_refusal,
    red_entries_of,
    try_step_of,
    uncommitted_names_of,
    uncommitted_refusal,
};
use crate::remote_try_verdict::try_verdict_of;

/// The library package whose red package line the verdict must list.
const RED_PACKAGE: &str = "package/fix-packages-after-copying-a-folder/core-rust";

/// A list of excused tests that belongs to these tests.
/// The repository's own list only shrinks,
/// so a test that needs a name on it would turn red with every repair.
const A_LIST_OF_EXCUSED_TESTS: &str = "a_key_nobody_can_unlock_is_skipped_for_one_that_works_behind_a_proxy_command\ta newer OpenSSH\nan_unknown_host_key_is_refused_at_a_terminal_and_never_asked\ta newer OpenSSH\n";
/// Lines copied from a real whole run of 2026-12-27.
const REAL_TESTS_LOG: &str = include_str!("../fixtures/rented-try/try-tests-red.txt");
/// Lines copied from a real whole run of 2026-12-27.
const REAL_COMPILE_LOG: &str = include_str!("../fixtures/rented-try/try-compile.txt");
/// A made-up boundary summary:
/// nextest's own line shape with zero tests run.
const ZERO_TESTS_SUMMARY: &str =
    "Summary [   0.001s] 0 tests run: 0 passed, 0 failed, 15937 skipped";

#[test]
fn a_real_tests_log_names_its_reds_and_keeps_each_whole_message() {
    let report: LogReport = log_report_of(REAL_TESTS_LOG);
    assert_eq!(report.steps.len(), 7);
    assert_eq!(report.steps[0].name, "COMMIT");
    assert_eq!(report.steps[6].name, "END");
    assert_eq!(report.tests_run, Some(4));
    assert_eq!(report.reds.len(), 3);
    assert!(report.summary.contains("3 failed"));
    let first: &str = report.reds[0].as_str();
    let lines: Vec<String> = first_message_lines(&report, first, MESSAGE_LINES_IN_OUTPUT);
    assert!(!lines.is_empty());
    let whole: &Vec<String> = &report
        .messages
        .iter()
        .find(|(owner, _lines)| return owner == first)
        .expect("a message for the first red")
        .1;
    assert!(
        whole
            .iter()
            .any(|line| return line.contains("left: DeferredRefused"))
    );
    assert!(whole.iter().any(|line| return line.contains("right:")) || whole.len() > 4);
    assert!(
        whole
            .iter()
            .any(|line| return line.contains("Lock may be held by process 9672"))
    );
}

#[test]
fn a_real_compile_log_is_green_and_carries_no_red() {
    let report: LogReport = log_report_of(REAL_COMPILE_LOG);
    assert!(report.reds.is_empty());
    let step: TryStep = try_step_of(&[String::from("compile")]).expect("compile step");
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert!(verdict.ok, "{:?}", verdict.problems);
    assert!(verdict.list_reds.is_empty());
}

#[test]
fn the_list_names_every_test_with_a_need_and_refuses_broken_rows() {
    // The list of the repository may be empty: that is where it should end.
    let of_the_repository = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
    for entry in &of_the_repository {
        assert!(!entry.name.is_empty());
        assert!(!entry.need.is_empty());
    }
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    assert!(
        entry_of(
            entries.as_slice(),
            "an_unknown_host_key_is_refused_at_a_terminal_and_never_asked"
        )
        .is_some()
    );
    assert!(red_entries_of("only a name\n").is_err());
    assert!(red_entries_of("same\tone need\nsame\tanother need\n").is_err());
    assert!(red_entries_of("# comment\n\nname\tneed\n").is_ok());
}

#[test]
fn zero_tests_matched_is_an_error_not_a_success() {
    let log: String = format!(
        "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nTESTS 0 after 1 s\n{ZERO_TESTS_SUMMARY}\nEND 0\n"
    );
    let report: LogReport = log_report_of(log.as_str());
    assert_eq!(report.tests_run, Some(0));
    let step: TryStep =
        try_step_of(&[String::from("tests"), String::from("no_such_word")]).expect("tests step");
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert!(!verdict.ok);
    assert!(
        verdict
            .problems
            .iter()
            .any(|problem| return problem.contains("matched no test"))
    );
}

#[test]
fn one_test_that_ran_alone_is_a_green_run() {
    // The runner words the count of a single test in the singular.
    let log: &str = "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nTESTS 0 after 133 s\n     Summary [   0.051s] 1 test run: 1 passed, 16178 skipped\nEND 0\n";
    let report: LogReport = log_report_of(log);
    assert_eq!(report.tests_run, Some(1));
    let step: TryStep =
        try_step_of(&[String::from("tests"), String::from("one_name")]).expect("tests step");
    let verdict = try_verdict_of(&step, &report, &[]);
    assert!(verdict.ok, "{:?}", verdict.problems);
}

#[test]
fn a_red_beyond_the_list_and_a_listed_red_are_told_apart() {
    let report: LogReport = log_report_of(REAL_TESTS_LOG);
    let step: TryStep =
        try_step_of(&[String::from("tests"), String::from("lock")]).expect("tests step");
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert!(!verdict.ok);
    assert_eq!(verdict.reds_beyond.len(), 3);
    let text: String = format!(
        "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nTESTS 100 after 1 s\n     Summary [   1.0s] 2 tests run: 1 passed, 1 failed, 0 skipped\n        FAIL [   0.1s] (1/2) monochromatic-git-policy-cli ssh_terminal::an_unknown_host_key_is_refused_at_a_terminal_and_never_asked\nEND 0\n"
    );
    let listed: LogReport = log_report_of(text.as_str());
    let listed_verdict = try_verdict_of(&step, &listed, entries.as_slice());
    assert!(listed_verdict.reds_beyond.is_empty());
    assert_eq!(listed_verdict.list_reds.len(), 1);
}

#[test]
fn a_listed_test_that_passed_is_named() {
    let report: LogReport = log_report_of(REAL_TESTS_LOG);
    let step: TryStep = TryStep::Tests(vec![String::from("unlock")]);
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert_eq!(verdict.list_now_passing.len(), 1);
    assert!(verdict.list_now_passing[0].name.contains("unlock"));
}

/// A wrapper crate that does not compile runs no test,
/// so no listed test is called passing by the summary of the package beside it.
#[test]
fn a_test_step_that_did_not_compile_calls_no_listed_test_passing() {
    let log: &str = "COMMIT abc\nFMT 0\nFETCH 0 cli\nTESTS 101 after 70 s\n     Summary [   1.0s] 5 tests run: 5 passed, 0 skipped\nTESTS 0 cli.fuzz\nEND 0\n";
    let report: LogReport = log_report_of(log);
    assert_eq!(report.tests_run, Some(5));
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&TryStep::Whole, &report, entries.as_slice());
    assert!(!verdict.ok);
    assert!(verdict.list_now_passing.is_empty());
}

#[test]
fn refusals_name_uncommitted_paths_and_refuse_long_names_and_bad_steps() {
    let status: &str = " M src/a.rs\n?? added.rs\n!! ignored\n";
    let names: Vec<String> = uncommitted_names_of(status);
    assert_eq!(
        names,
        vec![String::from("src/a.rs"), String::from("added.rs")]
    );
    assert!(uncommitted_refusal(Vec::new().as_slice()).is_none());
    let refusal: String = uncommitted_refusal(names.as_slice()).expect("unclean refusal");
    assert!(refusal.contains("src/a.rs"));
    assert!(refusal.contains("added.rs"));
    assert!(name_refusal("try-command-abcdefghi").is_some());
    assert!(name_refusal("try-command").is_none());
    assert!(try_step_of(&[]).is_err());
    assert!(try_step_of(&[String::from("bogus")]).is_err());
    assert!(try_step_of(&[String::from("tests")]).is_err());
    assert_eq!(
        try_step_of(&[String::from("tests"), String::from("push_hangs")]),
        Ok(TryStep::Tests(vec![String::from("push_hangs")]))
    );
}

#[test]
fn masks_project_names_addresses_and_account_numbers() {
    assert_eq!(
        mask_line("see black-water-12 and 123456789012"),
        "see (project) and (number)"
    );
    assert_eq!(
        mask_line("mail someone@example.invalid now"),
        "mail (address) now"
    );
    assert_eq!(mask_line("host 10.0.0.7 ready"), "host (address) ready");
}

#[test]
fn ansi_colours_are_removed_before_reading() {
    assert_eq!(strip_ansi("\x1b[31mFAIL\x1b[0m line"), "FAIL line");
    let report: LogReport = log_report_of("\x1b[1mCOMMIT abc\x1b[0m\n");
    assert_eq!(report.steps.len(), 1);
    assert_eq!(report.steps[0].name, "COMMIT");
}

#[test]
fn a_status_that_cannot_be_read_is_never_green_and_the_commit_keeps_its_hash() {
    let report: LogReport = log_report_of("COMMIT 14fde758\nCLIPPY\nFMT killed\nEND 0\n");
    let read: Vec<(&str, bool, &str)> = report
        .steps
        .iter()
        .map(|record| {
            return (
                record.name.as_str(),
                record.status == 0,
                record.detail.as_str(),
            );
        })
        .collect();
    assert_eq!(
        read,
        vec![
            ("COMMIT", true, "14fde758"),
            ("CLIPPY", false, ""),
            ("FMT", false, ""),
            ("END", true, ""),
        ]
    );
}

#[test]
fn a_test_that_aborted_is_a_red_test() {
    let report: LogReport = log_report_of(
        "       ABORT [   0.2s] (1/2) monochromatic-git-policy-cli push::a_test_that_aborts\n",
    );
    assert_eq!(report.reds, vec![String::from("push::a_test_that_aborts")]);
}

#[test]
fn a_later_attempt_leaves_the_text_of_the_earlier_one_in_the_log() {
    let mut kept: String = String::new();
    kept.push_str(attempt_text_of("beam", "the machine was taken away").as_str());
    kept.push_str(attempt_text_of("gcloud", "COMMIT abc\nEND 0").as_str());
    let first: usize = kept.find("=== attempt at beam").expect("first attempt");
    let reason: usize = kept
        .find("the machine was taken away")
        .expect("reason of the first attempt");
    let second: usize = kept.find("=== attempt at gcloud").expect("second attempt");
    assert!(first < reason && reason < second, "{kept}");
}

/// The start of a guest log of a `tests` try and the output of its first run:
/// one control asked for Btrfs through a helper,
/// in the words and line shapes of the whole run of 2026-12-29 on a rented machine.
const FIRST_RUN_LOG: &str = "COMMIT f2fe53d3\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nBTRFS 0 after 21 s\nTESTS 0 after 473 s\n    Starting 3 tests across 4 binaries (16010 tests skipped)\n        FAIL [   0.007s] (1/3) monochromatic-git-policy-cli claim::tests::a_plain_directory\n  stderr ───\n\n    thread 'claim::tests::a_plain_directory' (44594) panicked at src/fs_btrfs_test_support.rs:78:5:\n    the control claim-plain needs a btrfs fixture root, but /home/ubuntu/git-tests/claim-plain is on Ok(Overlayfs); set CLI_GIT_TEST_ROOT to a directory on btrfs\n\n     Summary [   1.000s] 3 tests run: 2 passed, 1 failed, 16010 skipped\nerror: test run failed\n";

/// The verdict and the report of a `tests` try whose first run is followed by `rest`.
fn after_the_first_run(rest: &str) -> (LogReport, crate::remote_try_verdict::TryVerdict) {
    let report: LogReport = log_report_of(format!("{FIRST_RUN_LOG}{rest}END 0\n").as_str());
    let step: TryStep = TryStep::Tests(vec![String::from("claim")]);
    let verdict = try_verdict_of(&step, &report, &[]);
    return (report, verdict);
}

#[test]
fn a_control_that_asked_for_btrfs_and_passed_there_leaves_the_try_green() {
    let (report, verdict) = after_the_first_run(
        "BTRFS CONTROLS RUN AGAIN: 1\n     Summary [   0.500s] 1 test run: 1 passed, 16012 skipped\n",
    );
    assert!(verdict.ok, "{:?}", verdict.problems);
    assert!(report.reds.is_empty(), "{:?}", report.reds);
    assert_eq!(report.tests_run, Some(3), "the first run's count stays");
}

#[test]
fn a_control_that_fails_on_btrfs_too_is_red_with_its_second_message() {
    let (report, verdict) = after_the_first_run(
        "BTRFS CONTROLS RUN AGAIN: 1\n        FAIL [   0.100s] (1/1) monochromatic-git-policy-cli claim::tests::a_plain_directory\n    thread 'claim::tests::a_plain_directory' (5) panicked at src/claim_tests.rs:9:5:\n    the claim is kept\n\n     Summary [   0.500s] 1 test run: 0 passed, 1 failed, 16012 skipped\n",
    );
    assert!(!verdict.ok);
    assert_eq!(
        verdict.reds_beyond,
        vec![String::from("claim::tests::a_plain_directory")]
    );
    let message: String =
        first_message_lines(&report, "claim::tests::a_plain_directory", 9).join("\n");
    assert!(message.contains("the claim is kept"), "{message}");
    assert!(!message.contains("needs a btrfs fixture root"), "{message}");
}

#[test]
fn a_control_that_asked_for_btrfs_and_did_not_run_there_is_not_green() {
    for rest in [
        // The second run printed no summary.
        "BTRFS CONTROLS RUN AGAIN: 1\n",
        // The guest chose none of them.
        "BTRFS CONTROLS RUN AGAIN: 0\n     Summary [   0.5s] 0 tests run: 0 passed, 16013 skipped\n",
    ] {
        let (_report, verdict) = after_the_first_run(rest);
        assert!(!verdict.ok, "{rest}");
        assert!(
            verdict
                .problems
                .iter()
                .any(|problem| return problem.contains("1 controls asked for Btrfs")),
            "{:?}",
            verdict.problems
        );
    }
    let (report, verdict) = after_the_first_run("");
    assert!(
        !verdict.ok,
        "a guest that wrote no line leaves the control red"
    );
    assert_eq!(report.reds.len(), 1);
}

#[test]
fn a_try_without_a_btrfs_folder_names_what_was_left_out_and_why() {
    let (report, verdict) = after_the_first_run(
        "BTRFS CONTROLS LEFT OUT: 1 (RENTED-MACHINE: this kernel has no btrfs (module))\n",
    );
    assert!(!verdict.ok);
    assert_eq!(
        verdict.problems,
        vec![String::from(
            "1 controls were left out for want of Btrfs: RENTED-MACHINE: this kernel has no btrfs (module)"
        )]
    );
    let asked = report
        .asked_for_btrfs
        .expect("the controls that asked are kept");
    assert_eq!(
        asked.asked,
        vec![String::from("claim::tests::a_plain_directory")]
    );
}

#[test]
fn a_tests_try_makes_a_btrfs_folder_and_never_says_btrfs_is_absent() {
    let step: TryStep =
        try_step_of(&[String::from("tests"), String::from("worktree_trash")]).expect("tests step");
    let script: String = guest_script_of(&step);
    assert!(script.contains("mkfs.btrfs --quiet"), "{script}");
    assert!(
        !script.contains("CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1"),
        "{script}"
    );
}

#[test]
fn every_place_where_a_control_asks_for_btrfs_uses_the_words_the_try_looks_for() {
    // What: the three places of the wrapper's test support that refuse another file system.
    // Why:  a place that changed its words would leave its controls red in a try, with a cause nobody would look for here.
    for place in [
        "src/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_btrfs_test_support.rs",
        "src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_btrfs_controls.rs",
        "src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_landed_removal_tests.rs",
    ] {
        let path: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../cli")
            .join(place);
        let text: String = std::fs::read_to_string(path.as_path())
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(
            text.contains(crate::remote_try_controls_that_asked_for_btrfs::ASKS_FOR_BTRFS),
            "{place}"
        );
    }
}

#[test]
fn the_whole_script_builds_the_wrapper_and_runs_the_container_tests() {
    let step: TryStep = try_step_of(&[String::from("whole")]).expect("whole step");
    let script: String = guest_script_of(&step);
    assert!(script.contains("build_fresh"), "{script}");
    assert!(
        script.contains("--manifest-path ../cli.container-tests/Cargo.toml"),
        "{script}"
    );
    assert!(script.contains("cd ../cli.container-tests"), "{script}");
    assert!(script.contains("s cli.container-tests\""), "{script}");
    assert!(script.contains("container_tests"), "{script}");
}

#[test]
fn the_container_tests_step_takes_optional_words_and_runs_only_that_package() {
    let bare = try_step_of(&[String::from("container-tests")]);
    assert!(bare.is_ok(), "{bare:?}");
    let step: TryStep = bare.expect("container-tests step");
    let script: String = guest_script_of(&step);
    assert!(script.contains("set -- 'container-tests'"), "{script}");
    assert!(
        script.contains("container-tests) shift; container_tests \"$@\" ;;"),
        "{script}"
    );
    assert!(script.contains("cd ../cli.container-tests"), "{script}");
    assert!(
        script.contains("cargo nextest run --locked --offline --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final"),
        "{script}"
    );
    assert!(
        !script.contains("cd ../cli.container-tests && exec cargo nextest run --locked --features test-only-switches"),
        "{script}"
    );
    let with_words = try_step_of(&[String::from("container-tests"), String::from("wrapper")]);
    assert!(with_words.is_ok(), "{with_words:?}");
    let with_script: String = guest_script_of(&with_words.expect("container-tests step"));
    assert!(
        with_script.contains("set -- 'container-tests' 'wrapper'"),
        "{with_script}"
    );
}

#[test]
fn a_container_tests_step_reads_its_result_line_and_counts_reds_beyond_the_list() {
    let log: &str = "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nTESTS 100 after 179 s cli.container-tests\n     Summary [ 179.0s] 2 tests run: 1 passed, 1 failed, 3416 skipped\n        FAIL [ 0.1s] (1/2) git-policy-cli-container-tests tests::something_unlisted_is_red\nEND 0\n";
    let report: LogReport = log_report_of(log);
    assert!(
        report.steps.iter().any(|record| {
            return record.name == "TESTS" && record.detail == "after 179 s cli.container-tests";
        }),
        "{:?}",
        report.steps
    );
    let step: TryStep =
        try_step_of(&[String::from("container-tests")]).expect("container-tests step");
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert!(!verdict.ok);
    assert_eq!(
        verdict.reds_beyond,
        vec![String::from("tests::something_unlisted_is_red")]
    );
}

#[test]
fn a_green_container_tests_step_is_green() {
    let log: &str = "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nTESTS 0 after 179 s cli.container-tests\n     Summary [ 179.0s] 3417 tests run: 3417 passed, 0 failed, 24 skipped\nEND 0\n";
    let report: LogReport = log_report_of(log);
    let step: TryStep =
        try_step_of(&[String::from("container-tests")]).expect("container-tests step");
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert!(verdict.ok, "{:?}", verdict.problems);
}

#[test]
fn a_whole_log_requires_the_container_tests_to_have_run() {
    let log: &str = "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nFETCH 0 cli.fuzz\nFETCH 0 cli.bench\nFETCH 0 cli.mutation\nTESTS 0 after 100 s\n     Summary [ 100.0s] 15937 tests run: 15937 skipped\nTESTS 0 after 1 s cli.container-tests\n     Summary [   0.001s] 0 tests run: 0 passed, 0 failed, 3417 skipped\nCLIPPY 0\nTYPES 0 cli.container-tests\nTYPES 0 cli.e2e\nCLIPPY 0 cli.fuzz\nCLIPPY 0 cli.bench\nCLIPPY 0 cli.mutation\nTESTS 0 cli.fuzz\n     Summary [   1.0s] 10 tests run: 10 passed, 0 skipped\nEND 0\n";
    let report: LogReport = log_report_of(log);
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&TryStep::Whole, &report, entries.as_slice());
    assert!(!verdict.ok);
    assert!(
        verdict.problems.iter().any(|problem| {
            return problem.contains("cli.container-tests") && problem.contains("matched no test");
        }),
        "{:?}",
        verdict.problems
    );
}

#[test]
fn a_red_format_step_of_a_changed_package_is_named_in_the_verdict() {
    let log: String = format!(
        "COMMIT abc\nFMT 0\nFMT 1 {RED_PACKAGE}\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nCLIPPY 0\nCLIPPY 0 {RED_PACKAGE}\nEND 0\n"
    );
    let report: LogReport = log_report_of(log.as_str());
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&TryStep::Compile, &report, entries.as_slice());
    assert!(!verdict.ok);
    assert!(
        verdict.problems.iter().any(|problem| {
            return problem.contains(RED_PACKAGE) && problem.contains("rustfmt");
        }),
        "{:?}",
        verdict.problems
    );
}

#[test]
fn a_red_clippy_step_of_a_changed_package_is_named_in_the_verdict() {
    let log: String = format!(
        "COMMIT abc\nFMT 0\nFMT 0 {RED_PACKAGE}\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nCLIPPY 0\nCLIPPY 1 {RED_PACKAGE}\nEND 0\n"
    );
    let report: LogReport = log_report_of(log.as_str());
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&TryStep::Compile, &report, entries.as_slice());
    assert!(!verdict.ok);
    assert!(
        verdict.problems.iter().any(|problem| {
            return problem.contains(RED_PACKAGE) && problem.contains("Clippy");
        }),
        "{:?}",
        verdict.problems
    );
}

#[test]
fn a_green_changed_package_step_keeps_the_verdict_green() {
    let log: String = format!(
        "COMMIT abc\nFMT 0\nFMT 0 {RED_PACKAGE}\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nFETCH 0 {RED_PACKAGE}\nCLIPPY 0\nCLIPPY 0 {RED_PACKAGE}\nEND 0\n"
    );
    let report: LogReport = log_report_of(log.as_str());
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    let verdict = try_verdict_of(&TryStep::Compile, &report, entries.as_slice());
    assert!(verdict.ok, "{:?}", verdict.problems);
}

#[test]
fn a_red_clippy_of_the_wrapper_is_not_hidden_by_green_siblings() {
    let siblings: &str = "CLIPPY 0 cli.fuzz\nCLIPPY 0 cli.bench\nCLIPPY 0 cli.mutation\nEND 0\n";
    let entries = red_entries_of(A_LIST_OF_EXCUSED_TESTS).expect("the list parses");
    for (own, named) in [("CLIPPY 101\n", true), ("", true), ("CLIPPY 0\n", false)] {
        let report: LogReport = log_report_of(format!("{own}{siblings}").as_str());
        let verdict = try_verdict_of(&TryStep::Whole, &report, entries.as_slice());
        assert_eq!(
            verdict
                .problems
                .contains(&String::from("Clippy of the wrapper crate was not green")),
            named,
            "{own:?}: {:?}",
            verdict.problems
        );
    }
}
