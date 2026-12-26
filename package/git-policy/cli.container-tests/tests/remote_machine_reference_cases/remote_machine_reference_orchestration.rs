//! Replays listing,
//! create,
//! destroy and main cases with scripted runners.

use super::support::{
    ScriptedRunner,
    calls_value,
    fixture_document,
    input_string_list,
    input_text,
    object_value,
    ok_value,
    recipe_calls_value,
    scratch_dir,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_create::{
    RemoteMachineCreateFailure,
    make_the_machine_when_none_is_listed,
};
use git_policy_cli_container_tests::remote_machine_destroy::{
    DestroyChoice,
    MachineDestroyOutcome,
    destroy_one_machine,
    destroy_the_machines_of_the_round,
};
use git_policy_cli_container_tests::remote_machine_error::RemoteMachineFailure;
use git_policy_cli_container_tests::remote_machine_listing::{
    MachineListing,
    MachinesOfThePrefixListing,
    machine_listing,
    machines_of_the_prefix_listed,
};
use git_policy_cli_container_tests::remote_machine_machines_of_a_round::{
    line_of_a_machine_that_failed_to_end,
    line_of_ending_a_machine,
    line_of_ending_every_machine_of_the_prefix,
    line_of_machines_still_standing,
    line_of_nothing_left_after_a_step_that_failed,
    line_of_nothing_of_the_prefix_left,
    prefix_of_the_machines_name,
};
use git_policy_cli_container_tests::remote_machine_main::{
    RemoteMachineHooks,
    main as run_main,
};
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;
use serde_json::Value;

struct MissingMvmRunner;

impl RemoteMachineProgramRunner for MissingMvmRunner {
    fn run_command(
        &mut self,
        _program: &str,
        _args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        return CommandOutcome {
            status: -1,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: Some(String::from("spawn mvm ENOENT")),
        };
    }
}

struct RecordingHooks {
    prepare_calls: usize,
    snapshot_calls: usize,
}

impl RecordingHooks {
    fn new() -> Self {
        return Self {
            prepare_calls: 0,
            snapshot_calls: 0,
        };
    }
}

impl RemoteMachineHooks for RecordingHooks {
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _call_token: &str,
        _lock_path: Option<&str>,
        _write: &mut dyn FnMut(&str),
    ) -> Result<(), RemoteMachineFailure> {
        self.prepare_calls += 1;
        return Ok(());
    }

    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _root: &str,
    ) -> Result<(), RemoteMachineFailure> {
        self.snapshot_calls += 1;
        return Ok(());
    }
}

fn backend_of(input: &Value) -> GuestBackend {
    let word: &str = input.get("kind").and_then(Value::as_str).unwrap_or("ovh");
    let kind = kind_of(word).unwrap_or_else(|| panic!("known backend kind {word}"));
    return guest_backend_of(kind);
}

fn listing_value(listing: MachineListing) -> Value {
    return match listing {
        MachineListing::Listed => {
            object_value(vec![("kind", Value::String(String::from("listed")))])
        }
        MachineListing::NotListed => {
            object_value(vec![("kind", Value::String(String::from("not-listed")))])
        }
        MachineListing::Unreadable(unreadable) => object_value(vec![
            ("kind", Value::String(String::from("unreadable"))),
            ("command", Value::String(unreadable.command)),
            ("said", Value::String(unreadable.said)),
        ]),
    };
}

fn prefix_listing_value(listing: MachinesOfThePrefixListing) -> Value {
    return match listing {
        MachinesOfThePrefixListing::Read {
            names,
        } => {
            let values: Vec<Value> = names
                .iter()
                .map(|name| return Value::String(name.clone()))
                .collect();
            object_value(vec![
                ("kind", Value::String(String::from("read"))),
                ("names", Value::Array(values)),
            ])
        }
        MachinesOfThePrefixListing::Unreadable(unreadable) => object_value(vec![
            ("kind", Value::String(String::from("unreadable"))),
            ("command", Value::String(unreadable.command)),
            ("said", Value::String(unreadable.said)),
        ]),
    };
}

