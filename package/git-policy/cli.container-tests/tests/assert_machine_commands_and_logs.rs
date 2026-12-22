//! Behavioural controls for rented machine commands and log names.

#[path = "assert_machine_commands_and_logs_support/mod.rs"]
mod support;

use git_policy_cli_container_tests::remote_machine_action_words::{
    RentedAction, action_words_line_of, cargo_words_of,
};
use git_policy_cli_container_tests::remote_machine_layout::RENTED_MEMORY_SAMPLES_FILE;
use git_policy_cli_container_tests::remote_machine_log_names::{action_log_of, call_token_of};
use git_policy_cli_container_tests::remote_machine_log_pages::{
    PAGE_END_MARKER, samples_read_line_of, tail_line_of,
};
use git_policy_cli_container_tests::remote_machine_steps::run_in_the_machine;
use serde_json::Value;
use std::fs;
use std::thread;
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};
use support::build_targets::{target_selection_of, task_run_words_of};
use support::fixture::{
    fixture_document, fixture_strings, fixture_text, fixture_u64,
};
use support::folder_machine::{
    FolderMachineFixture, MACHINE_NAME,
};
use support::shell::{
    CHANGED_LONG_BEFORE_THE_BUILD_MS, SHELL_BOUND, ShellFixture, TreeFixture,
    changed_sources_line, modified_milliseconds, set_time_of,
};

const MILLISECONDS_IN_A_SECOND: f64 = 1_000.0;
const CALL_BOUND_MS: i64 = 70_000;
const CALL_STEP_PAUSE: &str = "0.2";
const CLIPPY_TEXT: &str = "clippy line one\nclippy line two\nclippy line three\n";
const TEST_TEXT: &str = "test line one\ntest line two\ntest line three\n";
const OTHER_CALL_TOKEN: &str = "a-call-that-ended";
const THIS_CALL_TOKEN: &str = "this-call";
const OTHER_CALL_TEXT: &str = "the other call said this\nand then said this\nDONE=0\n";
const THIS_CALL_TEXT: &str = "this call said this\n";
const THIS_CALL_SCRIPT: &str = "echo \"this call said this\"\nexit 1";

fn clippy_script() -> String {
    return format!(
        "echo \"clippy line one\"\nsleep {CALL_STEP_PAUSE}\necho \"clippy line two\"\nsleep {CALL_STEP_PAUSE}\necho \"clippy line three\""
    );
}

fn test_script() -> String {
    return format!(
        "echo \"test line one\"\nsleep {CALL_STEP_PAUSE}\necho \"test line two\"\nsleep {CALL_STEP_PAUSE}\necho \"test line three\"\nexit 2"
    );
}

fn lowercase_hex_word(
    word: &str,
    alphabet: &str,
) -> bool {
    if word.is_empty() {
        return false;
    }
    for character in word.chars() {
        if !alphabet.contains(character) {
            return false;
        }
    }
    return true;
}

#[test]
fn two_spaced_filters_reach_cargo_as_two_arguments() {
    let document: Value = fixture_document();
    let filters: Vec<String> = fixture_strings(
        &document,
        &["command", "twoSpacedFilters", "filters"],
    );
    let words: Vec<String> = cargo_words_of(RentedAction::Test, filters.as_slice());
    assert_eq!(
        words,
        fixture_strings(&document, &["command", "twoSpacedFilters", "words"])
    );
    let line: String = action_words_line_of(words.as_slice());
    assert_eq!(
        line,
        fixture_text(&document, &["command", "twoSpacedFilters", "line"])
    );
    let fixture: ShellFixture = ShellFixture::new("two-spaced-filters");
    let programs: std::path::PathBuf = fixture.root().join("path");
    fixture.write_program(
        &programs,
        "cargo",
        "#!/bin/sh\nprintf '%s\\000' \"$@\"\n",
    );
    let ran: std::process::Output = fixture.run_sh(line.as_str(), Some(programs.as_path()));
    assert_eq!(ran.status.code(), Some(0));
    assert!(
        ran.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(ran.stderr.as_slice())
    );
    let stdout_text: String = String::from_utf8_lossy(ran.stdout.as_slice()).into_owned();
    let mut received: Vec<String> = stdout_text.split('\0').map(String::from).collect();
    assert_eq!(received.pop(), Some(String::new()));
    assert_eq!(
        received,
        fixture_strings(&document, &["command", "twoSpacedFilters", "received"])
    );
    assert_eq!(
        &received[received.len().saturating_sub(filters.len())..],
        filters.as_slice()
    );
}

