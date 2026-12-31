//! The current gate orchestrator over the production machine binding and disposable native stand-in executables.

use monochromatic_empty_home as _;

#[path = "remote_verification_machine_support/capture.rs"]
mod capture;
#[path = "remote_verification_machine_support/case_paths.rs"]
mod case_paths;
#[path = "remote_verification_machine_support/json_object.rs"]
mod json_object;
#[path = "remote_verification_machine_support/scratch.rs"]
mod scratch;
#[path = "remote_verification_machine_support/standin_env.rs"]
mod standin_env;

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_machine_program_runner::CliRemoteMachineProgramRunner;
use git_policy_cli_container_tests::remote_prepare_gate_script_words::{
    RENTED_GATE_CHECK_TASKS,
    check_source_name_of,
};
use git_policy_cli_container_tests::remote_verdict_console::RemoteGateConsole;
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
    remote_gate_main,
};
use git_policy_cli_container_tests::remote_verdict_machine_operations::RemoteGateMachineOperations;
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;
use git_policy_cli_container_tests::remote_verdict_script_constants::RENTED_GATE_CHECKS_LOG;
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};
use git_policy_cli_container_tests::rented_options_guest_backend_kind::GuestBackendKind as SizingKind;
use git_policy_cli_container_tests::rented_options_machine_image::{
    gate_machine_create_words,
    gate_machine_kernel_line_of,
};

use capture::CapturedOutput;
use case_paths::CasePaths;
use json_object::object_value;

#[derive(Default)]
struct RecordingConsole {
    stdout: Vec<String>,
    stderr: Vec<String>,
}

impl RemoteGateConsole for RecordingConsole {
    fn stdout_line(
        &mut self,
        line: &str,
    ) {
        self.stdout.push(line.to_owned());
    }

