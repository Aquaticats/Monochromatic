//! Gate call lifecycle tests with the inert recording backend.

use std::path::PathBuf;

use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;
use git_policy_cli_container_tests::remote_verdict_evidence::{
    GateEvidenceTexts,
    evidence_lines_of,
};
use git_policy_cli_container_tests::remote_verdict_gate::remote_gate_main;
use git_policy_cli_container_tests::remote_verdict_machine_operations::GateMachineDestroy;
use git_policy_cli_container_tests::remote_verdict_script_constants::{
    CHECKS_ACTION_TIMEOUT_MS,
    GATE_ACTION_TIMEOUT_MS,
    GATE_PREPARE_TIMEOUT_MS,
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
};
use git_policy_cli_container_tests::rented_options_guest_backend_kind::GuestBackendKind as SizingKind;
use git_policy_cli_container_tests::rented_options_machine_image::gate_machine_create_words;
use git_policy_cli_container_tests::rented_options_machine_size::{
    GateFlavorVerdict,
    gate_flavor_verdict,
};

use crate::remote_verdict_gate_fixtures::{
    call_of,
    checks_log_of,
    gate_log_of,
    machine_with_files,
    push_source,
    stamped,
};
use crate::remote_verdict_support::{
    FakeMachine,
    RecordingConsole,
    scratch_dir,
};

#[test]
fn gate_call_success_prints_report_and_delivers_all_lines() {
    let scratch = scratch_dir("gate-success");
    let log_dir: PathBuf = scratch.path().join("logs");
    let gate_log: String = gate_log_of(0);
    let checks_log: String = checks_log_of([0, 0]);
    let machine = machine_with_files(gate_log.as_str(), checks_log.as_str());
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir.clone(),
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 0);
    assert!(log_dir.is_dir());
    assert!(console.stdout.contains(&String::from("gate status: 0")));
    assert!(!console.stdout.iter().any(|line| {
        return line.contains("gate wall time: not shown by this run");
    }));
    assert!(console.stdout.iter().any(|line| {
        return line.contains("pid-namespace controls: 4 of 4 passed");
    }));
    for task in ["test.unit", "lint.types"] {
        assert!(
            console
                .stdout
                .contains(&format!("check {task}: exit 0"))
        );
    }
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: fixture commit source";
    }));
    assert!(console.stderr.iter().any(|line| {
        return line.contains("boots kernel 7.0.0-28-generic");
    }));
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is destroyed and is no longer billed";
    }));
    let gate_files: GateEvidenceTexts = GateEvidenceTexts {
        log: gate_log.clone(),
        samples: stamped(1_796_091_002, "4321 "),
        timeline: format!(
            "{}{}",
            stamped(1_796_091_000, "gate-start"),
            stamped(1_796_091_004, "gate-status")
        ),
    };
    for line in evidence_lines_of(checks_log.as_str(), Some(&gate_files)) {
        assert!(console.stderr.contains(&line), "missing evidence {line}");
    }
    let calls = machine.calls.borrow();
    assert_eq!(calls.order.first().map(String::as_str), Some("announce-interrupt"));
    assert_eq!(calls.order.last().map(String::as_str), Some("watch-dropped"));
    assert_eq!(calls.watch_drops, 1);
    assert_eq!(calls.interrupts.len(), 1);
    assert_eq!(calls.creates.len(), 1);
    assert_eq!(calls.creates[0].chosen.name, "zb-r1");
    assert_eq!(calls.creates[0].backend.kind, GuestBackendKind::Libvirt);
    assert_eq!(
        calls.creates[0].create_words,
        gate_machine_create_words(SizingKind::Libvirt)
    );
    assert_eq!(calls.prepares.len(), 1);
    assert_eq!(calls.pushes.len(), 1);
    assert_eq!(calls.pushes[0].chosen.name, "zb-r1");
    assert_eq!(calls.pushes[0].backend.kind, GuestBackendKind::Libvirt);
    assert_eq!(calls.pushes[0].root, call.root);
    assert_eq!(calls.kernel_reads.len(), 1);
    assert_eq!(calls.copy_tokens, 4);
    assert_eq!(calls.call_tokens, 1);
    assert_eq!(calls.runs.len(), 2);
    assert_eq!(calls.runs[0].log, "rented-gate-prepare.log");
    assert_eq!(calls.runs[0].timeout_milliseconds, GATE_PREPARE_TIMEOUT_MS);
    assert_eq!(
        calls.runs[1].log,
        format!("rented-gate-stream-{}.log", machine.call_token)
    );
    assert_eq!(calls.runs[1].timeout_milliseconds, GATE_ACTION_TIMEOUT_MS);
    assert_eq!(calls.call_tokens, 1);
    assert_eq!(calls.host_commands.len(), 4);
    assert_eq!(calls.host_commands[0].args[4], RENTED_GATE_LOG);
    assert_eq!(calls.host_commands[3].args[4], RENTED_GATE_CHECKS_LOG);
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert_eq!(calls.gate_machine_destroys[0].0.name, "zb-r1");
    assert_eq!(calls.gate_machine_destroys[0].1.kind, GuestBackendKind::Libvirt);
}

