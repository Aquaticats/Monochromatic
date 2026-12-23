//! Gate call lifecycle tests with the inert recording backend.

use std::path::PathBuf;

use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;
use git_policy_cli_container_tests::remote_verdict_evidence::{
    GateEvidenceTexts,
    evidence_lines_of,
};
use git_policy_cli_container_tests::remote_verdict_gate::remote_gate_main;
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
    let checks_log: String = checks_log_of([0, 0, 0]);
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
    for task in ["test.unit", "lint.types", "lint.oxlint"] {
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
        return line.contains("delete it with: mvm --backend libvirt destroy zb-r1");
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
}

#[test]
fn gate_call_red_check_ends_one_prints_tail_and_cleans_watch() {
    let scratch = scratch_dir("gate-red");
    let log_dir: PathBuf = scratch.path().join("logs");
    let gate_log: String = gate_log_of(1);
    let checks_log: String = checks_log_of([1, 0, 0]);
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
        return line.contains("delete it with: mvm --backend libvirt destroy zb-r1");
    }));
    let calls = machine.calls.borrow();
    assert_eq!(calls.watch_drops, 1);
    assert_eq!(calls.runs.len(), 2);
}

#[test]
fn checks_call_prints_only_its_checks_and_reads_no_gate_file() {
    let scratch = scratch_dir("checks");
    let log_dir: PathBuf = scratch.path().join("logs");
    let checks_log: String = checks_log_of([0, 0, 0]);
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
    for task in ["test.unit", "lint.types", "lint.oxlint"] {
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
        return line.contains("delete it with:");
    }));
    let calls = machine.calls.borrow();
    assert_eq!(calls.host_commands.len(), 1);
    assert_eq!(calls.host_commands[0].args[4], RENTED_GATE_CHECKS_LOG);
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
    let machine = machine_with_files("", checks_log_of([0, 2, 0]).as_str());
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
    // What: `marked_checks_log` holds marks for all three checks at zero.
    // Why:  filtering out the lint.types line derives this fixture from the shared helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = checksLogOf([0, 0, 0]);
    // ```
    let marked_checks_log: String = checks_log_of([0, 0, 0]);
    // What: `checks_log` keeps test.unit and lint.oxlint marks and drops lint.types.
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
    assert!(console.stdout.contains(&String::from("check lint.oxlint: exit 0")));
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
    let checks_log: String = checks_log_of([1, 0, 0]);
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
    assert!(console.stdout.contains(&String::from("check lint.oxlint: exit 0")));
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
