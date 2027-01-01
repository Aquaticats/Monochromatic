//! Gate call lifecycle tests with the inert recording backend.

use std::path::PathBuf;

use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;
use git_policy_cli_container_tests::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
use git_policy_cli_container_tests::remote_machine_log_follow::UNREADABLE_LOG_BOUND_MS;
use git_policy_cli_container_tests::remote_machine_steps::{
    FOLLOW_FINISH_MARGIN_MS,
    PREPARE_TIMEOUT_MS,
};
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
use git_policy_cli_container_tests::rented_machine_delete_after::GCLOUD_MAX_DELETE_AFTER_SECONDS;
use git_policy_cli_container_tests::rented_options_command_line::DEFAULT_CHECKS_DEADLINE_SECONDS;
use git_policy_cli_container_tests::rented_options_guest_backend_kind::GuestBackendKind as SizingKind;
use git_policy_cli_container_tests::rented_options_machine_image::gate_machine_create_words;
use git_policy_cli_container_tests::rented_options_machine_size::{
    GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS,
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
        assert!(console.stdout.contains(&format!("check {task}: exit 0")));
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
    assert_eq!(
        calls.order.first().map(String::as_str),
        Some("announce-interrupt")
    );
    assert_eq!(
        calls.order.last().map(String::as_str),
        Some("watch-dropped")
    );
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
    assert_eq!(
        calls.gate_machine_destroys[0].1.kind,
        GuestBackendKind::Libvirt
    );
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
        assert!(console.stdout.contains(&format!("check {task}: exit 0")));
    }
    assert!(
        !console
            .stdout
            .iter()
            .any(|line| return line.contains("stage "))
    );
    assert!(
        !console
            .stdout
            .iter()
            .any(|line| return line.contains("gate status:"))
    );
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
    assert_eq!(calls.runs[1].timeout_milliseconds, CHECKS_ACTION_TIMEOUT_MS);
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
    assert!(
        console
            .stdout
            .contains(&String::from("check test.unit: exit 0"))
    );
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
        "{}{}{}{}{}{}{}",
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
        stamped(
            1_796_091_002,
            "GATE-PODMAN-SHADOW=/home/ubuntu/.local/bin/podman RESOLVED=/home/ubuntu/git-policy-cli-rented/podman-shadow/monochromatic-podman-shadow-0.1.0-alpha.4-x86_64-unknown-linux-gnu/podman-shadow VERSION=0.1.0-alpha.4 PODMAN_VERSION=6.2.1"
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
        return line.contains(
            "not run: 2 controls this run's log names as not run, none of them counted as passed",
        );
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
        "{}{}{}{}{}",
        stamped(1_796_091_001, "PID NAMESPACE CONTROLS RAN: 4 of 4"),
        stamped(
            1_796_091_002,
            "    BTRFS CONTROL NOT RUN: off-btrfs-ioctls (fixture root /b is on Btrfs; this control needs a filesystem that is not btrfs)"
        ),
        stamped(
            1_796_091_002,
            "GATE-PODMAN-SHADOW=/home/ubuntu/.local/bin/podman RESOLVED=/home/ubuntu/git-policy-cli-rented/podman-shadow/monochromatic-podman-shadow-0.1.0-alpha.4-x86_64-unknown-linux-gnu/podman-shadow VERSION=0.1.0-alpha.4 PODMAN_VERSION=6.2.1"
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
    assert!(
        console
            .stdout
            .contains(&String::from("check lint.types: exit 0"))
    );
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
        &[
            "--prefix",
            "zb-",
            "--backend",
            "libvirt",
            "destroy",
            "zb-r1",
        ],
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
        let call = call_of(
            argv.as_slice(),
            scratch.path().join("root"),
            log_dir.clone(),
            None,
        );
        let mut console = RecordingConsole::new(Vec::new(), 0);
        let error = remote_gate_main(&machine, &call, &mut console)
            .expect_err("a call with no backend is refused");
        assert_eq!(error.message(), missing_backend_message, "argv {argv:?}");
        assert!(machine.calls.borrow().order.is_empty(), "argv {argv:?}");
        assert!(!log_dir.exists(), "argv {argv:?}");
    }
    for backend_word in ["gcloud", "auto"] {
        // `sizing_kind` maps the backend word to the sizing enum the verdict reads.
        let sizing_kind = SizingKind::from_name(backend_word).expect("known sizing kind");
        assert_eq!(
            gate_flavor_verdict(sizing_kind, None),
            GateFlavorVerdict::Allowed
        );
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
        let call = call_of(
            argv.as_slice(),
            scratch.path().join("root"),
            log_dir.clone(),
            None,
        );
        let mut console = RecordingConsole::new(Vec::new(), 0);
        let error = remote_gate_main(&machine, &call, &mut console)
            .expect_err("a named flavor on this backend is refused");
        assert!(
            error
                .message()
                .contains("--flavor names a size in a provider's catalogue"),
            "{}",
            error.message()
        );
        assert!(
            error.message().contains(&format!(
                "backend '{backend_word}' has no catalogue of named sizes"
            )),
            "{}",
            error.message()
        );
        assert!(
            machine.calls.borrow().order.is_empty(),
            "backend {backend_word}"
        );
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
    let machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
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
    assert_eq!(
        calls.gate_machine_destroys[0].1.kind,
        GuestBackendKind::Libvirt
    );
    assert_eq!(
        calls.order.last().map(String::as_str),
        Some("watch-dropped")
    );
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
    let machine = machine_with_files(gate_log_of(1).as_str(), checks_log_of([1, 0]).as_str());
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
    let machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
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
    assert!(
        error
            .message()
            .contains("preparing a gate on 'zb-r1' exited 1"),
        "{}",
        error.message()
    );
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
    let machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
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
        Some(
            "git-policy rented gate: --keep-machine kept 'zb-r1', and it is billed until it is destroyed; delete it with: mvm --backend libvirt destroy zb-r1"
        )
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
    let mut machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    machine.pull_status = Some(1);
    let local_path: String = format!("{}/rented-gate.log", log_dir.to_string_lossy());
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
    let mut machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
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
    assert!(
        console
            .stdout
            .contains(&String::from("check test.unit: exit 0"))
    );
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
    let mut machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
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

/// The sum the provider deletion time must be derived from,
/// built here from each existing bound rather than from the module's own sum constant.
fn expected_step_bounds_milliseconds() -> i64 {
    return PREPARE_TIMEOUT_MS
        + GATE_PREPARE_TIMEOUT_MS
        + CHECKS_ACTION_TIMEOUT_MS
        + GATE_ACTION_TIMEOUT_MS
        + FOLLOW_FINISH_MARGIN_MS
        + UNREADABLE_LOG_BOUND_MS
        + RECIPE_STEP_TIMEOUT_MS;
}

/// Read the deletion time in whole seconds from one create words list.
fn delete_after_seconds_of(create_words: &[String]) -> Option<u64> {
    let at: usize = create_words
        .iter()
        .position(|word| return word == "--delete-after")?;
    let duration: &str = create_words.get(at.saturating_add(1))?.as_str();
    return duration.strip_suffix('s')?.parse::<u64>().ok();
}

/// Run one call through the fake machine and return the create words it passed.
fn create_words_of_call(
    argv: &[&str],
    tag: &str,
) -> Vec<String> {
    let scratch = scratch_dir(tag);
    let log_dir: PathBuf = scratch.path().join("logs");
    let machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    let call = call_of(argv, scratch.path().join("root"), log_dir, push_source());
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let _status: i32 = remote_gate_main(&machine, &call, &mut console).expect("call returns");
    let calls = machine.calls.borrow();
    assert_eq!(
        calls.creates.len(),
        1,
        "{tag}: one machine create was attempted"
    );
    return calls.creates[0].create_words.clone();
}

/// What:
///  The Google Cloud create words carry `--delete-after` with a time derived from the step bounds and deadline.
/// Why:
///  the provider must delete the machine after the call's own longest possible life,
///  not a number of its own.
#[test]
fn google_cloud_create_words_derive_delete_after_from_the_step_bounds_and_deadline() {
    assert_eq!(
        GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS,
        expected_step_bounds_milliseconds()
    );
    let bounds_seconds: i64 = expected_step_bounds_milliseconds() / 1_000;
    for (step, deadline_seconds, tag) in [
        ("gate", 900_u64, "gcloud-delete-after-gate"),
        ("checks", 1_200_u64, "gcloud-delete-after-checks"),
    ] {
        let deadline_text: String = deadline_seconds.to_string();
        let argv: Vec<&str> = vec![
            "--prefix",
            "zb-",
            "--backend",
            "gcloud",
            "--checks-deadline-seconds",
            deadline_text.as_str(),
            step,
            "zb-r1",
        ];
        let words: Vec<String> = create_words_of_call(argv.as_slice(), tag);
        let expected_seconds: i64 =
            bounds_seconds + i64::try_from(deadline_seconds).expect("deadline fits");
        assert_eq!(
            words,
            vec![
                String::from("--vcpus"),
                String::from("8"),
                String::from("--memory"),
                String::from("32"),
                String::from("--delete-after"),
                format!("{expected_seconds}s"),
            ],
            "{tag}"
        );
    }
}

/// What:
///  A longer checks deadline gives Google Cloud a longer deletion time.
/// Why:
///  the deletion time follows the call's own deadline rather than ignoring it.
#[test]
fn google_cloud_delete_after_grows_with_the_checks_deadline() {
    let short: Vec<String> = create_words_of_call(
        &[
            "--prefix",
            "zb-",
            "--backend",
            "gcloud",
            "--checks-deadline-seconds",
            "900",
            "gate",
            "zb-r1",
        ],
        "gcloud-short-deadline",
    );
    let long: Vec<String> = create_words_of_call(
        &[
            "--prefix",
            "zb-",
            "--backend",
            "gcloud",
            "--checks-deadline-seconds",
            "5400",
            "gate",
            "zb-r1",
        ],
        "gcloud-long-deadline",
    );
    let short_seconds: u64 =
        delete_after_seconds_of(short.as_slice()).expect("short deletion time");
    let long_seconds: u64 = delete_after_seconds_of(long.as_slice()).expect("long deletion time");
    assert!(
        long_seconds > short_seconds,
        "{long_seconds} > {short_seconds}"
    );
    assert_eq!(long_seconds - short_seconds, 4_500);
}

/// What:
///  Every backend whose provider lacks the setting keeps its previous create words and has no `--delete-after`.
/// Why:
///  the virtual provider refuses the option in mvm,
///  and the other backends have no such provider flag.
#[test]
fn other_backends_keep_their_create_words_without_delete_after() {
    for (backend_word, expected, tag) in [
        (
            "beam",
            vec!["--vcpus", "4", "--memory", "16"],
            "no-delete-after-beam",
        ),
        (
            "libvirt",
            vec!["--vcpus", "8", "--memory", "16"],
            "no-delete-after-libvirt",
        ),
        (
            "ovh",
            vec!["--guest-image", "Ubuntu 26.04"],
            "no-delete-after-ovh",
        ),
        (
            "auto",
            vec!["--vcpus", "8", "--memory", "32"],
            "no-delete-after-auto",
        ),
    ] {
        let words: Vec<String> = create_words_of_call(
            &[
                "--prefix",
                "zb-",
                "--backend",
                backend_word,
                "--checks-deadline-seconds",
                "900",
                "gate",
                "zb-r1",
            ],
            tag,
        );
        let expected_words: Vec<String> = expected
            .iter()
            .map(|word| return (*word).to_string())
            .collect();
        assert_eq!(words, expected_words, "{tag}");
        assert!(delete_after_seconds_of(words.as_slice()).is_none(), "{tag}");
    }
}

/// What:
///  A kept Google Cloud machine gets time for this call and one following call,
///  and is not refused.
/// Why:
///  the next call reuses the listed machine and cannot extend the creation time it already carries.
#[test]
fn google_cloud_keep_machine_reserves_a_following_call_and_still_creates() {
    let without_keep: Vec<String> = create_words_of_call(
        &[
            "--prefix",
            "zb-",
            "--backend",
            "gcloud",
            "--checks-deadline-seconds",
            "1200",
            "gate",
            "zb-r1",
        ],
        "gcloud-without-keep-machine",
    );
    let with_keep: Vec<String> = create_words_of_call(
        &[
            "--prefix",
            "zb-",
            "--backend",
            "gcloud",
            "--checks-deadline-seconds",
            "1200",
            "gate",
            "zb-r1",
            "--keep-machine",
        ],
        "gcloud-with-keep-machine",
    );
    let bounds_seconds: i64 = expected_step_bounds_milliseconds() / 1_000;
    let following_deadline: i64 =
        i64::try_from(DEFAULT_CHECKS_DEADLINE_SECONDS.max(1_200)).expect("default deadline fits");
    let expected_without_keep: u64 = u64::try_from(bounds_seconds + 1_200).expect("positive");
    let expected_with_keep: u64 =
        u64::try_from(bounds_seconds + 1_200 + bounds_seconds + following_deadline)
            .expect("positive");
    assert_eq!(
        delete_after_seconds_of(without_keep.as_slice()),
        Some(expected_without_keep)
    );
    assert_eq!(
        delete_after_seconds_of(with_keep.as_slice()),
        Some(expected_with_keep)
    );
    assert!(expected_with_keep > expected_without_keep);
}

/// What:
///  A huge checks deadline still creates a Google Cloud machine,
///  capped at Google's longest accepted time.
/// Why:
///  a person can pass a huge deadline today and adding the deletion option must not refuse that call.
#[test]
fn google_cloud_huge_deadline_still_creates_with_the_longest_accepted_time() {
    let words: Vec<String> = create_words_of_call(
        &[
            "--prefix",
            "zb-",
            "--backend",
            "gcloud",
            "--checks-deadline-seconds",
            "999999999999999999999999999999",
            "gate",
            "zb-r1",
        ],
        "gcloud-huge-deadline",
    );
    assert_eq!(
        delete_after_seconds_of(words.as_slice()),
        Some(GCLOUD_MAX_DELETE_AFTER_SECONDS)
    );
    assert_eq!(GCLOUD_MAX_DELETE_AFTER_SECONDS, 120 * 24 * 60 * 60);
}

#[test]
fn gate_call_report_names_each_step_of_its_machine_with_its_seconds() {
    let scratch = scratch_dir("gate-steps");
    let mut machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0]).as_str());
    let timeline: String = [
        stamped(1_796_091_000, "step-began commit-fetch"),
        stamped(1_796_091_002, "step-began pants"),
        stamped(1_796_091_062, "step-ended pants 0"),
        stamped(1_796_091_100, "step-ended commit-fetch 0"),
        stamped(1_796_091_101, "gate-start"),
    ]
    .concat();
    machine
        .pull_files
        .insert(String::from("rented-timeline.log"), timeline);
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        scratch.path().join("logs"),
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let _status = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    for line in [
        "step commit-fetch: 100 s, status 0, from second 0 to second 100",
        "step pants: 60 s, status 0, from second 2 to second 62",
    ] {
        assert!(
            console.stdout.iter().any(|said| return said == line),
            "missing {line}: {:?}",
            console.stdout
        );
    }
}