#[test]
fn gate_call_red_check_ends_one_prints_tail_and_cleans_watch() {
    let scratch = scratch_dir("gate-red");
    let log_dir: PathBuf = scratch.path().join("logs");
    let gate_log: String = gate_log_of(1);
    let checks_log: String = checks_log_of([1, 0]);
    let machine = machine_with_files(gate_log.as_str(), checks_log.as_str());
    machine.run_statuses.borrow_mut().extend([0, 1]);
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 1);
    assert!(console.stdout.contains(&String::from(
        "check test.unit: exit 1, so this gate is not green"
    )));
    assert!(
        console
            .stderr
            .iter()
            .any(|line| return line.starts_with("gate log: "))
    );
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is destroyed and is no longer billed";
    }));
    let calls = machine.calls.borrow();
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert_eq!(calls.watch_drops, 1);
    assert_eq!(calls.runs.len(), 2);
}

#[test]
fn checks_call_prints_only_its_checks_and_reads_no_gate_file() {
    let scratch = scratch_dir("checks");
    let log_dir: PathBuf = scratch.path().join("logs");
    let checks_log: String = checks_log_of([0, 0]);
    let mut machine = machine_with_files("", checks_log.as_str());
    machine.make_made_now = false;
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "checks", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("checks returns");
    assert_eq!(status, 0);
    for task in ["test.unit", "lint.types"] {
        assert!(
            console
                .stdout
                .contains(&format!("check {task}: exit 0"))
        );
    }
    assert!(!console.stdout.iter().any(|line| return line.contains("stage ")));
    assert!(!console.stdout.iter().any(|line| return line.contains("gate status:")));
    assert!(!console.stdout.iter().any(|line| {
        return line.contains("gate wall time:");
    }));
    assert!(console.stderr.iter().any(|line| {
        return line.contains("stands on the libvirt provider");
    }));
    assert!(console.stderr.iter().any(|line| {
        return line.contains("rented-checks.log=");
    }));
    assert!(!console.stderr.iter().any(|line| {
        return line.contains("rented-gate.log=");
    }));
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is destroyed and is no longer billed";
    }));
    let calls = machine.calls.borrow();
    assert_eq!(calls.host_commands.len(), 1);
    assert_eq!(calls.host_commands[0].args[4], RENTED_GATE_CHECKS_LOG);
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert_eq!(calls.runs.len(), 2);
    assert_eq!(
        calls.runs[1].timeout_milliseconds,
        CHECKS_ACTION_TIMEOUT_MS
    );
}

