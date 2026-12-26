//! Replays command,
//! script,
//! memory sample,
//! log page and follow cases.

use super::support::{
    assert_error,
    input_string_list,
    input_text,
    object_value,
    ok_value,
    string_array,
};
use git_policy_cli_container_tests::remote_machine_action_words::{
    RentedAction,
    action_words_line_of,
    cargo_words_of,
    sidecar_check_lines_of,
};
use git_policy_cli_container_tests::remote_machine_log_follow::{
    LogPage,
    PageEnd,
    PageRead,
    follow_guest_log_with,
    log_page_of,
};
use git_policy_cli_container_tests::remote_machine_log_pages::{
    peak_memory_of_samples,
    samples_read_line_of,
    tail_line_of,
};
use git_policy_cli_container_tests::remote_machine_script::{
    action_script_of,
    tree_manifest_adoption_line_of,
    tree_manifest_files_of,
    tree_steps_lines_of,
};
use git_policy_cli_container_tests::rented_commit_source::RentedFetchedCommit;
use git_policy_cli_container_tests::rented_options_timeline::MemoryPeak;
use serde_json::Value;
use std::collections::VecDeque;

const FIXTURE_LOG: &str = "rented-action-clippy-9f2c1d0e5b7a4c3f.log";

fn action_of(input: &Value) -> RentedAction {
    return RentedAction::parse(input_text(input, "action")).expect("known action");
}

fn fetched_commit_of(input: &Value) -> Option<RentedFetchedCommit> {
    let fetched: &Value = input.get("fetchedCommit")?;
    if fetched.is_null() {
        return None;
    }
    return Some(RentedFetchedCommit {
        commit: fetched["commit"].as_str().expect("commit").to_owned(),
        remote_url: fetched["remoteUrl"]
            .as_str()
            .expect("remote url")
            .to_owned(),
    });
}

fn peak_value(peak: MemoryPeak) -> Value {
    return match peak {
        MemoryPeak::NotFound => object_value(vec![("found", Value::Bool(false))]),
        MemoryPeak::Found {
            peak_mib,
        } => object_value(vec![
            ("found", Value::Bool(true)),
            ("peakMib", Value::from(peak_mib as i64)),
        ]),
    };
}

fn page_value(page: &LogPage) -> Value {
    let ended: Value = match &page.ended {
        PageEnd::NotFound => object_value(vec![("found", Value::Bool(false))]),
        PageEnd::Ended(status) => object_value(vec![
            ("found", Value::Bool(true)),
            ("status", Value::String(status.clone())),
        ]),
    };
    return object_value(vec![
        ("text", Value::String(page.text.clone())),
        ("lines", Value::from(page.lines)),
        ("ended", ended),
    ]);
}

fn replay_cargo_words(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let words: Vec<String> = cargo_words_of(
        action_of(input),
        input_string_list(input, "filterWords").as_slice(),
    );
    assert_eq!(
        string_array(words.as_slice()),
        *ok_value(expected, id),
        "case {id}"
    );
}

fn replay_action_words_line(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let words: Vec<String> = input_string_list(input, "words");
    let line: String = action_words_line_of(words.as_slice());
    assert_eq!(Value::String(line), *ok_value(expected, id), "case {id}");
}