#[test]
fn samples_line_is_one_shell_line_reading_the_samples_file() {
    let document: Value = fixture_document();
    let line: String = samples_read_line_of();
    assert_eq!(
        line,
        fixture_text(&document, &["command", "samplesRead", "line"])
    );
    let fixture: ShellFixture = ShellFixture::new("samples-read-line");
    let samples_text: &str = fixture_text(&document, &["command", "samplesRead", "text"]);
    let host_path: std::path::PathBuf =
        fixture.write_machine_file(RENTED_MEMORY_SAMPLES_FILE, samples_text);
    let shell_line: String = line.replace(
        RENTED_MEMORY_SAMPLES_FILE,
        host_path.to_string_lossy().as_ref(),
    );
    let ran: std::process::Output = fixture.run_sh(shell_line.as_str(), None);
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(ran.stderr.as_slice()), "");
    assert_eq!(String::from_utf8_lossy(ran.stdout.as_slice()), samples_text);
}

#[test]
fn tail_line_is_one_shell_line_with_unprinted_lines_and_marker() {
    let document: Value = fixture_document();
    let log_path: &str = fixture_text(&document, &["command", "tailRead", "logPath"]);
    let from_line: u64 = fixture_u64(&document, &["command", "tailRead", "fromLine"]);
    let log_lines: Vec<String> = fixture_strings(&document, &["command", "tailRead", "logLines"]);
    let fixture: ShellFixture = ShellFixture::new("tail-read-line");
    let host_path: std::path::PathBuf =
        fixture.write_machine_file(log_path, log_lines.join("").as_str());
    let line: String = tail_line_of(log_path, from_line);
    assert_eq!(line, fixture_text(&document, &["command", "tailRead", "line"]));
    let expected: &str = fixture_text(&document, &["command", "tailRead", "expected"]);
    assert!(expected.ends_with(PAGE_END_MARKER));
    let shell_line: String = line.replace(log_path, host_path.to_string_lossy().as_ref());
    let ran: std::process::Output = fixture.run_sh(shell_line.as_str(), None);
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(ran.stderr.as_slice()), "");
    assert_eq!(String::from_utf8_lossy(ran.stdout.as_slice()), expected);
}

#[test]
fn tree_steps_give_changed_source_newer_time_than_build_output() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-changed-while-build-ran");
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    let build_output: std::path::PathBuf = tree.plant_build_output();
    let changed_source: std::path::PathBuf = tree.worktree.join("src").join("a.rs");
    fs::write(changed_source.as_path(), "one, changed while the build ran\n")
        .expect("changed source");
    set_time_of(changed_source.as_path(), CHANGED_LONG_BEFORE_THE_BUILD_MS);
    tree.archive_worktree();
    let second: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(second.status, 0);
    let arrived_at: f64 = modified_milliseconds(tree.repository_file("src/a.rs").as_path());
    let build_at: f64 = modified_milliseconds(build_output.as_path());
    assert!(arrived_at > build_at, "{arrived_at} <= {build_at}");
    assert_eq!(
        changed_sources_line(second.output().as_str()),
        fixture_text(&document, &["command", "treeSteps", "changedSourceLine"])
    );
}

#[test]
fn tree_steps_name_only_changed_source_then_none() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-changed-and-none");
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    let changed_source: std::path::PathBuf = tree.worktree.join("src").join("a.rs");
    fs::write(changed_source.as_path(), "one, changed\n").expect("changed source");
    tree.archive_worktree();
    let changed_call: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(changed_call.status, 0);
    let changed_line: String = changed_sources_line(changed_call.output().as_str());
    assert!(changed_line.contains("src/a.rs"));
    assert!(!changed_line.contains("src/b.rs"));
    assert_eq!(
        changed_line,
        fixture_text(&document, &["command", "treeSteps", "changedSourceLine"])
    );
    let unchanged_call: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(unchanged_call.status, 0);
    let unchanged_line: String = changed_sources_line(unchanged_call.output().as_str());
    assert!(unchanged_line.contains("none"));
    assert_eq!(
        unchanged_line,
        fixture_text(&document, &["command", "treeSteps", "nothingChangedLine"])
    );
}