    fn stderr_line(
        &mut self,
        line: &str,
    ) {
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
    let mut text: String = String::new();
    for &task in RENTED_GATE_CHECK_TASKS {
        let name: String = check_source_name_of(task);
        text.push_str(format!("1796091005 CHECKS-END: {name} 0\n").as_str());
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
        stdout_answer(0, "zh-r1                    active\n"),
        stdout_answer(0, ""),
    ];
    return object_value(vec![
        ("mvm", Value::Array(mvm_answers)),
        (
            "node",
            Value::Array(vec![status_answer(0), status_answer(0)]),
        ),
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
    let status: i32 =
        remote_gate_main(&machine, &gate_call, &mut console).expect("checks call returns");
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
    assert!(console.stderr.iter().any(|line| return line
        == "git-policy rented gate: 'zh-r1' is destroyed and is no longer billed"));
    let (stdout, report) = captured.text();
    assert_eq!(stdout, "");
    assert_eq!(
        report,
        "git-policy rented machine: making 'zh-r1' on the libvirt backend\n"
    );
    let calls = read_calls(&checks_paths);
    assert_eq!(calls.len(), 23);
    let mvm_count: usize = calls
        .iter()
        .filter(|entry| return entry["program"] == "mvm")
        .count();
    let node_count: usize = calls
        .iter()
        .filter(|entry| return entry["program"] == "node")
        .count();
    assert_eq!(mvm_count, 21);
    assert_eq!(node_count, 2);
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
    let pull_args: &Vec<Value> = pull_calls[0]["args"].as_array().expect("pull args list");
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
    assert_eq!(calls[20]["program"], "mvm");
    assert_eq!(calls[20]["args"][2], "list");
    assert_eq!(calls[21]["program"], "node");
    assert_eq!(calls[21]["args"][1], "destroy");
    assert_eq!(calls[22]["program"], "mvm");
    assert_eq!(calls[22]["args"][2], "list");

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
git-policy rented machine: 'zh-r1-checks' of the round 'zh-r1' is not on the listing of the prefix 'zh-' on the libvirt backend, so it never was or is already gone and counts as done\n\
git-policy rented machine: nothing of the round 'zh-r1' of the prefix 'zh-' is left standing on the libvirt backend: 1 ended, and the listing read again named none of its machines\n"
    );
    let destroy_calls = read_calls(&destroy_paths);
    assert_eq!(destroy_calls.len(), 3);
    assert_eq!(destroy_calls[0]["program"], "mvm");
    assert_eq!(destroy_calls[1]["program"], "node");
    assert_eq!(destroy_calls[1]["args"][1], "destroy");
    assert_eq!(destroy_calls[1]["args"][5], "zh-r1");
    assert_eq!(destroy_calls[2]["program"], "mvm");

    // What: `args_of` copies one recorded call's argument array into owned strings.
    // Why: the cases below compare exact `mvm` and `node` words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argsOf = (call) => call.args;
    // ```
    let args_of = |entry: &Value| -> Vec<String> {
        return entry["args"]
            .as_array()
            .expect("recorded args list")
            .iter()
            .map(|word| return word.as_str().expect("recorded argument").to_owned())
            .collect();
    };

    // OVHcloud direct operations: the exact guest image and kernel read words.
    // `ovh_backend` is the production backend record the two calls drive.
    let ovh_backend: GuestBackend = guest_backend_of(kind_of("ovh").expect("known OVH backend"));
    // `ovh_chosen` names the machine and its temporary log folder.
    let ovh_chosen = |log_dir: &PathBuf| -> GuestFacts {
        return GuestFacts {
            name: String::from("zh-r1"),
            log_dir: log_dir.to_string_lossy().into_owned(),
        };
    };
    let create_paths: CasePaths = CasePaths::new(
        "ovh-create-guest-image",
        &object_value(vec![(
            "answers",
            object_value(vec![
                ("mvm", Value::Array(vec![stdout_answer(0, "")])),
                ("node", Value::Array(vec![status_answer(0)])),
            ]),
        )]),
    );
    standin_env::activate_standins(&create_paths);
    let (create_machine, create_captured) = machine_with_outputs(&create_paths);
    let create_words: Vec<String> = gate_machine_create_words(SizingKind::Ovh);
    let made: bool = create_machine
        .make_the_machine_when_none_is_listed(
            &ovh_chosen(&create_paths.logs),
            &ovh_backend,
            create_words.as_slice(),
        )
        .expect("OVH create returns");
    assert!(made);
    let (_, create_report) = create_captured.text();
    assert_eq!(
        create_report,
        "git-policy rented machine: making 'zh-r1' on the ovh backend\n"
    );
    let create_calls = read_calls(&create_paths);
    assert_eq!(create_calls.len(), 2);
    assert_eq!(
        args_of(&create_calls[0]),
        vec!["--backend", "ovh", "list", "--prefix", "zh-"]
    );
    assert_eq!(create_calls[1]["program"], "node");
    let ovh_node_args: Vec<String> = args_of(&create_calls[1]);
    let guest_image_at: usize = ovh_node_args
        .iter()
        .position(|word| return word == "--guest-image")
        .expect("OVH create names its guest image");
    assert_eq!(
        ovh_node_args
            .get(guest_image_at.saturating_add(1))
            .map(String::as_str),
        Some("Ubuntu 26.04")
    );
    assert!(!ovh_node_args.iter().any(|word| return word == "--image"));

    let kernel_paths: CasePaths = CasePaths::new(
        "ovh-kernel-release",
        &object_value(vec![(
            "answers",
            object_value(vec![(
                "mvm",
                Value::Array(vec![stdout_answer(0, "7.0.0-28-generic\n")]),
            )]),
        )]),
    );
    standin_env::activate_standins(&kernel_paths);
    let (kernel_machine, _kernel_captured) = machine_with_outputs(&kernel_paths);
    let release: String = kernel_machine
        .read_the_machines_kernel_release(&ovh_chosen(&kernel_paths.logs), &ovh_backend)
        .expect("kernel read returns");
    assert_eq!(release, "7.0.0-28-generic");
    assert_eq!(
        gate_machine_kernel_line_of(release.as_str()),
        "git-policy rented gate: the machine boots kernel 7.0.0-28-generic, which is the kernel its containers run on and the one the gate's controls ask"
    );
    let ovh_kernel_calls = read_calls(&kernel_paths);
    assert_eq!(ovh_kernel_calls.len(), 1);
    assert_eq!(ovh_kernel_calls[0]["program"], "mvm");
    assert_eq!(
        args_of(&ovh_kernel_calls[0]),
        vec![
            "--backend",
            "ovh",
            "exec",
            "zh-r1",
            "--",
            "uname",
            "--kernel-release",
        ]
    );

    // OVHcloud unreadable listing: one exact list call and the provider's 500 line in the refusal.
    let unreadable_paths: CasePaths = CasePaths::new(
        "orchestrator-ovh-unreadable",
        &object_value(vec![(
            "answers",
            object_value(vec![
                (
                    "mvm",
                    Value::Array(vec![object_value(vec![
                        ("status", Value::from(1)),
                        (
                            "stderr",
                            Value::String(String::from("mvm: provider said 500\n")),
                        ),
                    ])]),
                ),
                ("node", Value::Array(Vec::new())),
            ]),
        )]),
    );
    standin_env::activate_standins(&unreadable_paths);
    let (unreadable_machine, unreadable_captured) = machine_with_outputs(&unreadable_paths);
    let unreadable_root: PathBuf = unreadable_paths.root.path().join("worktree");
    fs::create_dir_all(unreadable_root.as_path()).expect("unreadable worktree root is made");
    let unreadable_call = RemoteGateCall {
        argv: vec![
            String::from("--prefix"),
            String::from("zh-"),
            String::from("--backend"),
            String::from("ovh"),
            String::from("gate"),
            String::from("zh-r1"),
        ],
        root: unreadable_root,
        log_dir: unreadable_paths.logs.clone(),
        commit_source: Some(RentedCommitSource::Push {
            reason: String::from("fixture commit source"),
        }),
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: unreadable_paths.root.path().join("provider-records"),
        },
    };
    let mut unreadable_console: RecordingConsole = RecordingConsole::default();
    let unreadable_error = remote_gate_main(
        &unreadable_machine,
        &unreadable_call,
        &mut unreadable_console,
    )
    .expect_err("unreadable listing refuses the gate");
    assert_eq!(unreadable_error.name(), "RentedMachineError");
    assert!(
        unreadable_error
            .message()
            .contains("mvm: provider said 500"),
        "{}",
        unreadable_error.message()
    );
    assert!(
        unreadable_error
            .message()
            .contains("could not read whether 'zh-r1' stands"),
        "{}",
        unreadable_error.message()
    );
    let (_, unreadable_report) = unreadable_captured.text();
    assert_eq!(unreadable_report, "");
    let unreadable_calls = read_calls(&unreadable_paths);
    assert_eq!(unreadable_calls.len(), 1);
    assert_eq!(unreadable_calls[0]["program"], "mvm");
    assert_eq!(
        args_of(&unreadable_calls[0]),
        vec!["--backend", "ovh", "list", "--prefix", "zh-"]
    );

    // Beam gate call whose create recipe fails: list arguments, size words and no OVH image.
    let beam_paths: CasePaths = CasePaths::new(
        "orchestrator-beam-create-fails",
        &object_value(vec![(
            "answers",
            object_value(vec![
                ("mvm", Value::Array(vec![stdout_answer(0, "")])),
                ("node", Value::Array(vec![status_answer(1)])),
            ]),
        )]),
    );
    standin_env::activate_standins(&beam_paths);
    let (beam_machine, beam_captured) = machine_with_outputs(&beam_paths);
    let beam_root: PathBuf = beam_paths.root.path().join("worktree");
    fs::create_dir_all(beam_root.as_path()).expect("beam worktree root is made");
    let beam_call = RemoteGateCall {
        argv: vec![
            String::from("--prefix"),
            String::from("zb-"),
            String::from("--backend"),
            String::from("beam"),
            String::from("gate"),
            String::from("zb-r1"),
        ],
        root: beam_root,
        log_dir: beam_paths.logs.clone(),
        commit_source: Some(RentedCommitSource::Push {
            reason: String::from("fixture commit source"),
        }),
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: beam_paths.root.path().join("provider-records"),
        },
    };
    let mut beam_console: RecordingConsole = RecordingConsole::default();
    let beam_error = remote_gate_main(&beam_machine, &beam_call, &mut beam_console)
        .expect_err("beam create failure refuses the gate");
    assert!(
        beam_error
            .message()
            .contains("the guest recipe's create step exited 1"),
        "{}",
        beam_error.message()
    );
    let (_, beam_report) = beam_captured.text();
    assert_eq!(
        beam_report,
        "git-policy rented machine: making 'zb-r1' on the beam backend\n"
    );
    let beam_calls = read_calls(&beam_paths);
    assert_eq!(beam_calls.len(), 2);
    assert_eq!(beam_calls[0]["program"], "mvm");
    assert_eq!(
        args_of(&beam_calls[0]),
        vec!["--backend", "beam", "list", "--prefix", "zb-"]
    );
    assert_eq!(beam_calls[1]["program"], "node");
    let beam_node_args: Vec<String> = args_of(&beam_calls[1]);
    for beam_pair in [["--vcpus", "4"], ["--memory", "16"]] {
        let beam_at: usize = beam_node_args
            .iter()
            .position(|word| return word == beam_pair[0])
            .expect("beam size word");
        assert_eq!(
            beam_node_args
                .get(beam_at.saturating_add(1))
                .map(String::as_str),
            Some(beam_pair[1])
        );
    }
    assert!(
        !beam_node_args
            .iter()
            .any(|word| return word == "--guest-image")
    );
    assert!(!beam_node_args.iter().any(|word| return word == "--image"));

