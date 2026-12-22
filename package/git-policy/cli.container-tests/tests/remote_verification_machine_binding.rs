//! The current gate orchestrator over the production machine binding and
//! disposable native stand-in executables.

#[path = "remote_verification_machine_support/scratch.rs"]
mod scratch;
#[path = "remote_verification_machine_support/case_paths.rs"]
mod case_paths;
#[path = "remote_verification_machine_support/standin_env.rs"]
mod standin_env;
#[path = "remote_verification_machine_support/json_object.rs"]
mod json_object;
#[path = "remote_verification_machine_support/capture.rs"]
mod capture;

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use git_policy_cli_container_tests::remote_verdict_console::RemoteGateConsole;
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
    remote_gate_main,
};
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;
use git_policy_cli_container_tests::remote_verdict_script_constants::RENTED_GATE_CHECKS_LOG;
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};
use git_policy_cli_container_tests::remote_machine_program_runner::CliRemoteMachineProgramRunner;

use capture::CapturedOutput;
use case_paths::CasePaths;
use json_object::object_value;

#[derive(Default)]
struct RecordingConsole {
    stdout: Vec<String>,
    stderr: Vec<String>,
}

impl RemoteGateConsole for RecordingConsole {
    fn stdout_line(&mut self, line: &str) {
        self.stdout.push(line.to_owned());
    }

    fn stderr_line(&mut self, line: &str) {
        self.stderr.push(line.to_owned());
    }

    fn now_milliseconds(&mut self) -> i64 {
        return 0;
    }
}

fn status_answer(status: i64) -> Value {
    return object_value(vec![("status", Value::from(status))]);
}

fn stdout_answer(
    status: i64,
    stdout: &str,
) -> Value {
    return object_value(vec![
        ("status", Value::from(status)),
        ("stdout", Value::String(stdout.to_owned())),
    ]);
}

