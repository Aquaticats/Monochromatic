//! Shared fixture readers,
//! value builders and scripted program runner.

use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use serde_json::{
    Map,
    Value,
};
use std::collections::HashMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

pub const MVM_VERBS: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];

pub fn fixture_document() -> Value {
    let text: &str = include_str!("../../fixtures/machine-controls/cases.json");
    return serde_json::from_str(text).expect("machine controls corpus is JSON");
}

pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(String::from(key), value);
    }
    return Value::Object(map);
}

pub fn string_array(values: &[String]) -> Value {
    return Value::Array(
        values
            .iter()
            .map(|value| return Value::String(value.clone()))
            .collect(),
    );
}

pub fn value_strings(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("a JSON string list");
    return items
        .iter()
        .map(|item| return item.as_str().expect("a JSON string").to_owned())
        .collect();
}

pub fn input_text<'a>(
    input: &'a Value,
    key: &str,
) -> &'a str {
    return input
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("input text field {key}"));
}

pub fn input_string_list(
    input: &Value,
    key: &str,
) -> Vec<String> {
    return value_strings(input.get(key).expect("input string list"));
}

pub fn assert_error(
    expected: &Value,
    name: &str,
    message: &str,
    id: &str,
) {
    assert_eq!(expected["kind"].as_str(), Some("error"), "case {id}");
    assert_eq!(expected["name"].as_str(), Some(name), "case {id}");
    assert_eq!(expected["message"].as_str(), Some(message), "case {id}");
}

pub fn ok_value<'a>(
    expected: &'a Value,
    id: &str,
) -> &'a Value {
    assert_eq!(expected["kind"].as_str(), Some("ok"), "case {id}");
    return &expected["value"];
}

pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("remote-machine-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture base exists");
    let name: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(name.as_str())
        .tempdir_in(base.as_path())
        .expect("scratch dir under target");
}

pub struct RecordedCall {
    pub verb: String,
    pub args: Vec<String>,
}

pub struct RecordedRecipeCall {
    pub step: String,
    pub name: String,
    pub extra_words: Vec<String>,
    pub raw_args: Vec<String>,
}

pub struct ScriptedRunner {
    answers: HashMap<String, Vec<CommandOutcome>>,
    answer_counts: HashMap<String, usize>,
    failures: HashMap<String, i32>,
    pub calls: Vec<RecordedCall>,
    pub recipe_calls: Vec<RecordedRecipeCall>,
}

fn outcome_of_answer(answer: &Value) -> CommandOutcome {
    return CommandOutcome {
        status: answer["status"].as_i64().unwrap_or(0) as i32,
        stdout: answer["stdout"].as_str().unwrap_or("").to_owned(),
        stderr: answer["stderr"].as_str().unwrap_or("").to_owned(),
        timed_out: answer["timedOut"].as_bool().unwrap_or(false),
        problem: answer["problem"].as_str().map(str::to_owned),
    };
}

impl ScriptedRunner {
    pub fn from_input(
        input: &Value,
        failures: &Value,
    ) -> Self {
        let mut answers: HashMap<String, Vec<CommandOutcome>> = HashMap::new();
        if let Some(object) = input["answers"].as_object() {
            for (verb, list) in object {
                let entries: Vec<CommandOutcome> = list
                    .as_array()
                    .expect("answer list")
                    .iter()
                    .map(outcome_of_answer)
                    .collect();
                answers.insert(verb.clone(), entries);
            }
        }
        let mut failure_map: HashMap<String, i32> = HashMap::new();
        if let Some(object) = failures.as_object() {
            for (key, value) in object {
                failure_map.insert(
                    key.clone(),
                    i32::try_from(value.as_i64().expect("failure status")).expect("status fits"),
                );
            }
        }
        return Self {
            answers,
            answer_counts: HashMap::new(),
            failures: failure_map,
            calls: Vec::new(),
            recipe_calls: Vec::new(),
        };
    }

    fn answer_for(
        &mut self,
        verb: &str,
    ) -> CommandOutcome {
        let index: usize = *self.answer_counts.get(verb).unwrap_or(&0);
        let queue: Vec<CommandOutcome> = self.answers.get(verb).cloned().unwrap_or_default();
        let outcome: CommandOutcome = if queue.is_empty() {
            CommandOutcome {
                status: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            }
        } else {
            let chosen_index: usize = if index < queue.len() {
                index
            } else {
                queue.len() - 1
            };
            queue[chosen_index].clone()
        };
        self.answer_counts.insert(verb.to_owned(), index + 1);
        return outcome;
    }

    fn recipe_call_of(args: &[String]) -> RecordedRecipeCall {
        let step: String = args.get(1).cloned().unwrap_or_default();
        let mut name: String = String::new();
        let mut extras: Vec<String> = Vec::new();
        let mut index: usize = 2;
        while index < args.len() {
            let word: &str = args[index].as_str();
            if word == "--name" || word == "--log-dir" || word == "--backend" {
                if word == "--name" && index + 1 < args.len() {
                    name = args[index + 1].clone();
                }
                index += 2;
                continue;
            }
            if word == "--needs-vm" || word == "kernel-modules" {
                index += 1;
                continue;
            }
            extras.push(args[index].clone());
            index += 1;
        }
        return RecordedRecipeCall {
            step,
            name,
            extra_words: extras,
            raw_args: args.to_vec(),
        };
    }
}

impl RemoteMachineProgramRunner for ScriptedRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        if program == "node" {
            let call: RecordedRecipeCall = Self::recipe_call_of(args);
            let key: String = format!("{} {}", call.step, call.name);
            let status: i32 = *self.failures.get(&key).unwrap_or(&0);
            self.recipe_calls.push(call);
            return CommandOutcome {
                status,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            };
        }
        let verb: String = args
            .iter()
            .find(|word| return MVM_VERBS.contains(&word.as_str()))
            .cloned()
            .unwrap_or_default();
        self.calls.push(RecordedCall {
            verb: verb.clone(),
            args: args.to_vec(),
        });
        return self.answer_for(verb.as_str());
    }
}

pub fn calls_value(calls: &[RecordedCall]) -> Value {
    let entries: Vec<Value> = calls
        .iter()
        .map(|call| {
            return object_value(vec![
                ("verb", Value::String(call.verb.clone())),
                ("args", string_array(call.args.as_slice())),
            ]);
        })
        .collect();
    return Value::Array(entries);
}

pub fn recipe_calls_value(calls: &[RecordedRecipeCall]) -> Value {
    let entries: Vec<Value> = calls
        .iter()
        .map(|call| {
            return object_value(vec![
                ("step", Value::String(call.step.clone())),
                ("name", Value::String(call.name.clone())),
                ("extraWords", string_array(call.extra_words.as_slice())),
            ]);
        })
        .collect();
    return Value::Array(entries);
}