#[test]
fn checks_call_red_mark_ends_one() {
    let scratch = scratch_dir("checks-red");
    let log_dir: PathBuf = scratch.path().join("logs");
    let machine = machine_with_files("", checks_log_of([0, 2]).as_str());
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "checks", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("checks returns");
    assert_eq!(status, 1);
    assert!(console.stdout.iter().any(|line| {
        return line.contains("check lint.types: exit 2, so this gate is not green");
    }));
}

/// What:
///  Runs a whole checks call whose script ended zero and whose checks log holds no lint.types mark.
/// Why:
///  a script that passed must still end one and name the check that left no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(1);
/// expect(stdout).toContain("check lint.types: left no answer in the checks' log, so this gate is not green");
/// ```
#[test]
fn checks_call_with_a_missing_check_mark_ends_one_and_names_it() {
    let scratch = scratch_dir("checks-missing-mark");
    let log_dir: PathBuf = scratch.path().join("logs");
    // What: `marked_checks_log` holds marks for every check at zero.
    // Why:  filtering out the lint.types line derives this fixture from the shared helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = checksLogOf([0, 0]);
    // ```
    let marked_checks_log: String = checks_log_of([0, 0]);
    // What: `checks_log` keeps the test.unit mark and drops the lint.types mark.
    // Why:  the missing mark is the fault this case names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = marked.split('\n').filter((line) => !line.includes('lint.types')).join('\n') + '\n';
    // ```
    let checks_log: String = marked_checks_log
        .lines()
        .filter(|line| return !line.contains("lint.types"))
        .collect::<Vec<&str>>()
        .join("\n")
        + "\n";
    let machine = machine_with_files("", checks_log.as_str());
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "checks", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("checks returns");
    assert_eq!(status, 1);
    assert!(console.stdout.contains(&String::from(
        "check lint.types: left no answer in the checks' log, so this gate is not green"
    )));
    assert!(console.stdout.contains(&String::from("check test.unit: exit 0")));
}

/// What:
///  Runs a gate call whose log names two distinct btrfs controls as not run without acknowledgement.
/// Why:
///  the verdict must name the count of controls that did not run and end the gate not green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(1);
/// expect(stdout).toContain('btrfs controls: 2 did not run');
/// expect(stdout.join('\n')).toContain('so this gate is not green');
/// ```
#[test]
fn gate_call_with_unacknowledged_btrfs_not_run_controls_names_count_and_ends_one() {
    // `scratch` keeps the host log folder and root inside a disposable folder.
    let scratch = scratch_dir("gate-btrfs-not-run");
    // `log_dir` is the host folder the call writes logs into.
    let log_dir: PathBuf = scratch.path().join("logs");
    // `gate_log` is a green-looking gate log whose suite named two btrfs controls as not run.
    let gate_log: String = format!(
        "{}{}{}{}{}{}",
        stamped(1_796_091_001, "PID NAMESPACE CONTROLS RAN: 4 of 4"),
        stamped(
            1_796_091_002,
            "    BTRFS CONTROL NOT RUN: a_control (fixture root /b is on Tmpfs; the host task native:test:host:btrfs covers it)"
        ),
        stamped(
            1_796_091_002,
            "    BTRFS CONTROL NOT RUN: a_control (fixture root /b is on Tmpfs; the host task native:test:host:btrfs covers it)"
        ),
        stamped(
            1_796_091_002,
            "    BTRFS CONTROL NOT RUN: b_control (fixture root /b is on Tmpfs; the host task native:test:host:btrfs covers it)"
        ),
        stamped(1_796_091_003, "stage clippy: 62 s, status 0"),
        stamped(1_796_091_004, "GATE-END=0"),
    );
    // `machine` serves those gate logs and the two green checks back to the call.
    let machine = machine_with_files(gate_log.as_str(), checks_log_of([0, 0]).as_str());
    // `call` is a gate call against the fake provider.
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    // `console` captures every line the call prints.
    let mut console = RecordingConsole::new(Vec::new(), 0);
    // `status` is the final verdict of the call.
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 1);
    assert!(console.stdout.iter().any(|line| {
        return line.contains("not run: 2 controls this run's log names as not run, none of them counted as passed");
    }));
    assert!(console.stdout.iter().any(|line| {
        return line.contains("btrfs controls: 2 did not run")
            && line.contains("2 of them were not acknowledged")
            && line.contains("so this gate is not green");
    }));
}