#[test]
fn tree_steps_keep_untouched_file_time() {
    let tree: TreeFixture = TreeFixture::new("tree-untouched-time");
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    let build_output: std::path::PathBuf = tree.plant_build_output();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    let arrived_at: f64 = modified_milliseconds(tree.repository_file("src/b.rs").as_path());
    let worktree_at: f64 =
        modified_milliseconds(tree.worktree.join("src").join("b.rs").as_path());
    let build_at: f64 = modified_milliseconds(build_output.as_path());
    assert!(arrived_at < build_at, "{arrived_at} >= {build_at}");
    assert_eq!(
        (arrived_at / MILLISECONDS_IN_A_SECOND).floor(),
        (worktree_at / MILLISECONDS_IN_A_SECOND).floor()
    );
}

#[test]
fn tree_steps_give_added_file_this_unpack_time() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-added-file");
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    let build_output: std::path::PathBuf = tree.plant_build_output();
    let added_source: std::path::PathBuf = tree.worktree.join("src").join("added.rs");
    fs::write(added_source.as_path(), "three\n").expect("added source");
    set_time_of(added_source.as_path(), CHANGED_LONG_BEFORE_THE_BUILD_MS);
    tree.archive_worktree();
    let call: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(call.status, 0);
    let line: String = changed_sources_line(call.output().as_str());
    assert_eq!(
        line,
        fixture_text(&document, &["command", "treeSteps", "addedSourceLine"])
    );
    assert!(line.contains("src/added.rs"));
    let arrived_at: f64 =
        modified_milliseconds(tree.repository_file("src/added.rs").as_path());
    assert!(arrived_at > modified_milliseconds(build_output.as_path()));
}

#[test]
fn tree_steps_delete_file_ends_zero_with_none() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-deleted-file");
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    fs::remove_file(tree.worktree.join("src").join("a.rs").as_path()).expect("deleted source");
    tree.archive_worktree();
    let call: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(call.status, 0);
    let line: String = changed_sources_line(call.output().as_str());
    assert!(line.contains("none"));
    assert_eq!(
        line,
        fixture_text(&document, &["command", "treeSteps", "nothingChangedLine"])
    );
}

#[test]
fn tree_steps_other_action_reports_changed_source() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-other-action");
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    let build_output: std::path::PathBuf = tree.plant_build_output();
    let changed_source: std::path::PathBuf = tree.worktree.join("src").join("a.rs");
    fs::write(
        changed_source.as_path(),
        "one, changed before the test action built\n",
    )
    .expect("changed source");
    set_time_of(changed_source.as_path(), CHANGED_LONG_BEFORE_THE_BUILD_MS);
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Test, true).status, 0);
    let other_action: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(other_action.status, 0);
    let line: String = changed_sources_line(other_action.output().as_str());
    assert!(line.contains("src/a.rs"));
    assert_eq!(
        line,
        fixture_text(&document, &["command", "treeSteps", "changedSourceLine"])
    );
    let arrived_at: f64 = modified_milliseconds(tree.repository_file("src/a.rs").as_path());
    assert!(arrived_at > modified_milliseconds(build_output.as_path()));
}

#[test]
fn tree_steps_keep_comparison_when_action_does_not_adopt() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-unadopted-comparison");
    tree.archive_worktree();
    assert_eq!(tree.run_steps(RentedAction::Check, true).status, 0);
    let changed_source: std::path::PathBuf = tree.worktree.join("src").join("a.rs");
    fs::write(
        changed_source.as_path(),
        "one, changed while the action failed\n",
    )
    .expect("changed source");
    tree.archive_worktree();
    let unadopted: support::shell::TreeRun = tree.run_steps(RentedAction::Check, false);
    assert_eq!(unadopted.status, 0);
    let next_call: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(next_call.status, 0);
    let line: String = changed_sources_line(next_call.output().as_str());
    assert!(line.contains("src/a.rs"));
    assert_eq!(
        line,
        fixture_text(&document, &["command", "treeSteps", "changedSourceLine"])
    );
}

