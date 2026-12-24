//! Replays the gate command-line fixture cases.

use git_policy_cli_container_tests::gate_arguments::{
    CONTAINER_MEMORY_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CPU_QUOTA_OPTION,
    GATE_CAPS_OPTION_NAMES,
    GateOptions,
    IO_WEIGHT_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    deadline_milliseconds_option,
    gate_caps_from_options,
    gate_options,
    is_whole_number_text,
    number_option,
    repeated_flags,
    text_option,
    whole_number,
};
use git_policy_cli_container_tests::gate_arguments_caps::GateCaps;
use git_policy_cli_container_tests::gate_arguments_error::NativeGateError;
use serde_json::Map;
use serde_json::Value;

use super::gate_arguments_fixture_support::{
    gate_caps_value,
    gate_error_outcome,
    object_of,
    ok_outcome,
    optional_string_list,
    string_array,
    string_list,
    text_at,
    whole_number_value,
};

/// Borrow owned words as `&str` references for the option parser.
fn refs_of(words: &[String]) -> Vec<&str> {
    let mut refs: Vec<&str> = Vec::new();
    for word in words {
        refs.push(word.as_str());
    }
    return refs;
}

/// The option list the TypeScript tests parse for the value readers.
fn test_known_options() -> Vec<&'static str> {
    let mut known: Vec<&'static str> =
        vec!["--repository", "--poll-milliseconds", "--deadline-seconds"];
    known.extend(GATE_CAPS_OPTION_NAMES);
    return known;
}

/// Render parsed gate options for the fixture shape.
fn gate_options_value(options: &GateOptions) -> Value {
    let mut values: Map<String, Value> = Map::new();
    for (key, value) in &options.values {
        values.insert(key.clone(), Value::String(value.clone()));
    }
    let positionals: Vec<String> = options.positionals.clone();
    return object_of(vec![
        ("values", Value::Object(values)),
        ("positionals", string_array(positionals.as_slice())),
    ]);
}

/// Parse the fixture arguments the value readers use.
fn parsed_for_case(
    input: &Value,
    id: &str,
) -> GateOptions {
    let argv: Vec<String> = string_list(&input["argv"]);
    let known: Vec<&'static str> = test_known_options();
    return match gate_options(argv.as_slice(), known.as_slice(), &[]) {
        Ok(options) => options,
        Err(error) => panic!(
            "case {id}: fixture option line refused: {}",
            error.message()
        ),
    };
}

/// Build an outcome for a whole-number read.
fn whole_number_outcome(result: Result<u64, NativeGateError>) -> Value {
    return match result {
        Ok(value) => ok_outcome(whole_number_value(value)),
        Err(error) => gate_error_outcome(&error),
    };
}

/// Replay one gate argument case.
pub fn actual_of(
    operation: &str,
    input: &Value,
    id: &str,
) -> Option<Value> {
    match operation {
        "constants" => {
            let names: Vec<String> = GATE_CAPS_OPTION_NAMES
                .iter()
                .map(|name| return name.to_string())
                .collect();
            return Some(object_of(vec![
                (
                    "cpuQuotaOption",
                    Value::String(CPU_QUOTA_OPTION.to_string()),
                ),
                (
                    "memoryMaxOption",
                    Value::String(MEMORY_MAX_OPTION.to_string()),
                ),
                (
                    "tasksMaxOption",
                    Value::String(TASKS_MAX_OPTION.to_string()),
                ),
                (
                    "ioWeightOption",
                    Value::String(IO_WEIGHT_OPTION.to_string()),
                ),
                (
                    "containerPidsLimitOption",
                    Value::String(CONTAINER_PIDS_LIMIT_OPTION.to_string()),
                ),
                (
                    "containerMemoryOption",
                    Value::String(CONTAINER_MEMORY_OPTION.to_string()),
                ),
                ("gateCapsOptionNames", string_array(names.as_slice())),
            ]));
        }
        "repeatedFlags" => {
            let argv: Vec<String> = string_list(&input["argv"]);
            let known_words: Vec<String> = string_list(&input["knownOptions"]);
            let known: Vec<&str> = refs_of(known_words.as_slice());
            let repeated: Vec<String> = repeated_flags(argv.as_slice(), known.as_slice());
            return Some(string_array(repeated.as_slice()));
        }
        "gateOptions" => {
            let argv: Vec<String> = string_list(&input["argv"]);
            let known_words: Vec<String> = string_list(&input["knownOptions"]);
            let known: Vec<&str> = refs_of(known_words.as_slice());
            let flag_words: Vec<String> = optional_string_list(input, "flagOptions");
            let flags: Vec<&str> = refs_of(flag_words.as_slice());
            let result = gate_options(argv.as_slice(), known.as_slice(), flags.as_slice());
            return Some(match result {
                Ok(options) => ok_outcome(gate_options_value(&options)),
                Err(error) => gate_error_outcome(&error),
            });
        }
        "isWholeNumberText" => {
            return Some(Value::Bool(is_whole_number_text(text_at(input, "text"))));
        }
        "wholeNumber" => {
            let result = whole_number(text_at(input, "text"), text_at(input, "name"));
            return Some(whole_number_outcome(result));
        }
        "textOption" => {
            let options: GateOptions = parsed_for_case(input, id);
            let chosen: String =
                text_option(&options, text_at(input, "name"), text_at(input, "fallback"));
            return Some(Value::String(chosen));
        }
        "numberOption" => {
            let options: GateOptions = parsed_for_case(input, id);
            let fallback: u64 = input["fallback"]
                .as_u64()
                .expect("the fixture number fallback is whole");
            let result = number_option(&options, text_at(input, "name"), fallback);
            return Some(whole_number_outcome(result));
        }
        "deadlineMillisecondsOption" => {
            let options: GateOptions = parsed_for_case(input, id);
            let fallback_seconds: u64 = input["fallbackSeconds"]
                .as_u64()
                .expect("the fixture fallback seconds is whole");
            let result =
                deadline_milliseconds_option(&options, text_at(input, "name"), fallback_seconds);
            return Some(whole_number_outcome(result));
        }
        "gateCapsFromOptions" => {
            let argv: Vec<String> = string_list(&input["argv"]);
            let known_words: Vec<String> = string_list(&input["knownOptions"]);
            let known: Vec<&str> = refs_of(known_words.as_slice());
            let parsed = gate_options(argv.as_slice(), known.as_slice(), &[]);
            let options: GateOptions = match parsed {
                Ok(found) => found,
                Err(error) => {
                    return Some(gate_error_outcome(&error));
                }
            };
            let resolved: Result<GateCaps, NativeGateError> = gate_caps_from_options(&options);
            return Some(match resolved {
                Ok(caps) => ok_outcome(gate_caps_value(&caps)),
                Err(error) => gate_error_outcome(&error),
            });
        }
        _ => return None,
    }
}