    // Libvirt gate and checks calls whose create recipe fails: exact list and create arguments.
    for (prefix, argv, expected_name) in [
        (
            "orchestrator-libvirt-gate-create-fails",
            vec!["--prefix", "zb-", "--backend", "libvirt", "zb-r1"],
            "zb-r1",
        ),
        (
            "orchestrator-libvirt-checks-create-fails",
            vec!["--prefix", "zh-", "--backend", "libvirt", "checks", "zh-r1"],
            "zh-r1",
        ),
    ] {
        let paths: CasePaths = CasePaths::new(
            prefix,
            &object_value(vec![(
                "answers",
                object_value(vec![
                    ("mvm", Value::Array(vec![stdout_answer(0, "")])),
                    ("node", Value::Array(vec![status_answer(1)])),
                ]),
            )]),
        );
        standin_env::activate_standins(&paths);
        let (libvirt_machine, libvirt_captured) = machine_with_outputs(&paths);
        let call_root: PathBuf = paths.root.path().join("worktree");
        fs::create_dir_all(call_root.as_path()).expect("libvirt worktree root is made");
        let argv_owned: Vec<String> = argv.iter().map(|word| return (*word).to_owned()).collect();
        let call = RemoteGateCall {
            argv: argv_owned,
            root: call_root,
            log_dir: paths.logs.clone(),
            commit_source: Some(RentedCommitSource::Push {
                reason: String::from("fixture commit source"),
            }),
            environment: RemoteGateEnvironment {
                backend_env: None,
                ovh_flavor_env: None,
                provider_records_directory: paths.root.path().join("provider-records"),
            },
        };
        let mut libvirt_console: RecordingConsole = RecordingConsole::default();
        let error = remote_gate_main(&libvirt_machine, &call, &mut libvirt_console)
            .expect_err("libvirt create failure refuses the call");
        assert!(
            error
                .message()
                .contains("the guest recipe's create step exited 1"),
            "{}",
            error.message()
        );
        let (_, libvirt_report) = libvirt_captured.text();
        assert_eq!(
            libvirt_report,
            format!("git-policy rented machine: making '{expected_name}' on the libvirt backend\n")
        );
        let libvirt_calls = read_calls(&paths);
        assert_eq!(libvirt_calls.len(), 2);
        assert_eq!(libvirt_calls[0]["program"], "mvm");
        let expected_prefix: &str = if expected_name == "zb-r1" {
            "zb-"
        } else {
            "zh-"
        };
        assert_eq!(
            args_of(&libvirt_calls[0]),
            vec!["--backend", "libvirt", "list", "--prefix", expected_prefix]
        );
        assert_eq!(libvirt_calls[1]["program"], "node");
        let node_args: Vec<String> = args_of(&libvirt_calls[1]);
        let backend_at: usize = node_args
            .iter()
            .position(|word| return word == "--backend")
            .expect("recipe names its backend");
        assert_eq!(
            node_args
                .get(backend_at.saturating_add(1))
                .map(String::as_str),
            Some("libvirt")
        );
        for libvirt_pair in [["--vcpus", "8"], ["--memory", "16"]] {
            let libvirt_at: usize = node_args
                .iter()
                .position(|word| return word == libvirt_pair[0])
                .expect("libvirt size word");
            assert_eq!(
                node_args
                    .get(libvirt_at.saturating_add(1))
                    .map(String::as_str),
                Some(libvirt_pair[1])
            );
        }
        assert!(!node_args.iter().any(|word| return word == "--guest-image"));
    }