fn copy_answer(
    status: i64,
    content: &str,
) -> Value {
    return object_value(vec![
        ("status", Value::from(status)),
        ("copy_to_last", Value::String(content.to_owned())),
    ]);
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

fn read_calls(paths: &CasePaths) -> Vec<Value> {
    let path: PathBuf = paths.root.path().join("standin-calls.jsonl");
    let text: String = fs::read_to_string(path).expect("calls are recorded");
    return text
        .split('\n')
        .filter(|line| return !line.is_empty())
        .map(|line| return serde_json::from_str(line).expect("call is JSON"))
        .collect();
}

fn checks_log_text() -> String {
    let tasks = ["test.unit", "lint.types", "lint.oxlint"];
    let mut text: String = String::new();
    for task in tasks {
        text.push_str(format!("1796091005 CHECKS-END: {task} 0\n").as_str());
    }
    return text;
}

fn checks_call_answers() -> Value {
    let checks_text: String = checks_log_text();
    let mvm_answers: Vec<Value> = vec![
        stdout_answer(0, ""),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        stdout_answer(0, "7.0.0-28-generic\n"),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        copy_answer(0, checks_text.as_str()),
    ];
    return object_value(vec![
        ("mvm", Value::Array(mvm_answers)),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
}

#[test]
fn remote_verification_machine_orchestrator_uses_production_binding_through_stand_ins() {
    let checks_paths: CasePaths = CasePaths::new(
        "orchestrator-checks",
        &object_value(vec![("answers", checks_call_answers())]),
    );
    standin_env::activate_standins(&checks_paths);
    let (machine, captured) = machine_with_outputs(&checks_paths);
    let root: PathBuf = checks_paths.root.path().join("worktree");
    fs::create_dir_all(root.as_path()).expect("worktree root is made");
    let provider_records: PathBuf = checks_paths.root.path().join("provider-records");
    let gate_call = RemoteGateCall {
        argv: vec![
            String::from("--prefix"),
            String::from("zh-"),
            String::from("--backend"),
            String::from("libvirt"),
            String::from("--checks-deadline-seconds"),
            String::from("900"),
            String::from("checks"),
            String::from("zh-r1"),
        ],
        root: root.clone(),
        log_dir: checks_paths.logs.clone(),
        commit_source: Some(RentedCommitSource::Fetch {
            fetched: RentedFetchedCommit {
                commit: String::from("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                remote_url: String::from("https://example.invalid/repo.git"),
            },
        }),
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: provider_records.clone(),
        },
    };
    let mut console: RecordingConsole = RecordingConsole::default();
    let status: i32 = remote_gate_main(&machine, &gate_call, &mut console)
        .expect("checks call returns");
    assert_eq!(status, 0);
    assert!(
        console
            .stdout
            .iter()
            .any(|line| return line == "check test.unit: exit 0")
    );
    assert!(
        console
            .stdout
            .iter()
            .any(|line| return line == "check lint.types: exit 0")
    );
    assert!(
        console
            .stderr
            .iter()
            .any(|line| return line.contains("rented-checks.log="))
    );
    assert!(
        console
            .stderr
            .iter()
            .any(|line| return line.contains("delete it with: mvm --backend libvirt destroy zh-r1"))
    );
    let (stdout, report) = captured.text();
    assert_eq!(stdout, "");
    assert_eq!(
        report,
        "git-policy rented machine: making 'zh-r1' on the libvirt backend\n"
    );
    let calls = read_calls(&checks_paths);
    assert_eq!(calls.len(), 20);
    let mvm_count: usize = calls
        .iter()
        .filter(|entry| return entry["program"] == "mvm")
        .count();
    let node_count: usize = calls
        .iter()
        .filter(|entry| return entry["program"] == "node")
        .count();
    assert_eq!(mvm_count, 19);
    assert_eq!(node_count, 1);
    assert_eq!(calls[0]["args"][2], "list");
    assert_eq!(calls[1]["args"][1], "create");
    assert_eq!(calls[1]["args"][2], "--backend");
    let kernel_calls: Vec<&Value> = calls
        .iter()
        .filter(|entry| return entry["args"].to_string().contains("--kernel-release"))
        .collect();
    assert_eq!(kernel_calls.len(), 1);
    let pull_calls: Vec<&Value> = calls
        .iter()
        .filter(|entry| return entry["args"].to_string().contains("\"pull\""))
        .collect();
    assert_eq!(pull_calls.len(), 1);
    let pull_args: &Vec<Value> = pull_calls[0]["args"]
        .as_array()
        .expect("pull args list");
    assert!(
        pull_args
            .iter()
            .any(|word| return word.as_str() == Some(RENTED_GATE_CHECKS_LOG))
    );
    let destination: String = pull_args
        .last()
        .and_then(Value::as_str)
        .expect("pull destination")
        .to_owned();
    assert!(destination.ends_with("-rented-checks.log"));
    assert!(!PathBuf::from(destination.as_str()).exists());

    let destroy_paths: CasePaths = CasePaths::new(
        "orchestrator-destroy",
        &object_value(vec![(
            "answers",
            object_value(vec![
                (
                    "mvm",
                    Value::Array(vec![
                        stdout_answer(
                            0,
                            "zh-r1                    active\nzh-r2                    active\n",
                        ),
                        stdout_answer(0, ""),
                    ]),
                ),
                (
                    "node",
                    Value::Array(vec![status_answer(0), status_answer(0)]),
                ),
            ]),
        )]),
    );
    standin_env::activate_standins(&destroy_paths);
    let (destroy_machine, destroy_captured) = machine_with_outputs(&destroy_paths);
    let destroy_call = RemoteGateCall {
        argv: vec![
            String::from("--prefix"),
            String::from("zh-"),
            String::from("--backend"),
            String::from("libvirt"),
            String::from("destroy"),
            String::from("zh-r1"),
        ],
        root,
        log_dir: destroy_paths.logs.clone(),
        commit_source: None,
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: provider_records,
        },
    };
    let mut destroy_console: RecordingConsole = RecordingConsole::default();
    let destroy_status: i32 =
        remote_gate_main(&destroy_machine, &destroy_call, &mut destroy_console)
            .expect("destroy call returns");
    assert_eq!(destroy_status, 0);
    let (destroy_stdout, destroy_report) = destroy_captured.text();
    assert_eq!(destroy_stdout, "");
    assert_eq!(
        destroy_report,
        "git-policy rented machine: ending 'zh-r1' on the libvirt backend, which the prefix 'zh-' holds\n\
git-policy rented machine: ending 'zh-r2' on the libvirt backend, which the prefix 'zh-' holds\n\
git-policy rented machine: nothing of the prefix 'zh-' is left standing on the libvirt backend: 2 ended, and the listing read again named none\n"
    );
    let destroy_calls = read_calls(&destroy_paths);
    assert_eq!(destroy_calls.len(), 4);
    assert_eq!(destroy_calls[0]["program"], "mvm");
    assert_eq!(destroy_calls[1]["program"], "node");
    assert_eq!(destroy_calls[1]["args"][1], "destroy");
    assert_eq!(destroy_calls[2]["args"][5], "zh-r2");
    assert_eq!(destroy_calls[3]["program"], "mvm");
}