fn replay_machine_listing(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let backend: GuestBackend = backend_of(input);
    let chosen: GuestFacts = GuestFacts {
        name: String::from("zh-r1"),
        log_dir: String::from("/logs"),
    };
    let never_ran: bool =
        input.get("searchPath").and_then(Value::as_str) == Some("/nonexistent-path");
    let value: Value = if never_ran {
        let mut runner: MissingMvmRunner = MissingMvmRunner;
        let listing: MachineListing = machine_listing(&mut runner, &chosen, &backend);
        let listing_v: Value = listing_value(listing);
        let outcome: Value = object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", listing_v),
        ]);
        object_value(vec![
            ("outcome", outcome),
            ("mvmCalls", Value::Array(Vec::new())),
        ])
    } else {
        let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
        let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
        let listing: MachineListing = machine_listing(&mut runner, &chosen, &backend);
        let listing_v: Value = listing_value(listing);
        let outcome: Value = object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", listing_v),
        ]);
        let calls: Value = calls_value(runner.calls.as_slice());
        object_value(vec![("outcome", outcome), ("mvmCalls", calls)])
    };
    assert_eq!(value, *ok_value(expected, id), "case {id}");
}

fn replay_prefix_listing(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let backend: GuestBackend = backend_of(input);
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let listing: MachinesOfThePrefixListing =
        machines_of_the_prefix_listed(&mut runner, "zh-", &backend);
    let calls: Value = calls_value(runner.calls.as_slice());
    let actual: Value = object_value(vec![
        ("outcome", prefix_listing_value(listing)),
        ("mvmCalls", calls),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn create_outcome(result: Result<bool, RemoteMachineCreateFailure>) -> Value {
    return match result {
        Ok(made) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", object_value(vec![("made", Value::Bool(made))])),
        ]),
        Err(failure) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(failure.name().to_owned())),
            ("message", Value::String(failure.message().to_owned())),
        ]),
    };
}

fn replay_create(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let backend: GuestBackend = backend_of(input);
    let scratch = scratch_dir("create");
    let chosen: GuestFacts = GuestFacts {
        name: input_text(input, "callName").to_owned(),
        log_dir: scratch.path().to_string_lossy().into_owned(),
    };
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let mut report = |_line: &str| {};
    let result =
        make_the_machine_when_none_is_listed(&mut runner, &chosen, &backend, None, &mut report);
    let outcome: Value = create_outcome(result);
    let actual: Value = object_value(vec![
        ("outcome", outcome),
        ("mvmCalls", calls_value(runner.calls.as_slice())),
        (
            "recipeCalls",
            recipe_calls_value(runner.recipe_calls.as_slice()),
        ),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn replay_destroy(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let backend: GuestBackend = backend_of(input);
    let scratch = scratch_dir("destroy");
    let chosen: GuestFacts = GuestFacts {
        name: input_text(input, "callName").to_owned(),
        log_dir: scratch.path().to_string_lossy().into_owned(),
    };
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let mut report = |_line: &str| {};
    let choice: DestroyChoice = match prefix_of_the_machines_name(chosen.name.as_str()) {
        Ok(prefix) => DestroyChoice::AllOfPrefix(prefix),
        Err(_error) => DestroyChoice::Named(chosen.name.clone()),
    };
    let result =
        destroy_the_machines_of_the_round(&mut runner, &chosen, &backend, &choice, &mut report);
    let outcome: Value = match result {
        Ok(status) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", object_value(vec![("status", Value::from(status))])),
        ]),
        Err(error) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(error.name().to_owned())),
            ("message", Value::String(error.message().to_owned())),
        ]),
    };
    let actual: Value = object_value(vec![
        ("outcome", outcome),
        ("mvmCalls", calls_value(runner.calls.as_slice())),
        (
            "recipeCalls",
            recipe_calls_value(runner.recipe_calls.as_slice()),
        ),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn replay_main(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let argv: Vec<String> = input_string_list(input, "argv");
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let mut hooks: RecordingHooks = RecordingHooks::new();
    let scratch = scratch_dir("main");
    let log_dir: String = scratch.path().to_string_lossy().into_owned();
    let source = RentedCommitSource::Push {
        reason: String::from("this fixture names its own commit source"),
    };
    let mut report = |_line: &str| {};
    let mut write = |_text: &str| {};
    let result = run_main(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        "/work",
        Some(log_dir.as_str()),
        Some("9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f"),
        Some(source),
        &mut report,
        &mut write,
    );
    assert_eq!(hooks.prepare_calls, 0, "case {id}: prepare not reached");
    assert_eq!(hooks.snapshot_calls, 0, "case {id}: snapshot not reached");
    let outcome: Value = match result {
        Ok(status) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", object_value(vec![("status", Value::from(status))])),
        ]),
        Err(failure) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(failure.name().to_owned())),
            ("message", Value::String(failure.message().to_owned())),
        ]),
    };
    let expected_value: &Value = ok_value(expected, id);
    assert_eq!(outcome, expected_value["outcome"], "case {id}");
    assert_eq!(
        calls_value(runner.calls.as_slice()),
        expected_value["mvmCalls"],
        "case {id}"
    );
    assert_eq!(
        recipe_calls_value(runner.recipe_calls.as_slice()),
        expected_value["recipeCalls"],
        "case {id}"
    );
    let actual: Value = object_value(vec![
        ("outcome", outcome),
        ("mvmCalls", calls_value(runner.calls.as_slice())),
        (
            "recipeCalls",
            recipe_calls_value(runner.recipe_calls.as_slice()),
        ),
    ]);
    assert_eq!(actual, *expected_value, "case {id}");
}