    // Destroy with the two-letter prefix word accepted on a destroy call: it reaches the list.
    let prefix_paths: CasePaths = CasePaths::new(
        "orchestrator-destroy-two-letter-prefix",
        &object_value(vec![(
            "answers",
            object_value(vec![
                (
                    "mvm",
                    Value::Array(vec![stdout_answer(0, ""), stdout_answer(0, "")]),
                ),
                ("node", Value::Array(Vec::new())),
            ]),
        )]),
    );
    standin_env::activate_standins(&prefix_paths);
    let (prefix_machine, prefix_captured) = machine_with_outputs(&prefix_paths);
    let prefix_call = RemoteGateCall {
        argv: vec![
            String::from("--backend"),
            String::from("libvirt"),
            String::from("--prefix"),
            String::from("zb"),
            String::from("destroy"),
            String::from("zb-r1"),
        ],
        root: prefix_paths.root.path().join("worktree"),
        log_dir: prefix_paths.logs.clone(),
        commit_source: None,
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: prefix_paths.root.path().join("provider-records"),
        },
    };
    let mut prefix_console: RecordingConsole = RecordingConsole::default();
    let prefix_status: i32 = remote_gate_main(&prefix_machine, &prefix_call, &mut prefix_console)
        .expect("destroy with a two-letter prefix returns");
    assert_eq!(prefix_status, 0);
    let (_, prefix_report) = prefix_captured.text();
    assert_eq!(
        prefix_report,
        "git-policy rented machine: 'zb-r1' of the round 'zb-r1' is not on the listing of the prefix 'zb-' on the libvirt backend, so it never was or is already gone and counts as done\n\
git-policy rented machine: 'zb-r1-checks' of the round 'zb-r1' is not on the listing of the prefix 'zb-' on the libvirt backend, so it never was or is already gone and counts as done\n\
git-policy rented machine: nothing of the round 'zb-r1' of the prefix 'zb-' is left standing on the libvirt backend: 0 ended, and the listing read again named none of its machines\n"
    );
    let prefix_calls = read_calls(&prefix_paths);
    assert_eq!(prefix_calls.len(), 2);
    for call in &prefix_calls {
        assert_eq!(call["program"], "mvm");
        assert_eq!(
            args_of(call),
            vec!["--backend", "libvirt", "list", "--prefix", "zb-"]
        );
    }
}