/// What:
///  Runs a gate call whose only btrfs skip is the control that needs a filesystem other than btrfs.
/// Why:
///  on a real btrfs fixture root that one skip is acknowledged and the gate stays green while naming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(0);
/// expect(stdout).toContain('btrfs controls: 1 did not run, and every one was acknowledged');
/// ```
#[test]
fn gate_call_with_acknowledged_off_btrfs_control_stays_green_and_names_it() {
    // `scratch` keeps the host log folder and root inside a disposable folder.
    let scratch = scratch_dir("gate-btrfs-acknowledged");
    // `log_dir` is the host folder the call writes logs into.
    let log_dir: PathBuf = scratch.path().join("logs");
    // `gate_log` is a green gate log whose suite skipped only the off-btrfs control.
    let gate_log: String = format!(
        "{}{}{}{}",
        stamped(1_796_091_001, "PID NAMESPACE CONTROLS RAN: 4 of 4"),
        stamped(
            1_796_091_002,
            "    BTRFS CONTROL NOT RUN: off-btrfs-ioctls (fixture root /b is on Btrfs; this control needs a filesystem that is not btrfs)"
        ),
        stamped(1_796_091_003, "stage clippy: 62 s, status 0"),
        stamped(1_796_091_004, "GATE-END=0"),
    );
    // `machine` serves those gate logs and the two green checks back to the call.
    let machine = machine_with_files(gate_log.as_str(), checks_log_of([0, 0]).as_str());
    // `call` is a gate call against the fake provider.
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    // `console` captures every line the call prints.
    let mut console = RecordingConsole::new(Vec::new(), 0);
    // `status` is the final verdict of the call.
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 0);
    assert!(console.stdout.iter().any(|line| {
        return line.contains("btrfs controls: 1 did not run")
            && line.contains("every one was acknowledged as needing another filesystem");
    }));
}

/// What:
///  Runs a whole gate call whose gate log ended zero with four controls passed and one red check.
/// Why:
///  a red check alone must end the call one while the report still names the green gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(1);
/// expect(stdout).toContain("check test.unit: exit 1, so this gate is not green");
/// ```
#[test]
fn gate_call_green_gate_with_one_red_check_ends_one_and_prints_report() {
    let scratch = scratch_dir("gate-green-red-check");
    let log_dir: PathBuf = scratch.path().join("logs");
    let gate_log: String = gate_log_of(0);
    let checks_log: String = checks_log_of([1, 0]);
    let machine = machine_with_files(gate_log.as_str(), checks_log.as_str());
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 1);
    assert!(console.stdout.contains(&String::from(
        "check test.unit: exit 1, so this gate is not green"
    )));
    assert!(console.stdout.contains(&String::from("check lint.types: exit 0")));
    assert!(console.stdout.contains(&String::from("gate status: 0")));
    assert!(console.stdout.iter().any(|line| {
        return line.contains("pid-namespace controls: 4 of 4 passed");
    }));
}

#[test]
fn destroy_call_ends_the_round_without_creating_anything() {
    let scratch = scratch_dir("destroy");
    let log_dir: PathBuf = scratch.path().join("logs");
    let machine = FakeMachine::default();
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "destroy", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        None,
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("destroy returns");
    assert_eq!(status, 0);
    let calls = machine.calls.borrow();
    assert_eq!(calls.order, vec![String::from("destroy-machines")]);
    assert_eq!(calls.destroys.len(), 1);
    assert!(calls.creates.is_empty());
    assert!(calls.pushes.is_empty());
}