/// What:
///  Runs `destroy_one_machine` over scripted listings and destroy recipe answers.
/// Why:
///  the gate call's cleanup must count an already gone machine as destroyed,
///  destroy a listed one,
///  and report a step or listing failure that leaves it standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await destroyOneMachine({ runner, chosen, backend })).toEqual({ kind: 'already-gone' });
/// ```
#[test]
fn one_machine_destroy_tells_a_gone_machine_from_a_failed_destroy() {
    let backend: GuestBackend = backend_of(&object_value(Vec::new()));
    let scratch = scratch_dir("one-machine-destroy");
    let chosen: GuestFacts = GuestFacts {
        name: String::from("zh-r1"),
        log_dir: scratch.path().to_string_lossy().into_owned(),
    };
    let listing = |stdout: &str| -> Value {
        return object_value(vec![
            ("status", Value::from(0)),
            ("stdout", Value::String(stdout.to_owned())),
        ]);
    };
    let answers_of = |listings: Vec<Value>| -> Value {
        return object_value(vec![(
            "answers",
            object_value(vec![("list", Value::Array(listings))]),
        )]);
    };
    let gone_input: Value = answers_of(vec![listing("")]);
    let mut gone_runner: ScriptedRunner = ScriptedRunner::from_input(&gone_input, &Value::Null);
    assert_eq!(
        destroy_one_machine(&mut gone_runner, &chosen, &backend),
        MachineDestroyOutcome::AlreadyGone
    );
    assert!(gone_runner.recipe_calls.is_empty());
    assert_eq!(gone_runner.calls.len(), 1);
    let listed_input: Value = answers_of(vec![
        listing("zh-r1                    active\n"),
        listing(""),
    ]);
    let mut listed_runner: ScriptedRunner = ScriptedRunner::from_input(&listed_input, &Value::Null);
    assert_eq!(
        destroy_one_machine(&mut listed_runner, &chosen, &backend),
        MachineDestroyOutcome::Destroyed
    );
    assert_eq!(listed_runner.recipe_calls.len(), 1);
    assert_eq!(listed_runner.recipe_calls[0].step, "destroy");
    assert_eq!(listed_runner.calls.len(), 2);
    let failed_input: Value = answers_of(vec![
        listing("zh-r1                    active\n"),
        listing("zh-r1                    active\n"),
    ]);
    let failures: Value = object_value(vec![("destroy zh-r1", Value::from(1))]);
    let mut failed_runner: ScriptedRunner = ScriptedRunner::from_input(&failed_input, &failures);
    assert_eq!(
        destroy_one_machine(&mut failed_runner, &chosen, &backend),
        MachineDestroyOutcome::Failed {
            reason: String::from("the guest recipe's destroy step exited 1"),
        }
    );
    assert_eq!(failed_runner.recipe_calls.len(), 1);
    assert_eq!(failed_runner.calls.len(), 2);
    let failed_then_gone_input: Value = answers_of(vec![
        listing("zh-r1                    active\n"),
        listing(""),
    ]);
    let mut failed_then_gone_runner: ScriptedRunner =
        ScriptedRunner::from_input(&failed_then_gone_input, &failures);
    assert_eq!(
        destroy_one_machine(&mut failed_then_gone_runner, &chosen, &backend),
        MachineDestroyOutcome::Destroyed
    );
    assert_eq!(failed_then_gone_runner.recipe_calls.len(), 1);
}

