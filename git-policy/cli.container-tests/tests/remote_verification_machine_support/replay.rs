//! Replay of every committed remote verification machine case through the
//! production binding and its disposable stand-in executables.

use serde_json::Value;

use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_machine_destroy::DestroyChoice;
use git_policy_cli_container_tests::remote_machine_machines_of_a_round::prefix_of_the_machines_name;
use git_policy_cli_container_tests::remote_machine_program_runner::CliRemoteMachineProgramRunner;
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::gate_preparation_script_of;
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_machine_operations::{
    GateScriptRequest,
    RemoteGateMachineOperations,
    RunInMachineRequest,
};
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;
use git_policy_cli_container_tests::rented_commit_source::RentedFetchedCommit;
use tempfile::TempDir;

use crate::capture::CapturedOutput;
use crate::case_paths::CasePaths;
use crate::normalizer::{
    Normalizer,
    materialize_input,
    prepare_token_of,
    read_calls,
    read_files,
};
use crate::recording_as_read_in_this_checkout::recording_as_read_in_this_checkout;
use crate::scratch::scratch_dir;
use crate::string_fields::{
    strings,
    text,
};

const FIXED_TOKEN: &str = "9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f";

pub struct Observation {
    pub result: Result<Value, (String, String)>,
    pub stdout: String,
    pub stderr: String,
}

fn backend_from_input(input: &Value) -> GuestBackend {
    let word: &str = input
        .get("backendKind")
        .and_then(Value::as_str)
        .unwrap_or("libvirt");
    let kind = kind_of(word).unwrap_or_else(|| panic!("known backend kind {word}"));
    return guest_backend_of(kind);
}

fn chosen_from_input(
    input: &Value,
    paths: &CasePaths,
) -> GuestFacts {
    let name: &str = input.get("name").and_then(Value::as_str).unwrap_or("zh-r1");
    return GuestFacts {
        name: name.to_owned(),
        log_dir: paths.logs.to_string_lossy().into_owned(),
    };
}

fn fetched_from_input(input: &Value) -> RentedFetchedCommit {
    let fetched: &Value = &input["fetched"];
    return RentedFetchedCommit {
        commit: text(fetched, "commit").to_owned(),
        remote_url: text(fetched, "remoteUrl").to_owned(),
    };
}

fn machine_with_outputs(paths: &CasePaths) -> (SystemMachineOperations, CapturedOutput) {
    let captured: CapturedOutput = CapturedOutput::new();
    let runner = CliRemoteMachineProgramRunner::with_program_directory(paths.bin.clone());
    let machine = SystemMachineOperations::with_runner_and_outputs(
        runner,
        captured.report_closure(),
        captured.write_closure(),
    );
    return (machine, captured);
}

fn error_pair(error: &RemoteVerdictError) -> (String, String) {
    return (error.name().to_owned(), error.message().to_owned());
}

fn run_local(
    operation: &str,
    input: &Value,
    paths: &CasePaths,
) -> Observation {
    crate::standin_env::activate_standins(paths);
    let backend: GuestBackend = backend_from_input(input);
    let chosen: GuestFacts = chosen_from_input(input, paths);
    match operation {
        "gatePreparationScript" => {
            let machine = SystemMachineOperations::new();
            return match machine.gate_preparation_script() {
                Ok(script) => Observation {
                    result: Ok(Value::String(script)),
                    stdout: String::new(),
                    stderr: String::new(),
                },
                Err(error) => Observation {
                    result: Err(error_pair(&error)),
                    stdout: String::new(),
                    stderr: String::new(),
                },
            };
        }
        "gateScript" | "checksScript" => {
            let machine = SystemMachineOperations::new();
            let fetched: Option<RentedFetchedCommit> = match input.get("fetchedCommit") {
                Some(value) if value.is_object() => Some(RentedFetchedCommit {
                    commit: text(value, "commit").to_owned(),
                    remote_url: text(value, "remoteUrl").to_owned(),
                }),
                _ => None,
            };
            let deadline: f64 = input["checksDeadlineSeconds"]
                .as_f64()
                .expect("deadline is a number");
            let request = GateScriptRequest {
                archive_path: text(input, "archivePath"),
                checks_deadline_seconds: deadline,
                fetched_commit: fetched.as_ref(),
                ready_program: None,
            };
            let outcome = if operation == "gateScript" {
                machine.gate_script(&request)
            } else {
                machine.checks_script(&request)
            };
            return match outcome {
                Ok(script) => Observation {
                    result: Ok(Value::String(script)),
                    stdout: String::new(),
                    stderr: String::new(),
                },
                Err(error) => Observation {
                    result: Err(error_pair(&error)),
                    stdout: String::new(),
                    stderr: String::new(),
                },
            };
        }
        "runInTheMachine" => {
            let (machine, captured) = machine_with_outputs(paths);
            let request = RunInMachineRequest {
                chosen: &chosen,
                backend: &backend,
                script: text(input, "script"),
                log: text(input, "log"),
                timeout_milliseconds: input["timeoutMilliseconds"]
                    .as_i64()
                    .expect("timeout is an integer"),
            };
            let result = machine.run_in_the_machine(&request);
            let (stdout, stderr) = captured.text();
            return Observation {
                result: result
                    .map(|status| return Value::from(i64::from(status)))
                    .map_err(|error| return error_pair(&error)),
                stdout,
                stderr,
            };
        }
        "prepareTheMachine" => {
            let (machine, captured) = machine_with_outputs(paths);
            let result = machine.prepare_the_machine(&chosen, &backend, None);
            let (stdout, stderr) = captured.text();
            return Observation {
                result: result
                    .map(|()| return Value::Null)
                    .map_err(|error| return error_pair(&error)),
                stdout,
                stderr,
            };
        }
        "fetchTheCommitInTheMachine" => {
            let (machine, captured) = machine_with_outputs(paths);
            let fetched: RentedFetchedCommit = fetched_from_input(input);
            let call_token: &str = text(input, "callToken");
            let result =
                machine.fetch_the_commit_in_the_machine(&chosen, &backend, &fetched, call_token);
            let (stdout, stderr) = captured.text();
            return Observation {
                result: result
                    .map(Value::Bool)
                    .map_err(|error| return error_pair(&error)),
                stdout,
                stderr,
            };
        }
        "makeTheMachineWhenNoneIsListed" => {
            let (machine, captured) = machine_with_outputs(paths);
            let create_words: Vec<String> = strings(&input["createWords"]);
            let result = machine.make_the_machine_when_none_is_listed(
                &chosen,
                &backend,
                create_words.as_slice(),
            );
            let (stdout, stderr) = captured.text();
            return Observation {
                result: result
                    .map(Value::Bool)
                    .map_err(|error| return error_pair(&error)),
                stdout,
                stderr,
            };
        }
        "destroyTheMachinesOfTheRound" => {
            let (machine, captured) = machine_with_outputs(paths);
            let prefix: String = input
                .get("allPrefix")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    return prefix_of_the_machines_name(chosen.name.as_str())
                        .expect("captured round name carries a prefix");
                });
            let choice: DestroyChoice = DestroyChoice::AllOfPrefix(prefix);
            let result = machine.destroy_the_machines_of_the_round(&chosen, &backend, &choice);
            let (stdout, stderr) = captured.text();
            return Observation {
                result: result
                    .map(|status| return Value::from(i64::from(status)))
                    .map_err(|error| return error_pair(&error)),
                stdout,
                stderr,
            };
        }
        "pushTheGateSnapshot" => {
            return crate::snapshot_probe::run_snapshot_probe(input, paths);
        }
        other => panic!("unknown operation {other}"),
    }
}