#[test]
fn tree_steps_refuse_escaped_filename() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-escaped-name");
    let escaped_path: std::path::PathBuf = tree.worktree.join("src").join("a\\b.rs");
    fs::write(escaped_path.as_path(), "one\n").expect("escaped name fixture");
    tree.archive_worktree();
    let call: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(call.status, 1);
    assert!(call.stderr.contains("sha256sum writes escaped"));
    assert_eq!(
        call.stderr,
        fixture_text(&document, &["command", "treeSteps", "escapedNameStderr"])
    );
}

#[test]
fn tree_steps_first_unpack_says_every_file() {
    let document: Value = fixture_document();
    let tree: TreeFixture = TreeFixture::new("tree-first-unpack");
    tree.archive_worktree();
    let started_at: SystemTime = SystemTime::now();
    let call: support::shell::TreeRun = tree.run_steps(RentedAction::Check, true);
    assert_eq!(call.status, 0);
    let line: String = changed_sources_line(call.output().as_str());
    assert!(line.contains("every file"));
    assert_eq!(
        line,
        fixture_text(&document, &["command", "treeSteps", "everyFileLine"])
    );
    let arrived_at: f64 = modified_milliseconds(tree.repository_file("src/a.rs").as_path());
    let started_ms: f64 = started_at
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_secs_f64()
        * MILLISECONDS_IN_A_SECOND;
    assert!(arrived_at >= started_ms, "{arrived_at} < {started_ms}");
    assert!(SHELL_BOUND.as_secs() > 0);
}

#[test]
fn build_archive_target_selects_every_target_the_btrfs_host_task_does() {
    let archive_words: Vec<String> = task_run_words_of("native:test:archive");
    let btrfs_words: Vec<String> = task_run_words_of("native:test:host:btrfs");
    let archive_selection: Vec<String> = target_selection_of(archive_words.as_slice());
    let btrfs_selection: Vec<String> = target_selection_of(btrfs_words.as_slice());
    assert_eq!(archive_selection, btrfs_selection);
    assert!(archive_selection.contains(&String::from("--all-targets")));
    assert!(btrfs_selection.contains(&String::from("--all-targets")));
    let narrower_words: Vec<String> = vec![
        String::from("cargo"),
        String::from("nextest"),
        String::from("run"),
        String::from("--lib"),
    ];
    let narrower_selection: Vec<String> = target_selection_of(narrower_words.as_slice());
    assert_eq!(narrower_selection, vec![String::from("--lib")]);
    assert_ne!(narrower_selection, archive_selection);
}

#[test]
fn action_log_for_generated_token_is_one_file_name() {
    let document: Value = fixture_document();
    let characters: &str = fixture_text(&document, &["logNames", "fileNameCharacters"]);
    for action in [
        RentedAction::Check,
        RentedAction::Clippy,
        RentedAction::Test,
        RentedAction::TestBinary,
    ] {
        let token: String = call_token_of();
        let name: String = action_log_of(action, token.as_str());
        for character in name.chars() {
            assert!(
                characters.contains(character),
                "{name} holds a character outside the file-name set: {character:?}"
            );
        }
        assert!(!name.contains('/'));
        assert!(name.ends_with(".log"));
        assert!(name.contains(action.as_str()));
        assert!(name.contains(token.as_str()));
    }
}

#[test]
fn call_token_is_lowercase_hex_and_planted_uppercase_is_rejected() {
    let document: Value = fixture_document();
    let token_length: u64 = fixture_u64(&document, &["logNames", "tokenLength"]);
    let alphabet: &str = fixture_text(&document, &["logNames", "lowercaseHexCharacters"]);
    let planted: &str = fixture_text(&document, &["logNames", "plantedUppercaseToken"]);
    let token: String = call_token_of();
    assert_eq!(token.len() as u64, token_length);
    assert!(lowercase_hex_word(token.as_str(), alphabet));
    let other: String = call_token_of();
    assert_ne!(token, other);
    assert_eq!(planted.len() as u64, token_length);
    assert!(
        !lowercase_hex_word(planted, alphabet),
        "planted uppercase token must fail the lowercase-only check"
    );
}

