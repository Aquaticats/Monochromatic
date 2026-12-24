//! Replays configuration,
//! options,
//! lines,
//! log names,
//! account wrapping,
//! peak memory and pins cases from the machine controls corpus.

use super::support::{
    assert_error,
    input_string_list,
    input_text,
    object_value,
    ok_value,
    string_array,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    guest_backend_of,
    kind_of,
    kind_word,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_machine_action_words::{
    CHANGED_SOURCES_LINE_START,
    FAIL_FAST_WORD,
    MEMORY_SAMPLE_AWK,
    MEMORY_SAMPLE_SECONDS,
    NO_FAIL_FAST_WORD,
    RentedAction,
    SIDECAR_CHECK_WORDS,
};
use git_policy_cli_container_tests::remote_machine_error::RentedMachineError;
use git_policy_cli_container_tests::remote_machine_interrupt_notice::delete_request_of;
use git_policy_cli_container_tests::remote_machine_layout::{
    RENTED_CRATE_DIR,
    RENTED_MEMORY_SAMPLES_FILE,
    RENTED_REPOSITORY_DIR,
    RENTED_SIDECAR_DIR,
    RENTED_TARGET_DIR,
    repository_dir_of,
};
use git_policy_cli_container_tests::remote_machine_listing::{
    UnreadableListing,
    refusal_of_a_destroys_listing_that_could_not_be_read,
    refusal_of_a_listing_that_could_not_be_read,
};
use git_policy_cli_container_tests::remote_machine_log_names::{
    action_log_of,
    call_token_of,
    fetch_log_of,
    gate_stream_log_of,
    prepare_log_of,
};
use git_policy_cli_container_tests::remote_machine_log_pages::{
    FOLLOW_PAGE_BYTES,
    PAGE_END_MARKER,
};
use git_policy_cli_container_tests::remote_machine_machines_of_a_round::{
    is_a_lower_case_letter,
    line_of_a_machine_that_failed_to_end,
    line_of_ending_a_machine,
    line_of_machines_still_standing,
    line_of_nothing_left_after_a_step_that_failed,
    line_of_nothing_of_the_prefix_left,
    machines_of_the_prefix_other_than,
    prefix_of_the_machines_name,
    refusal_of_a_machine_of_the_prefix_standing,
};
use git_policy_cli_container_tests::remote_machine_options::{
    ACTION_TIMEOUT_MS,
    RENTED_STEPS,
    as_the_account,
    default_log_dir,
    rented_options_of,
    worktree_root,
};
use git_policy_cli_container_tests::remote_machine_peak_memory::peak_memory_of_the_machine_with;
use git_policy_cli_container_tests::rented_options_timeline::MemoryPeak;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

fn listed_kind_of(word: &str) -> GuestBackend {
    let kind = kind_of(word).unwrap_or_else(|| panic!("known backend kind {word}"));
    return guest_backend_of(kind);
}

/// What:
///  Collects every machine-shaped word in one page of text.
/// Why:
///  a pasted example must use a sample name the prefix check refuses,
///  and no page may quietly keep an older round-shaped example beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const word of text.match(/[A-Za-z0-9_<>-]+/g) ?? []) if (carriesAMachineCounter(word)) names.push(word);
/// ```
fn machine_names_in_a_page(text: &str) -> Vec<String> {
    // `name_characters` lists the characters a machine-shaped word may hold in prose and examples.
    let name_characters: &str =
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_<>-";
    // `names` collects every word ending in `-r` and a digit run.
    let mut names: Vec<String> = Vec::new();
    // `current` builds one run of name characters as the scan advances.
    let mut current: String = String::new();
    for character in text.chars().chain(std::iter::once(' ')) {
        if name_characters.contains(character) {
            current.push(character);
            continue;
        }
        if current.is_empty() {
            continue;
        }
        // `word` is the completed run of name characters.
        let word: String = std::mem::take(&mut current);
        // `digits` counts the trailing decimal digits of the word.
        let digits: usize = word
            .chars()
            .rev()
            .take_while(|digit| return digit.is_ascii_digit())
            .count();
        if digits == 0 || digits == word.chars().count() {
            continue;
        }
        // `counter_start` is the character offset where the trailing digit run begins.
        let counter_start: usize = word.chars().count().saturating_sub(digits);
        // `prefix_before_counter` is the two characters before the counter.
        let before: String = word.chars().take(counter_start).collect();
        if before.ends_with("-r") {
            names.push(word);
        }
    }
    return names;
}

/// What:
///  Checks every documented machine-shaped name is the sample and refused by the prefix check.
/// Why:
///  a page's copyable command line must reach no provider,
///  and all pages must use the one sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(namesOfEachPage).toContain('sample-r1');
/// expect([...shown].sort()).toEqual(['sample-r1']);
/// expect(() => prefixOfTheMachinesName({ name })).toThrow(RentedMachineError);
/// ```
#[test]
fn documented_machine_names_are_the_sample_and_refused_by_the_prefix_check() {
    // `root` is the repository root above this sidecar crate.
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root")
        .to_path_buf();
    // `pages` names every documentation page a person types a rented machine command from.
    let pages: [&str; 2] = [
        "package/git-policy/cli/README.md",
        "package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md",
    ];
    // `shown` collects every machine-shaped word across the pages.
    let mut shown: BTreeSet<String> = BTreeSet::new();
    for page in pages {
        // `text` is the page's whole text.
        let text: String = fs::read_to_string(root.join(page))
            .unwrap_or_else(|error| panic!("page {page} reads: {error}"));
        // `names` are the machine-shaped words in this page.
        let names: Vec<String> = machine_names_in_a_page(text.as_str());
        assert!(
            names.iter().any(|name| return name == "sample-r1"),
            "page {page} shows sample-r1 in {names:?}"
        );
        for name in names {
            shown.insert(name);
        }
    }
    assert_eq!(
        shown.into_iter().collect::<Vec<String>>(),
        vec![String::from("sample-r1")]
    );
    for name in ["sample-r1"] {
        let refusal = prefix_of_the_machines_name(name)
            .expect_err("a documented sample name must be refused");
        assert_eq!(refusal.name(), RentedMachineError::NAME);
    }
}

fn peak_value(peak: MemoryPeak) -> Value {
    return match peak {
        MemoryPeak::NotFound => object_value(vec![("found", Value::Bool(false))]),
        MemoryPeak::Found {
            peak_mib,
        } => {
            let reading: i64 = peak_mib as i64;
            object_value(vec![
                ("found", Value::Bool(true)),
                ("peakMib", Value::from(reading)),
            ])
        }
    };
}

fn replay_configuration(
    expected: &Value,
    id: &str,
) {
    let actions: Vec<RentedAction> = vec![
        RentedAction::Check,
        RentedAction::Clippy,
        RentedAction::Test,
        RentedAction::TestBinary,
    ];
    let mut rented_action_words = serde_json::Map::new();
    for action in actions {
        let words: Vec<String> = action
            .words()
            .iter()
            .map(|word| return (*word).to_owned())
            .collect();
        rented_action_words.insert(action.as_str().to_owned(), string_array(words.as_slice()));
    }
    let steps: Vec<String> = RENTED_STEPS
        .iter()
        .map(|step| return (*step).to_owned())
        .collect();
    let sidecar: Vec<String> = SIDECAR_CHECK_WORDS
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let repo_root: String = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repo root")
        .to_string_lossy()
        .into_owned();
    let actual: Value = object_value(vec![
        ("rentedActionWords", Value::Object(rented_action_words)),
        (
            "noFailFastWord",
            Value::String(NO_FAIL_FAST_WORD.to_owned()),
        ),
        ("failFastWord", Value::String(FAIL_FAST_WORD.to_owned())),
        (
            "changedSourcesLineStart",
            Value::String(CHANGED_SOURCES_LINE_START.to_owned()),
        ),
        ("repositoryDirOf", Value::String(repository_dir_of("/m"))),
        (
            "rentedRepositoryDir",
            Value::String(RENTED_REPOSITORY_DIR.to_owned()),
        ),
        (
            "rentedTargetDir",
            Value::String(RENTED_TARGET_DIR.to_owned()),
        ),
        ("rentedCrateDir", Value::String(RENTED_CRATE_DIR.to_owned())),
        (
            "rentedSidecarDir",
            Value::String(RENTED_SIDECAR_DIR.to_owned()),
        ),
        ("sidecarCheckWords", string_array(sidecar.as_slice())),
        (
            "rentedMemorySamplesFile",
            Value::String(RENTED_MEMORY_SAMPLES_FILE.to_owned()),
        ),
        (
            "memorySampleSeconds",
            Value::String(MEMORY_SAMPLE_SECONDS.to_owned()),
        ),
        (
            "memorySampleAwk",
            Value::String(MEMORY_SAMPLE_AWK.to_owned()),
        ),
        ("rentedSteps", string_array(steps.as_slice())),
        ("actionTimeoutMs", Value::from(ACTION_TIMEOUT_MS)),
        (
            "defaultLogDirEndsWithTarget",
            Value::Bool(
                default_log_dir().ends_with("/package/git-policy/cli/target/rented-machine-logs"),
            ),
        ),
        (
            "worktreeRootIsRepositoryRoot",
            Value::Bool(worktree_root() == repo_root),
        ),
        ("pageEndMarker", Value::String(PAGE_END_MARKER.to_owned())),
        ("followPageBytes", Value::from(FOLLOW_PAGE_BYTES)),
        ("followIntervalMs", Value::from(2000)),
        (
            "rentedMachineErrorName",
            Value::String(RentedMachineError::NAME.to_owned()),
        ),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn replay_options(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let argv: Vec<String> = input_string_list(input, "argv");
    match rented_options_of(argv.as_slice()) {
        Ok(options) => {
            let filters: Value = string_array(options.filter_words.as_slice());
            let actual: Value = object_value(vec![
                ("step", Value::String(options.step.as_str().to_owned())),
                ("name", Value::String(options.name)),
                ("filterWords", filters),
            ]);
            assert_eq!(actual, *ok_value(expected, id), "case {id}");
        }
        Err(error) => assert_error(expected, error.name(), error.message(), id),
    }
}

fn replay_prefix(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let name: &str = input_text(input, "name");
    match prefix_of_the_machines_name(name) {
        Ok(prefix) => assert_eq!(Value::String(prefix), *ok_value(expected, id), "case {id}"),
        Err(error) => assert_error(expected, error.name(), error.message(), id),
    }
}

fn replay_line(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let value: String = match operation {
        "lineOfEndingAMachine" => line_of_ending_a_machine(
            input_text(input, "name"),
            input_text(input, "prefix"),
            input_text(input, "backendKind"),
        ),
        "lineOfMachinesStillStanding" => line_of_machines_still_standing(
            input_text(input, "prefix"),
            input_string_list(input, "standing").as_slice(),
            input["ended"].as_u64().expect("ended") as usize,
            input_string_list(input, "removeWords").as_slice(),
            input_text(input, "backendKind"),
        ),
        "lineOfAMachineThatFailedToEnd" => line_of_a_machine_that_failed_to_end(
            input_text(input, "name"),
            input_text(input, "reason"),
            input_text(input, "backendKind"),
        ),
        "lineOfNothingOfThePrefixLeft" => line_of_nothing_of_the_prefix_left(
            input_text(input, "prefix"),
            input["ended"].as_u64().expect("ended") as usize,
            input_text(input, "backendKind"),
        ),
        "lineOfNothingLeftAfterAStepThatFailed" => {
            let failed_names: Vec<String> = input["failed"]
                .as_array()
                .expect("failed entries")
                .iter()
                .map(|entry| return entry["name"].as_str().expect("failed name").to_owned())
                .collect();
            line_of_nothing_left_after_a_step_that_failed(
                input_text(input, "prefix"),
                failed_names.as_slice(),
                input["ended"].as_u64().expect("ended") as usize,
                input_text(input, "backendKind"),
            )
        }
        _ => panic!("unexpected line operation {operation}"),
    };
    assert_eq!(Value::String(value), *ok_value(expected, id), "case {id}");
}

fn replay_listing_refusal(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let listing_value: &Value = &input["listing"];
    let listing = UnreadableListing {
        command: listing_value["command"]
            .as_str()
            .expect("command")
            .to_owned(),
        said: listing_value["said"].as_str().expect("said").to_owned(),
    };
    let value: String = if operation == "refusalOfAListingThatCouldNotBeRead" {
        refusal_of_a_listing_that_could_not_be_read(input_text(input, "name"), &listing)
    } else {
        refusal_of_a_destroys_listing_that_could_not_be_read(input_text(input, "prefix"), &listing)
    };
    assert_eq!(Value::String(value), *ok_value(expected, id), "case {id}");
}

fn replay_log_names(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let token: Option<&str> = input.get("callToken").and_then(Value::as_str);
    let value: Value = match operation {
        "actionLogOf" => {
            let action = RentedAction::parse(input_text(input, "action")).expect("known action");
            Value::String(action_log_of(action, token.expect("token")))
        }
        "gateStreamLogOf" => Value::String(gate_stream_log_of(token.expect("token"))),
        "prepareLogOf" => Value::String(prepare_log_of(token.expect("token"))),
        "fetchLogOf" => Value::String(fetch_log_of(token.expect("token"))),
        "callTokenShape" => {
            let first: String = call_token_of();
            let second: String = call_token_of();
            let hex: bool = !first.is_empty()
                && first
                    .chars()
                    .all(|character| return character.is_ascii_hexdigit());
            object_value(vec![
                ("length", Value::from(first.len() as u64)),
                ("hex", Value::Bool(hex)),
                ("distinct", Value::Bool(first != second)),
            ])
        }
        _ => panic!("unexpected log name operation {operation}"),
    };
    assert_eq!(value, *ok_value(expected, id), "case {id}");
}

fn replay_account(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let backend: GuestBackend = listed_kind_of(input_text(input, "kind"));
    let account: GuestBackend = as_the_account(&backend);
    let action_words: Value = match &account.action_words {
        Some(words) => string_array(words.as_slice()),
        None => Value::Null,
    };
    let commands_run_as_root: Value = match account.commands_run_as_root {
        Some(value) => Value::Bool(value),
        None => Value::Null,
    };
    let actual: Value = object_value(vec![
        ("kind", Value::String(kind_word(account.kind).to_owned())),
        ("rootWords", string_array(account.root_words.as_slice())),
        ("actionWords", action_words),
        ("commandsRunAsRoot", commands_run_as_root),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn replay_peak_machine(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let chosen: GuestFacts = GuestFacts {
        name: String::from("fixture"),
        log_dir: String::from("/logs"),
    };
    let backend: GuestBackend = listed_kind_of("libvirt");
    let text: String = input_text(input, "text").to_owned();
    let peak: MemoryPeak =
        peak_memory_of_the_machine_with(&chosen, &backend, |_, _| return text.clone());
    assert_eq!(peak_value(peak), *ok_value(expected, id), "case {id}");
}

pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "configuration" => replay_configuration(expected, id),
        "rentedOptionsOf" => replay_options(input, expected, id),
        "prefixOfTheMachinesName" => replay_prefix(input, expected, id),
        "isALowerCaseLetter" => {
            let actual: bool = is_a_lower_case_letter(input_text(input, "character"));
            assert_eq!(Value::Bool(actual), *ok_value(expected, id), "case {id}");
        }
        "machinesOfThePrefixOtherThan" => {
            let names: Vec<String> = input_string_list(input, "names");
            let filtered: Vec<String> =
                machines_of_the_prefix_other_than(names.as_slice(), input_text(input, "name"));
            assert_eq!(
                string_array(filtered.as_slice()),
                *ok_value(expected, id),
                "case {id}"
            );
        }
        "refusalOfAMachineOfThePrefixStanding" => {
            let value: String = refusal_of_a_machine_of_the_prefix_standing(
                input_string_list(input, "names").as_slice(),
                input_text(input, "prefix"),
                input_string_list(input, "removeWords").as_slice(),
                input_text(input, "backendKind"),
            );
            assert_eq!(Value::String(value), *ok_value(expected, id), "case {id}");
        }
        "lineOfEndingAMachine"
        | "lineOfMachinesStillStanding"
        | "lineOfAMachineThatFailedToEnd"
        | "lineOfNothingOfThePrefixLeft"
        | "lineOfNothingLeftAfterAStepThatFailed" => replay_line(operation, input, expected, id),
        "deleteRequestOf" => {
            let value: String = delete_request_of(
                input_text(input, "name"),
                input_string_list(input, "removeWords").as_slice(),
            );
            assert_eq!(Value::String(value), *ok_value(expected, id), "case {id}");
        }
        "refusalOfAListingThatCouldNotBeRead" | "refusalOfADestroysListingThatCouldNotBeRead" => {
            replay_listing_refusal(operation, input, expected, id);
        }
        "actionLogOf" | "gateStreamLogOf" | "prepareLogOf" | "fetchLogOf" | "callTokenShape" => {
            replay_log_names(operation, input, expected, id);
        }
        "asTheAccount" => replay_account(input, expected, id),
        "peakMemoryOfTheMachine" => replay_peak_machine(input, expected, id),
        _ => return false,
    }
    return true;
}