/// What:
///  Runs refused backend and flavor calls and checks the catalogless backends take no flavor.
/// Why:
///  every refusal must happen before any provider or machine call,
///  while gcloud and the virtual provider accept an absent flavor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run.stderr).toContain("no backend named");
/// expect(mvmCalls).toEqual([]);
/// expect(gateFlavorVerdict({ backend: gcloud })).toEqual({ kind: 'allowed' });
/// ```
#[test]
fn gate_refuses_missing_backend_and_named_flavor_and_allows_absent_flavor_on_gcloud_backends() {
    // `corpus` is the committed remote verdict fixture, read for the missing backend sentence.
    let corpus: serde_json::Value = crate::remote_verdict_support::load_corpus();
    // `missing_backend_message` is the recorded refusal when neither place names a backend.
    let missing_backend_message: &str = corpus["cases"]
        .as_array()
        .expect("cases list")
        .iter()
        .find(|case| return case["id"].as_str() == Some("main/refuse/missing-backend"))
        .and_then(|case| return case["expected"]["errorMessage"].as_str())
        .expect("missing backend fixture message");
    for argv in [
        vec!["--prefix", "zb-", "checks", "zb-r1"],
        vec!["--prefix", "zb-", "destroy", "zb-r1"],
    ] {
        let scratch = scratch_dir("refuse-missing-backend-step");
        let log_dir: PathBuf = scratch.path().join("logs-not-made");
        let machine = FakeMachine::default();
        let call = call_of(argv.as_slice(), scratch.path().join("root"), log_dir.clone(), None);
        let mut console = RecordingConsole::new(Vec::new(), 0);
        let error = remote_gate_main(&machine, &call, &mut console)
            .expect_err("a call with no backend is refused");
        assert_eq!(error.message(), missing_backend_message, "argv {argv:?}");
        assert!(machine.calls.borrow().order.is_empty(), "argv {argv:?}");
        assert!(!log_dir.exists(), "argv {argv:?}");
    }
    for backend_word in ["gcloud", "local-beam-gcloud"] {
        // `sizing_kind` maps the backend word to the sizing enum the verdict reads.
        let sizing_kind = SizingKind::from_name(backend_word).expect("known sizing kind");
        assert_eq!(gate_flavor_verdict(sizing_kind, None), GateFlavorVerdict::Allowed);
        let scratch = scratch_dir("refuse-flavor");
        let log_dir: PathBuf = scratch.path().join("logs-not-made");
        let machine = FakeMachine::default();
        let argv = [
            "--prefix",
            "zb-",
            "--backend",
            backend_word,
            "--flavor",
            "c3-16-flex",
            "gate",
            "zb-r1",
        ];
        let call = call_of(argv.as_slice(), scratch.path().join("root"), log_dir.clone(), None);
        let mut console = RecordingConsole::new(Vec::new(), 0);
        let error = remote_gate_main(&machine, &call, &mut console)
            .expect_err("a named flavor on this backend is refused");
        assert!(error.message().contains("--flavor names a size in a provider's catalogue"), "{}", error.message());
        assert!(error.message().contains(&format!("backend '{backend_word}' has no catalogue of named sizes")), "{}", error.message());
        assert!(machine.calls.borrow().order.is_empty(), "backend {backend_word}");
        assert!(!log_dir.exists(), "backend {backend_word}");
    }
}

/// What:
///  Runs a green gate call and checks it destroys its machine after the report.
/// Why:
///  a rented machine bills by the second,
///  so a green call must not leave it standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(0);
/// expect(calls.gateMachineDestroys).toHaveLength(1);
/// ```
#[test]
fn gate_green_run_destroys_its_machine() {
    let scratch = scratch_dir("gate-green-destroys");
    let log_dir: PathBuf = scratch.path().join("logs");
    let machine =
        machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 0);
    let calls = machine.calls.borrow();
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert_eq!(calls.gate_machine_destroys[0].0.name, "zb-r1");
    assert_eq!(calls.gate_machine_destroys[0].1.kind, GuestBackendKind::Libvirt);
    assert_eq!(calls.order.last().map(String::as_str), Some("watch-dropped"));
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is destroyed and is no longer billed";
    }));
    assert!(!console.stderr.iter().any(|line| {
        return line.contains("stands with its images");
    }));
}