/// What:
///  The words a recording holds where the gate's preparation script of this checkout belongs.
/// Why:
///  That script names the versions the repository pins today,
///  so a recorded copy of it failed with every update of a tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRIPT_WITH_THE_PINS_OF_THIS_CHECKOUT = "...";
/// ```
const SCRIPT_WITH_THE_PINS_OF_THIS_CHECKOUT: &str =
    "<the gate's preparation script with the pins of this checkout>";

pub fn replay_case(case: &Value) {
    let id: &str = text(case, "id");
    let operation: &str = text(case, "operation");
    let mut recorded: Value = case["expected"].clone();
    // What:     when the recording holds the words, the script built from the lock file's pins takes their place.
    // Why:      the case asks whether the machine operations read this repository's own lock file;
    //           the script's text for fixed pins is compared in the preparation cases.
    //           The script comes first and the folder's placeholder after it,
    //           because on a rented machine this checkout stands at the folder the script names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (recorded.value === WORDS) recorded.value = gatePreparationScriptOf(repositoryPins());
    // ```
    if recorded["value"] == SCRIPT_WITH_THE_PINS_OF_THIS_CHECKOUT {
        let pins =
            repository_rented_machine_pins().expect("the repository's lock file is readable");
        recorded["value"] = Value::String(gate_preparation_script_of(&pins));
    }
    let recorded_here: Value = recording_as_read_in_this_checkout(
        &recorded,
        crate::corpus::repository_root().to_string_lossy().as_ref(),
        "<root>",
    );
    let paths: CasePaths = CasePaths::new(id, &case["input"]);
    let snapshot: TempDir = scratch_dir("snapshot-root");
    let input: Value = materialize_input(
        &case["input"],
        paths.root.path().to_string_lossy().as_ref(),
        snapshot.path().to_string_lossy().as_ref(),
        FIXED_TOKEN,
    );
    let observation: Observation = run_local(operation, &input, &paths);
    let token: Option<String> = if operation == "prepareTheMachine" {
        prepare_token_of(paths.logs.as_path())
    } else if operation == "fetchTheCommitInTheMachine" {
        Some(FIXED_TOKEN.to_owned())
    } else {
        None
    };
    let normalizer = Normalizer::new(paths.root.path(), snapshot.path(), token.as_deref());
    // The expected side takes the same placeholder masking as the observation,
    // so a script built from the lock's pins compares equal while a wrong pin stays visible.
    let masked_expected: Value = normalizer.value(&recorded_here);
    match (masked_expected["kind"].as_str(), observation.result) {
        (Some("ok"), Ok(value)) => {
            assert_eq!(
                normalizer.value(&value),
                masked_expected["value"],
                "case {id} value"
            );
        }
        (Some("error"), Err((name, message))) => {
            assert_eq!(
                masked_expected["name"].as_str(),
                Some(name.as_str()),
                "case {id} error name"
            );
            assert_eq!(
                masked_expected["message"].as_str(),
                Some(normalizer.text(message.as_str()).as_str()),
                "case {id} error message"
            );
        }
        (kind, result) => panic!("case {id} expected {kind:?} but observed {result:?}"),
    }
    assert_eq!(
        normalizer.text(observation.stdout.as_str()),
        masked_expected["stdout"].as_str().unwrap_or_default(),
        "case {id} stdout"
    );
    assert_eq!(
        normalizer.text(observation.stderr.as_str()),
        masked_expected["stderr"].as_str().unwrap_or_default(),
        "case {id} stderr"
    );
    let calls: Value = read_calls(paths.root.path(), &normalizer);
    assert_eq!(calls, masked_expected["calls"], "case {id} calls");
    let files: Value = read_files(paths.logs.as_path(), &normalizer);
    assert_eq!(files, masked_expected["files"], "case {id} files");
}