#[test]
fn two_calls_of_different_actions_keep_lines_and_statuses_apart() {
    let machine: FolderMachineFixture =
        FolderMachineFixture::new("two-calls-one-machine", MACHINE_NAME);
    let clippy_token: String = call_token_of();
    let test_token: String = call_token_of();
    assert_ne!(clippy_token, test_token);
    let clippy_log: String = action_log_of(RentedAction::Clippy, clippy_token.as_str());
    let test_log: String = action_log_of(RentedAction::Test, test_token.as_str());
    let clippy_program: String = clippy_script();
    let test_program: String = test_script();
    let machine_ref: &FolderMachineFixture = &machine;
    let (clippy_result, test_result) = thread::scope(|scope| {
        let clippy_machine: &FolderMachineFixture = machine_ref;
        let clippy_chosen = machine.chosen();
        let clippy_backend = machine.backend();
        let clippy_log_name: String = clippy_log.clone();
        let clippy_handle = scope.spawn(move || {
            let mut runner = clippy_machine.runner();
            let mut printed: String = String::new();
            let mut write = |text: &str| {
                printed.push_str(text);
            };
            let status = run_in_the_machine(
                &mut runner,
                &clippy_chosen,
                clippy_program.as_str(),
                clippy_log_name.as_str(),
                CALL_BOUND_MS,
                &clippy_backend,
                false,
                &mut write,
            )
            .expect("clippy call ends");
            return (status, printed);
        });
        let test_machine: &FolderMachineFixture = machine_ref;
        let test_chosen = machine.chosen();
        let test_backend = machine.backend();
        let test_log_name: String = test_log.clone();
        let test_handle = scope.spawn(move || {
            let mut runner = test_machine.runner();
            let mut printed: String = String::new();
            let mut write = |text: &str| {
                printed.push_str(text);
            };
            let status = run_in_the_machine(
                &mut runner,
                &test_chosen,
                test_program.as_str(),
                test_log_name.as_str(),
                CALL_BOUND_MS,
                &test_backend,
                false,
                &mut write,
            )
            .expect("test call ends");
            return (status, printed);
        });
        return (
            clippy_handle.join().expect("clippy call joins"),
            test_handle.join().expect("test call joins"),
        );
    });
    assert_eq!(clippy_result.0, 0);
    assert_eq!(clippy_result.1, CLIPPY_TEXT);
    assert_eq!(test_result.0, 2);
    assert_eq!(test_result.1, TEST_TEXT);
    let clippy_log_text: String = fs::read_to_string(machine.shared_file(clippy_log.as_str()))
        .expect("clippy log is written");
    assert!(clippy_log_text.contains("clippy line one"));
    assert!(clippy_log_text.contains("DONE=0"));
    assert!(!clippy_log_text.contains("test line one"));
    let test_log_text: String = fs::read_to_string(machine.shared_file(test_log.as_str()))
        .expect("test log is written");
    assert!(test_log_text.contains("test line one"));
    assert!(test_log_text.contains("DONE=2"));
    assert!(!test_log_text.contains("clippy line one"));
}

#[test]
fn another_calls_log_is_not_this_calls_answer_and_stays() {
    let machine: FolderMachineFixture =
        FolderMachineFixture::new("leftover-call-log", MACHINE_NAME);
    let other_name: String = action_log_of(RentedAction::Clippy, OTHER_CALL_TOKEN);
    let other_path: std::path::PathBuf = machine.shared_file(other_name.as_str());
    fs::write(other_path.as_path(), OTHER_CALL_TEXT).expect("other call log");
    let this_name: String = action_log_of(RentedAction::Clippy, THIS_CALL_TOKEN);
    let mut runner = machine.runner();
    let chosen = machine.chosen();
    let backend = machine.backend();
    let mut printed: String = String::new();
    let mut write = |text: &str| {
        printed.push_str(text);
    };
    let status = run_in_the_machine(
        &mut runner,
        &chosen,
        THIS_CALL_SCRIPT,
        this_name.as_str(),
        CALL_BOUND_MS,
        &backend,
        false,
        &mut write,
    )
    .expect("this call ends");
    assert_eq!(status, 1);
    assert_eq!(printed, THIS_CALL_TEXT);
    assert_eq!(
        fs::read_to_string(other_path.as_path()).expect("other call log stays"),
        OTHER_CALL_TEXT
    );
    let this_log_text: String = fs::read_to_string(machine.shared_file(this_name.as_str()))
        .expect("this call log is written");
    assert!(this_log_text.contains("this call said this"));
    assert!(this_log_text.contains("DONE=1"));
    assert!(!this_log_text.contains("the other call said this"));
}