/// What:
///  Replays create and destroy fixture cases while capturing every report line.
/// Why:
///  the committed corpus checks calls and outcomes but not the exact sentences printed for OVH and the virtual provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [];
/// await destroyTheMachinesOfTheRound({ chosen, backend, report: (line) => lines.push(line) });
/// expect(lines).toEqual([...]);
/// ```
#[test]
fn create_and_destroy_report_lines_name_the_backend_and_standing_machines() {
    // `document` is the committed machine-controls corpus whose cases feed every scenario.
    let document: Value = fixture_document();
    // `case_of` borrows one case by its committed id.
    let case_of = |wanted: &str| -> &Value {
        return document["cases"]
            .as_array()
            .expect("cases list")
            .iter()
            .find(|case| return case["id"].as_str() == Some(wanted))
            .expect("committed case exists");
    };
    for (case_id, expected_line) in [
        (
            "create/reuse-listed",
            "git-policy rented machine: 'zh-r1' is listed already on the ovh backend, so this call uses it",
        ),
        (
            "create/create-none",
            "git-policy rented machine: making 'zh-r1' on the ovh backend",
        ),
    ] {
        // `case` is the fixture case whose scripted answers and failures feed the create.
        let case: &Value = case_of(case_id);
        // `input` is the case's input object.
        let input: &Value = &case["input"];
        // `backend` is the resolved backend record the case drives.
        let backend: GuestBackend = backend_of(input);
        // `scratch` holds the log folder the create writes no file into.
        let scratch = scratch_dir("report-create");
        // `chosen` names the call's machine and temporary log folder.
        let chosen: GuestFacts = GuestFacts {
            name: input_text(input, "callName").to_owned(),
            log_dir: scratch.path().to_string_lossy().into_owned(),
        };
        // `failures` is this case's failure map, empty for both create scenarios.
        let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
        // `runner` records calls and replays the case's answers.
        let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
        // `lines` collects every report line in print order.
        let mut lines: Vec<String> = Vec::new();
        // `report` appends one line to the collection.
        let mut report = |line: &str| {
            lines.push(line.to_owned());
        };
        // `result` is the created answer, true when the case made a machine.
        let result =
            make_the_machine_when_none_is_listed(&mut runner, &chosen, &backend, None, &mut report);
        assert!(result.is_ok(), "case {case_id}: {result:?}");
        assert_eq!(lines, vec![expected_line.to_owned()], "case {case_id}");
    }
    // `destroy_report` runs one destroy scenario and returns its status and report lines.
    let destroy_report = |case_id: &str| -> (i32, Vec<String>, GuestBackend, ScriptedRunner) {
        // `case` is the committed destroy scenario.
        let case: &Value = case_of(case_id);
        // `input` is the scenario's input object.
        let input: &Value = &case["input"];
        // `backend` is the backend record the scenario drives.
        let backend: GuestBackend = backend_of(input);
        // `scratch` holds the temporary log folder.
        let scratch = scratch_dir("report-destroy");
        // `chosen` names the machine and its temporary log folder.
        let chosen: GuestFacts = GuestFacts {
            name: input_text(input, "callName").to_owned(),
            log_dir: scratch.path().to_string_lossy().into_owned(),
        };
        // `failures` is the scenario's failure map.
        let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
        // `runner` records calls and replays the scenario's answers.
        let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
        // `lines` collects every report line in print order.
        let mut lines: Vec<String> = Vec::new();
        // `report` appends one line to the collection.
        let mut report = |line: &str| {
            lines.push(line.to_owned());
        };
        // `status` is the destroy call's returned status.
        let prefix: String = prefix_of_the_machines_name(chosen.name.as_str())
            .expect("fixture names a round's machine");
        let choice: DestroyChoice = DestroyChoice::AllOfPrefix(prefix);
        let status: i32 =
            destroy_the_machines_of_the_round(&mut runner, &chosen, &backend, &choice, &mut report)
                .expect("destroy returns");
        return (status, lines, backend, runner);
    };
    // OVH destroy where the call's own name is not listed: only the two other names end.
    let (ends_status, ends_lines, _, _) = destroy_report("destroy/ends-others-not-self");
    assert_eq!(ends_status, 0);
    assert_eq!(
        ends_lines,
        vec![
            line_of_ending_every_machine_of_the_prefix(
                "zh-",
                &[String::from("zh-r2"), String::from("zh-r3")],
                "ovh",
            ),
            line_of_ending_a_machine("zh-r2", "zh-", "ovh"),
            line_of_ending_a_machine("zh-r3", "zh-", "ovh"),
            line_of_nothing_of_the_prefix_left("zh-", 2, "ovh"),
        ]
    );
    assert!(
        !ends_lines
            .iter()
            .any(|line| return line.contains("ending 'zh-r1'"))
    );
    // OVH destroy where the second name's destroy step failed and that name still stands.
    let (standing_status, standing_lines, standing_backend, _) =
        destroy_report("destroy/second-step-fails-still-standing");
    assert_eq!(standing_status, 1);
    let failure_reason: &str = "the guest recipe's destroy step exited 1";
    assert_eq!(
        standing_lines,
        vec![
            line_of_ending_every_machine_of_the_prefix(
                "zh-",
                &[String::from("zh-r1"), String::from("zh-r2")],
                "ovh",
            ),
            line_of_ending_a_machine("zh-r1", "zh-", "ovh"),
            line_of_ending_a_machine("zh-r2", "zh-", "ovh"),
            line_of_a_machine_that_failed_to_end("zh-r2", failure_reason, "ovh"),
            line_of_machines_still_standing(
                "zh-",
                &[String::from("zh-r2")],
                1,
                standing_backend.mvm_argument_words.as_slice(),
                "ovh",
            ),
        ]
    );
    assert!(
        standing_lines
            .iter()
            .any(|line| return line.contains("end it with: mvm --backend ovh destroy zh-r2"))
    );
    assert!(
        !standing_lines
            .iter()
            .any(|line| return line.contains("end it with: mvm --backend ovh destroy zh-r1"))
    );
    assert!(
        !standing_lines
            .iter()
            .any(|line| return line.contains("nothing of the prefix"))
    );
    // OVH destroy where both names survived their destroy steps.
    let (both_status, both_lines, both_backend, _) = destroy_report("destroy/both-survive-fail");
    assert_eq!(both_status, 1);
    assert_eq!(
        both_lines,
        vec![
            line_of_ending_every_machine_of_the_prefix(
                "zh-",
                &[String::from("zh-r1"), String::from("zh-r2")],
                "ovh",
            ),
            line_of_ending_a_machine("zh-r1", "zh-", "ovh"),
            line_of_a_machine_that_failed_to_end("zh-r1", failure_reason, "ovh"),
            line_of_ending_a_machine("zh-r2", "zh-", "ovh"),
            line_of_a_machine_that_failed_to_end("zh-r2", failure_reason, "ovh"),
            line_of_machines_still_standing(
                "zh-",
                &[String::from("zh-r1"), String::from("zh-r2")],
                0,
                both_backend.mvm_argument_words.as_slice(),
                "ovh",
            ),
        ]
    );
    assert!(both_lines.iter().any(|line| return line.contains(
        "end them with: mvm --backend ovh destroy zh-r1, mvm --backend ovh destroy zh-r2"
    )));
    // OVH destroy where the first failed step left the listing empty: the failure names OVH and gives no end command.
    let (failed_status, failed_lines, _, _) = destroy_report("destroy/first-fails-listing-empty");
    assert_eq!(failed_status, 1);
    assert_eq!(
        failed_lines,
        vec![
            line_of_ending_every_machine_of_the_prefix(
                "zh-",
                &[String::from("zh-r1"), String::from("zh-r2")],
                "ovh",
            ),
            line_of_ending_a_machine("zh-r1", "zh-", "ovh"),
            line_of_a_machine_that_failed_to_end("zh-r1", failure_reason, "ovh"),
            line_of_ending_a_machine("zh-r2", "zh-", "ovh"),
            line_of_nothing_left_after_a_step_that_failed(
                "zh-",
                &[String::from("zh-r1")],
                1,
                "ovh",
            ),
        ]
    );
    let failed_line: &str = failed_lines
        .iter()
        .find(|line| return line.contains("failed and said"))
        .expect("failed line exists");
    assert!(failed_line.contains("on the ovh backend failed"));
    assert!(!failed_line.contains("end it with"));
    assert!(
        !failed_lines
            .iter()
            .any(|line| return line.contains("still holds"))
    );
    // Virtual provider destroy: recipe args carry its backend and report lines name it.
    let (virtual_status, virtual_lines, _, virtual_runner) =
        destroy_report("destroy/virtual-provider");
    assert_eq!(virtual_status, 0);
    assert_eq!(
        virtual_lines,
        vec![
            line_of_ending_every_machine_of_the_prefix(
                "zh-",
                &[String::from("zh-r1"), String::from("zh-r2")],
                "auto",
            ),
            line_of_ending_a_machine("zh-r1", "zh-", "auto"),
            line_of_ending_a_machine("zh-r2", "zh-", "auto"),
            line_of_nothing_of_the_prefix_left("zh-", 2, "auto"),
        ]
    );
    assert_eq!(virtual_runner.recipe_calls.len(), 2);
    for (index, expected_name) in ["zh-r1", "zh-r2"].into_iter().enumerate() {
        let raw_args: &[String] = virtual_runner.recipe_calls[index].raw_args.as_slice();
        assert!(
            raw_args.iter().any(|word| return word == "destroy"),
            "{expected_name}"
        );
        let backend_at: usize = raw_args
            .iter()
            .position(|word| return word == "--backend")
            .expect("destroy recipe names backend");
        assert_eq!(
            raw_args
                .get(backend_at.saturating_add(1))
                .map(String::as_str),
            Some("auto")
        );
        assert!(raw_args.iter().any(|word| return word == expected_name));
    }
}

pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "machineListing" => replay_machine_listing(input, expected, id),
        "machinesOfThePrefixListed" => replay_prefix_listing(input, expected, id),
        "makeTheMachineWhenNoneIsListed" => replay_create(input, expected, id),
        "destroyTheMachinesOfTheRound" => replay_destroy(input, expected, id),
        "main" => replay_main(input, expected, id),
        _ => return false,
    }
    return true;
}