/// What:
///  Runs a red gate call and checks it destroys its machine.
/// Why:
///  a red verdict is still a finished call whose machine must stop billing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(1);
/// expect(calls.gateMachineDestroys).toHaveLength(1);
/// ```
#[test]
fn gate_red_run_destroys_its_machine() {
    let scratch = scratch_dir("gate-red-destroys");
    let log_dir: PathBuf = scratch.path().join("logs");
    let machine =
        machine_with_files(gate_log_of(1).as_str(), checks_log_of([1, 0]).as_str());
    machine.run_statuses.borrow_mut().extend([0, 1]);
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 1);
    let calls = machine.calls.borrow();
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert_eq!(calls.gate_machine_destroys[0].0.name, "zb-r1");
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is destroyed and is no longer billed";
    }));
}

/// What:
///  Runs a gate call that stops with an error after its machine was found.
/// Why:
///  an error after the machine exists must still end it before the error returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(error.message).toContain("preparing a gate");
/// expect(calls.gateMachineDestroys).toHaveLength(1);
/// ```
#[test]
fn gate_error_after_the_machine_is_found_destroys_it() {
    let scratch = scratch_dir("gate-error-destroys");
    let log_dir: PathBuf = scratch.path().join("logs");
    let machine =
        machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    machine.run_statuses.borrow_mut().push_back(1);
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let error = remote_gate_main(&machine, &call, &mut console)
        .expect_err("a failed preparation returns an error");
    assert!(error.message().contains("preparing a gate on 'zb-r1' exited 1"), "{}", error.message());
    let calls = machine.calls.borrow();
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert_eq!(calls.gate_machine_destroys[0].0.name, "zb-r1");
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is destroyed and is no longer billed";
    }));
}

/// What:
///  Runs a green gate call with `--keep-machine`.
/// Why:
///  a caller that will use the machine again at once asks to keep it and must be told it still bills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(0);
/// expect(calls.gateMachineDestroys).toEqual([]);
/// expect(stderr.at(-1)).toContain("billed until it is destroyed");
/// ```
#[test]
fn gate_keep_machine_keeps_it_and_says_it_is_billed() {
    let scratch = scratch_dir("gate-keep-machine");
    let log_dir: PathBuf = scratch.path().join("logs");
    let machine =
        machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    let call = call_of(
        &[
            "--prefix",
            "zb-",
            "--backend",
            "libvirt",
            "gate",
            "zb-r1",
            "--keep-machine",
        ],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 0);
    let calls = machine.calls.borrow();
    assert!(calls.gate_machine_destroys.is_empty());
    assert!(console.stderr.iter().any(|line| {
        return line.contains("stands with its images and its build folder");
    }));
    assert_eq!(
        console.stderr.last().map(String::as_str),
        Some("git-policy rented gate: --keep-machine kept 'zb-r1', and it is billed until it is destroyed; delete it with: mvm --backend libvirt destroy zb-r1")
    );
    assert!(!console.stderr.iter().any(|line| {
        return line.contains("is destroyed and is no longer billed");
    }));
}