/// The file a failed test image build keeps on the machine.
const FAILED_BUILD_FILE: &str = "rented-gate-test-image-build.log";

/// A gate log whose failed build names the file that holds all it printed.
fn gate_log_naming_a_kept_build() -> String {
    return format!(
        "{}{}",
        stamped(
            1_796_091_003,
            format!(
                "The whole output is in /home/ubuntu/git-policy-cli-rented/{FAILED_BUILD_FILE}"
            )
            .as_str(),
        ),
        gate_log_of(1),
    );
}

/// The files in the host log folder that end with the kept build's name.
fn kept_build_files(log_dir: &std::path::Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(log_dir).expect("log folder") {
        let path: PathBuf = entry.expect("entry").path();
        if path.to_string_lossy().ends_with(FAILED_BUILD_FILE) {
            found.push(path);
        }
    }
    return found;
}

#[test]
fn gate_call_keeps_a_failed_builds_whole_output_beside_its_logs() {
    let scratch = scratch_dir("gate-kept-build");
    let log_dir: PathBuf = scratch.path().join("logs");
    let gate_log: String = gate_log_naming_a_kept_build();
    let checks_log: String = checks_log_of([0, 0]);
    let mut machine = machine_with_files(gate_log.as_str(), checks_log.as_str());
    machine.pull_write_copy = true;
    machine.pull_files.insert(
        String::from(FAILED_BUILD_FILE),
        String::from("all the build printed\n"),
    );
    machine.run_statuses.borrow_mut().extend([0, 1]);
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        log_dir.clone(),
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    assert_eq!(status, 1);
    let kept: Vec<PathBuf> = kept_build_files(log_dir.as_path());
    assert_eq!(kept.len(), 1, "{:?}", console.stderr);
    assert_eq!(
        std::fs::read_to_string(kept[0].as_path()).expect("kept file"),
        "all the build printed\n"
    );
    let line: String = format!(
        "git-policy rented gate: the whole output of the failed build is on this computer in {}",
        kept[0].display()
    );
    assert!(console.stderr.contains(&line), "{:?}", console.stderr);
    assert_eq!(machine.calls.borrow().gate_machine_destroys.len(), 1);
}

#[test]
fn gate_call_keeps_the_machine_when_a_failed_builds_output_cannot_be_copied() {
    let scratch = scratch_dir("gate-unpulled-build");
    let log_dir: PathBuf = scratch.path().join("logs");
    let gate_log: String = gate_log_naming_a_kept_build();
    let checks_log: String = checks_log_of([0, 0]);
    let mut machine = machine_with_files(gate_log.as_str(), checks_log.as_str());
    machine.pull_write_copy = true;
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
    assert!(
        console.stderr.iter().any(|line| {
            return line.starts_with("git-policy rented gate: fetch ")
                && line.contains(FAILED_BUILD_FILE);
        }),
        "{:?}",
        console.stderr
    );
    assert!(machine.calls.borrow().gate_machine_destroys.is_empty());
}
