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
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert!(verdict.ok, "{:?}", verdict.problems);
    assert!(verdict.list_reds.is_empty());
}

#[test]
fn the_list_names_every_test_with_a_need_and_refuses_broken_rows() {
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
    assert!(!entries.is_empty());
    for entry in &entries {
        assert!(!entry.name.is_empty());
        assert!(!entry.need.is_empty());
    }
    assert!(
        entry_of(
            entries.as_slice(),
            "a_repository_git_cannot_answer_refuses_with_gits_reason"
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
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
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
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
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
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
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
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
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

#[test]
fn a_tests_try_prepares_a_btrfs_folder_and_sets_no_acknowledgement() {
    let step: TryStep =
        try_step_of(&[String::from("tests"), String::from("worktree_trash")]).expect("tests step");
    let script: String = guest_script_of(&step);
    assert!(script.contains("mkfs.btrfs --quiet"), "{script}");
    assert!(
        script.contains("mount --options=loop,user_subvol_rm_allowed"),
        "{script}"
    );
    assert!(
        !script.contains("CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1"),
        "{script}"
    );
}

#[test]
fn a_try_whose_btrfs_folder_failed_ends_by_naming_what_was_left_out_and_why() {
    let step: TryStep =
        try_step_of(&[String::from("tests"), String::from("worktree_trash")]).expect("tests step");
    let script: String = guest_script_of(&step);
    assert!(script.contains("BTRFS LEFT OUT: %s"), "{script}");
    assert!(
        script.contains("BTRFS CONTROLS LEFT OUT: %s (%s)"),
        "{script}"
    );
    let reported_at: usize = script
        .find("BTRFS CONTROLS LEFT OUT: %s (%s)")
        .expect("the left-out summary line");
    let cleaned_at: usize = script.rfind("clean /tmp/g.log").expect("the test output");
    assert!(reported_at > cleaned_at, "{script}");
}

#[test]
fn a_log_naming_btrfs_controls_left_out_is_counted_and_not_green() {
    let log: &str = "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nTESTS 0 after 1 s\n     Summary [   1.0s] 5 tests run: 5 passed, 0 skipped\nBTRFS LEFT OUT: btrfs_one\nBTRFS LEFT OUT: btrfs_two\nBTRFS CONTROLS LEFT OUT: 2 (kernel has no btrfs module)\nEND 0\n";
    let report: LogReport = log_report_of(log);
    let step: TryStep = TryStep::Tests(vec![String::from("btrfs_")]);
    let verdict = try_verdict_of(&step, &report, &[]);
    assert!(!verdict.ok);
    assert!(
        verdict.problems.iter().any(|problem| {
            return problem.contains("2 controls were left out for want of Btrfs")
                && problem.contains("kernel has no btrfs module");
        }),
        "{:?}",
        verdict.problems
    );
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
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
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
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    assert!(verdict.ok, "{:?}", verdict.problems);
}

#[test]
fn a_whole_log_requires_the_container_tests_to_have_run() {
    let log: &str = "COMMIT abc\nFMT 0\nFETCH 0 cli\nFETCH 0 cli.container-tests\nFETCH 0 cli.e2e\nFETCH 0 cli.fuzz\nFETCH 0 cli.bench\nFETCH 0 cli.mutation\nTESTS 0 after 100 s\n     Summary [ 100.0s] 15937 tests run: 15937 skipped\nTESTS 0 after 1 s cli.container-tests\n     Summary [   0.001s] 0 tests run: 0 passed, 0 failed, 3417 skipped\nCLIPPY 0\nTYPES 0 cli.container-tests\nTYPES 0 cli.e2e\nCLIPPY 0 cli.fuzz\nCLIPPY 0 cli.bench\nCLIPPY 0 cli.mutation\nTESTS 0 cli.fuzz\n     Summary [   1.0s] 10 tests run: 10 passed, 0 skipped\nEND 0\n";
    let report: LogReport = log_report_of(log);
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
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
fn a_red_clippy_of_the_wrapper_is_not_hidden_by_green_siblings() {
    let siblings: &str = "CLIPPY 0 cli.fuzz\nCLIPPY 0 cli.bench\nCLIPPY 0 cli.mutation\nEND 0\n";
    let entries = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE).expect("the list parses");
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
