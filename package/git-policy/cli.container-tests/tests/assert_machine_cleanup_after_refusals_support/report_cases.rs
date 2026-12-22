//! Replay the committed TypeScript report captures through the Rust operations.

use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_create::make_the_machine_when_none_is_listed;
use git_policy_cli_container_tests::remote_machine_destroy::destroy_the_machines_of_the_round;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use tempfile::TempDir;

const MVM_VERBS: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];

/// Replay one captured create or destroy case and compare every reported field.
pub fn replay_report_case(id: &str) {
    let controls: Value = machine_controls_fixture();
    let control_cases: &Vec<Value> = controls["cases"].as_array().expect("machine controls cases");
    let control: &Value = control_cases
        .iter()
        .find(|entry| return entry["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("machine controls fixture holds case {id}"));
    let expected_fixture: Value = report_fixture();
    let expected: &Value = expected_fixture["cases"]
        .get(id)
        .unwrap_or_else(|| panic!("report fixture holds case {id}"));
    let is_create: bool = control["operation"].as_str()
        == Some("makeTheMachineWhenNoneIsListed");
    let expected_operation: &str = if is_create { "create" } else { "destroy" };
    assert_eq!(
        expected["operation"].as_str(),
        Some(expected_operation),
        "case {id} operation"
    );
    let input: &Value = &control["input"];
    let kind_word: &str = input["kind"].as_str().expect("case backend kind");
    let kind = kind_of(kind_word).unwrap_or_else(|| panic!("known backend kind {kind_word}"));
    let backend = guest_backend_of(kind);
    let scratch: TempDir = scratch_dir("report-");
    let log_dir: String = scratch
        .path()
        .to_string_lossy()
        .into_owned();
    let chosen = GuestFacts {
        name: input["callName"].as_str().expect("case call name").to_owned(),
        log_dir: log_dir.clone(),
    };
    let mut runner = RawRecipeRunner::from_input(input);
    let mut report_lines: Vec<String> = Vec::new();
    let mut report = |line: &str| {
        report_lines.push(line.to_owned());
    };
    if is_create {
        let made: bool = match make_the_machine_when_none_is_listed(
            &mut runner,
            &chosen,
            &backend,
            None,
            &mut report,
        ) {
            Ok(made) => made,
            Err(failure) => panic!(
                "case {id} create refused: {} {}",
                failure.name(),
                failure.message()
            ),
        };
        assert_eq!(made, expected["made"].as_bool().expect("case made flag"), "case {id} made");
        assert_eq!(expected["status"].as_i64(), Some(0), "case {id} capture status");
    } else {
        let status: i32 = match destroy_the_machines_of_the_round(
            &mut runner,
            &chosen,
            &backend,
            &mut report,
        ) {
            Ok(status) => status,
            Err(error) => panic!(
                "case {id} destroy refused: {} {}",
                error.name(),
                error.message()
            ),
        };
        assert_eq!(
            i64::from(status),
            expected["status"].as_i64().expect("case status"),
            "case {id} status"
        );
    }
    assert_eq!(
        calls_value(runner.mvm_calls.as_slice()),
        expected["mvmCalls"],
        "case {id} mvm calls"
    );
    let recipe_path: String = guest_recipe_path().to_string_lossy().into_owned();
    let normalized_recipe_calls: Vec<Vec<String>> = runner
        .recipe_calls
        .iter()
        .map(|recipe_args| {
            return recipe_args
                .iter()
                .map(|argument| {
                    if argument.as_str() == log_dir.as_str() {
                        return String::from("<logs>");
                    }
                    if argument.as_str() == recipe_path.as_str() {
                        return String::from("<recipe>");
                    }
                    return argument.clone();
                })
                .collect();
        })
        .collect();
    assert_eq!(
        calls_value(normalized_recipe_calls.as_slice()),
        expected["recipeCalls"],
        "case {id} recipe calls"
    );
    assert_eq!(
        string_list_value(report_lines.as_slice()),
        expected["report"],
        "case {id} report"
    );
}

/// Repository root three folders above this sidecar package.
pub fn repository_root() -> PathBuf {
    let manifest: PathBuf =
        std::fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("manifest folder");
    return manifest
        .ancestors()
        .nth(3)
        .expect("repository root is three parents above the sidecar")
        .to_path_buf();
}

fn report_fixture() -> Value {
    let text: &str =
        include_str!("../../fixtures/assert-machine-cleanup-after-refusals/report-lines.json");
    return serde_json::from_str(text).expect("report fixture is JSON");
}

fn machine_controls_fixture() -> Value {
    let text: &str = include_str!("../../fixtures/machine-controls/cases.json");
    return serde_json::from_str(text).expect("machine controls fixture is JSON");
}

fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-machine-cleanup-after-refusals");
    std::fs::create_dir_all(base.as_path()).expect("scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder under target");
}

fn string_list_value(values: &[String]) -> Value {
    return Value::Array(
        values
            .iter()
            .map(|value| return Value::String(value.clone()))
            .collect(),
    );
}

fn calls_value(calls: &[Vec<String>]) -> Value {
    return Value::Array(
        calls
            .iter()
            .map(|arguments| return string_list_value(arguments.as_slice()))
            .collect(),
    );
}

struct RawRecipeRunner {
    answers: HashMap<String, Vec<CommandOutcome>>,
    answer_counts: HashMap<String, usize>,
    failures: HashMap<String, i32>,
    mvm_calls: Vec<Vec<String>>,
    recipe_calls: Vec<Vec<String>>,
}

impl RawRecipeRunner {
    fn from_input(input: &Value) -> Self {
        let mut answers: HashMap<String, Vec<CommandOutcome>> = HashMap::new();
        if let Some(object) = input["answers"].as_object() {
            for (verb, list) in object {
                let outcomes: Vec<CommandOutcome> = list
                    .as_array()
                    .expect("answer list")
                    .iter()
                    .map(|answer| {
                        return CommandOutcome {
                            status: answer["status"].as_i64().unwrap_or(0) as i32,
                            stdout: answer["stdout"].as_str().unwrap_or("").to_owned(),
                            stderr: answer["stderr"].as_str().unwrap_or("").to_owned(),
                            timed_out: answer["timedOut"].as_bool().unwrap_or(false),
                            problem: answer["problem"].as_str().map(str::to_owned),
                        };
                    })
                    .collect();
                answers.insert(verb.clone(), outcomes);
            }
        }
        let mut failures: HashMap<String, i32> = HashMap::new();
        if let Some(object) = input["failures"].as_object() {
            for (key, value) in object {
                failures.insert(
                    key.clone(),
                    i32::try_from(value.as_i64().expect("failure status")).expect("status fits"),
                );
            }
        }
        return Self {
            answers,
            answer_counts: HashMap::new(),
            failures,
            mvm_calls: Vec::new(),
            recipe_calls: Vec::new(),
        };
    }

    fn answer_for(&mut self, verb: &str) -> CommandOutcome {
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

    fn recipe_identity(args: &[String]) -> (String, String) {
        let step: String = args.get(1).cloned().unwrap_or_default();
        let mut name: String = String::new();
        let mut index: usize = 0;
        while index + 1 < args.len() {
            if args[index] == "--name" {
                name = args[index + 1].clone();
                break;
            }
            index += 1;
        }
        return (step, name);
    }
}

impl RemoteMachineProgramRunner for RawRecipeRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        if program == "node" {
            let (step, name) = Self::recipe_identity(args);
            self.recipe_calls.push(args.to_vec());
            let key: String = format!("{step} {name}");
            let status: i32 = *self.failures.get(key.as_str()).unwrap_or(&0);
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
        self.mvm_calls.push(args.to_vec());
        return self.answer_for(verb.as_str());
    }
}