fn replay_tree_manifest_files(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let files = tree_manifest_files_of(input_text(input, "machineRoot"), action_of(input));
    let actual: Value = object_value(vec![
        ("lastUnpack", Value::String(files.last_unpack)),
        ("thisUnpack", Value::String(files.this_unpack)),
        ("changedSources", Value::String(files.changed_sources)),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn replay_tree_steps(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let fetched: Option<RentedFetchedCommit> = fetched_commit_of(input);
    let lines: Vec<String> = tree_steps_lines_of(
        input_text(input, "machineRoot"),
        input_text(input, "archivePath"),
        action_of(input),
        fetched.as_ref(),
    );
    assert_eq!(
        string_array(lines.as_slice()),
        *ok_value(expected, id),
        "case {id}"
    );
}

fn replay_action_script(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let words: Vec<String> = input_string_list(input, "words");
    let fetched: Option<RentedFetchedCommit> = fetched_commit_of(input);
    let script: String = action_script_of(
        words.as_slice(),
        input_text(input, "archivePath"),
        action_of(input),
        fetched.as_ref(),
    );
    assert_eq!(Value::String(script), *ok_value(expected, id), "case {id}");
}

fn replay_follow(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let finish_timeout: i64 = input
        .get("finishTimeoutMilliseconds")
        .and_then(Value::as_i64)
        .unwrap_or(60_000);
    let summarize: bool = input["summarizeNotRunControls"].as_bool().unwrap_or(false);
    let mut queue: VecDeque<String> = VecDeque::new();
    if let Some(pages) = input["pages"].as_array() {
        for page in pages {
            queue.push_back(page.as_str().expect("page text").to_owned());
        }
    }
    let mut asked: Vec<u64> = Vec::new();
    let mut printed: String = String::new();
    let mut read_page = |from_line: u64| -> PageRead {
        asked.push(from_line);
        return PageRead::of_text(queue.pop_front().unwrap_or_default());
    };
    let mut write = |text: &str| {
        printed.push_str(text);
    };
    let mut now = || -> i64 {
        return 1_000;
    };
    let mut wait = |_milliseconds: i64| {};
    let result = follow_guest_log_with(
        "mvm-zh-fixture",
        FIXTURE_LOG,
        finish_timeout,
        &mut write,
        summarize,
        &mut read_page,
        &mut now,
        &mut wait,
    );
    match result {
        Ok(status) => {
            let asked_values: Vec<Value> =
                asked.iter().map(|line| return Value::from(*line)).collect();
            let actual: Value = object_value(vec![
                ("status", Value::from(status)),
                ("asked", Value::Array(asked_values)),
                ("printed", Value::String(printed)),
            ]);
            assert_eq!(actual, *ok_value(expected, id), "case {id}");
        }
        Err(error) => assert_error(expected, error.name(), error.message(), id),
    }
}

pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "cargoWordsOf" => replay_cargo_words(input, expected, id),
        "actionWordsLineOf" => replay_action_words_line(input, expected, id),
        "sidecarCheckLinesOf" => {
            assert_eq!(
                string_array(sidecar_check_lines_of().as_slice()),
                *ok_value(expected, id),
                "case {id}"
            );
        }
        "treeManifestFilesOf" => replay_tree_manifest_files(input, expected, id),
        "treeManifestAdoptionLineOf" => {
            let line: String =
                tree_manifest_adoption_line_of(input_text(input, "machineRoot"), action_of(input));
            assert_eq!(Value::String(line), *ok_value(expected, id), "case {id}");
        }
        "actionScriptOf" => replay_action_script(input, expected, id),
        "treeStepsLinesOf" => replay_tree_steps(input, expected, id),
        "samplesReadLineOf" => {
            assert_eq!(
                Value::String(samples_read_line_of()),
                *ok_value(expected, id),
                "case {id}"
            );
        }
        "tailLineOf" => {
            let from_line: u64 = input["fromLine"].as_u64().expect("from line");
            let line: String = tail_line_of(input_text(input, "logPath"), from_line);
            assert_eq!(Value::String(line), *ok_value(expected, id), "case {id}");
        }
        "peakMemoryOfSamples" => {
            let peak: MemoryPeak = peak_memory_of_samples(input_text(input, "text"));
            assert_eq!(peak_value(peak), *ok_value(expected, id), "case {id}");
        }
        "logPageOf" => {
            let page: LogPage = log_page_of(input_text(input, "chunk"));
            assert_eq!(page_value(&page), *ok_value(expected, id), "case {id}");
        }
        "followGuestLog" => replay_follow(input, expected, id),
        _ => return false,
    }
    return true;
}