/// What:
///  Runs a green gate call whose machine log cannot be pulled after two tries.
/// Why:
///  the machine holds the only copy of its logs,
///  so a failed pull keeps it and ends failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(1);
/// expect(calls.gateMachineDestroys).toEqual([]);
/// expect(stderr).toContain("billed until it is destroyed");
/// ```
#[test]
fn gate_failed_log_pull_keeps_machine_and_ends_failing() {
    let scratch = scratch_dir("gate-log-pull-fails");
    let log_dir: PathBuf = scratch.path().join("logs");
    let mut machine =
        machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    machine.pull_status = Some(1);
    let local_path: String = format!(
        "{}/rented-gate.log",
        log_dir.to_string_lossy()
    );
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 1);
    let calls = machine.calls.borrow();
    assert!(calls.gate_machine_destroys.is_empty());
    assert_eq!(calls.host_commands.len(), 2);
    assert!(console.stderr.iter().any(|line| {
        return line.contains("pulling /home/ubuntu/git-policy-cli-rented/rented-gate.log from 'zb-r1' failed after two tries");
    }));
    assert!(console.stderr.iter().any(|line| {
        return line == &format!("git-policy rented gate: fetch /home/ubuntu/git-policy-cli-rented/rented-gate.log with: mvm --backend libvirt pull zb-r1 /home/ubuntu/git-policy-cli-rented/rented-gate.log {local_path}");
    }));
    assert!(console.stderr.iter().any(|line| {
        return line.contains("billed until it is destroyed");
    }));
    assert!(!console.stderr.iter().any(|line| {
        return line.contains("is destroyed and is no longer billed");
    }));
}

/// What:
///  Runs a green gate call whose machine destroy fails.
/// Why:
///  the gate's printed verdict stays green while the status turns nonzero so nobody misses a billed machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(1);
/// expect(stdout).toContain("gate status: 0");
/// expect(stderr).toContain("the machine may still be billed");
/// ```
#[test]
fn gate_failed_destroy_keeps_verdict_and_ends_failing() {
    let scratch = scratch_dir("gate-destroy-fails");
    let log_dir: PathBuf = scratch.path().join("logs");
    let mut machine =
        machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    machine.gate_machine_destroy = GateMachineDestroy::Failed {
        reason: String::from("provider refused the destroy"),
    };
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 1);
    assert!(console.stdout.contains(&String::from("gate status: 0")));
    assert!(console.stdout.contains(&String::from("check test.unit: exit 0")));
    let calls = machine.calls.borrow();
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert!(console.stderr.iter().any(|line| {
        return line.contains("provider refused the destroy")
            && line.contains("the machine may still be billed")
            && line.contains("delete it with: mvm --backend libvirt destroy zb-r1");
    }));
}

/// What:
///  Runs a green gate call whose machine is already gone when cleanup starts.
/// Why:
///  a spot machine the provider took back costs nothing,
///  so it counts as destroyed and keeps the green status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(0);
/// expect(stderr).toContain("is already gone, so it counts as destroyed");
/// ```
#[test]
fn gate_machine_already_gone_counts_as_destroyed() {
    let scratch = scratch_dir("gate-machine-already-gone");
    let log_dir: PathBuf = scratch.path().join("logs");
    let mut machine =
        machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    machine.gate_machine_destroy = GateMachineDestroy::AlreadyGone;
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 0);
    let calls = machine.calls.borrow();
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is already gone, so it counts as destroyed and nothing is billed";
    }));
}

/// What:
///  Runs a green checks call and checks it destroys its machine.
/// Why:
///  a checks call rents the same machine and must not leave it billing either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(0);
/// expect(calls.gateMachineDestroys).toHaveLength(1);
/// ```
#[test]
fn checks_call_destroys_its_machine() {
    let scratch = scratch_dir("checks-destroys");
    let log_dir: PathBuf = scratch.path().join("logs");
    let mut machine = machine_with_files("", checks_log_of([0, 0]).as_str());
    machine.make_made_now = false;
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "checks", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("checks returns");
    assert_eq!(status, 0);
    let calls = machine.calls.borrow();
    assert_eq!(calls.gate_machine_destroys.len(), 1);
    assert_eq!(calls.gate_machine_destroys[0].0.name, "zb-r1");
    assert!(console.stderr.iter().any(|line| {
        return line == "git-policy rented gate: 'zb-r1' is destroyed and is no longer billed";
    }));
}
