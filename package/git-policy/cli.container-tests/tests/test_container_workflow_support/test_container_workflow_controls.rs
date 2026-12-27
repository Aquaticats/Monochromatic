//! What:
//!  Protocol controls for the test-container workflow over disposable roots
//!  and inert native stand-ins.
//! Why:
//!  The captured corpus proves the deterministic acceptance and refusal paths;
//!  these controls prove live output,
//!  descendant cancellation,
//!  capped stream reads,
//!  closed local environments and preparation rejection without a real container engine or service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await describe({ name: '', children: protocolControls });
//! ```

/// Import ordered environment maps.
use std::collections::BTreeMap;
/// Import filesystem operations for scenarios,
/// markers and pid files.
use std::fs;
/// Import executable permissions for the host sentinel links.
use std::os::unix::fs::PermissionsExt;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import process builder and command.
use std::process::Command;
/// Import child process wait status.
use std::process::{
    Child,
    ExitStatus,
    Stdio,
};
/// Import channels for the live stream readers.
use std::sync::mpsc;
/// Import thread join and spawning for the live stream readers.
use std::thread;
/// Import bounded timing for live reads and child waits.
use std::time::{
    Duration,
    Instant,
};

/// Import JSON values for scenarios and call records.
use serde_json::Value;

/// Import the fixture materialization helpers.
use crate::test_container_workflow_materialize::{
    install_stand_ins,
    materialize_repository,
    validate_local_environment,
};

/// Milliseconds one bounded wait in these controls allows a helper to finish.
const CONTROL_WAIT_MILLISECONDS: u64 = 20_000;
/// Milliseconds the descendant control gives the suite before its deadline fires.
const DESCENDANT_DEADLINE_MILLISECONDS: u64 = 1_500;
/// Milliseconds after the deadline before the descendant control hard-kills the suite.
const DESCENDANT_STOP_GRACE_MILLISECONDS: u64 = 10_000;
/// Milliseconds the overflow writer waits before it could leave its marker.
const OVERFLOW_SLEEP_MILLISECONDS: u64 = 2_000;
/// Bytes past the production capture limit the overflow writer prints.
const OVERFLOW_BYTES: u64 = 67_108_864 + 8_192;
/// The production capture limit the refusal sentence names.
const CAPTURE_LIMIT: usize = 67_108_864;

/// Build one JSON object from ordered key-value pairs without panicking macros.
fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: serde_json::Map<String, Value> = serde_json::Map::new();
    for (key, value) in entries {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Build one accepted baseline scenario with cached base and no seccomp filter.
fn base_scenario() -> Value {
    return object_value(vec![
        (
            "cachyosImage",
            Value::String(String::from("docker.io/cachyos/cachyos-v4:latest")),
        ),
        ("cachyosImageIdDigits", Value::String("c".repeat(64))),
        ("baseIdDigits", Value::String("b".repeat(64))),
        ("baseCached", Value::Bool(true)),
        ("seccomp", Value::String(String::from("disabled"))),
        (
            "images",
            Value::Array(vec![
                object_value(vec![("stdout", Value::String(String::new()))]),
                object_value(vec![("stdout", Value::String(String::new()))]),
            ]),
        ),
        (
            "testImageId",
            Value::String(String::from("fixture-test-image-id")),
        ),
        ("suiteId", Value::String(String::from("fixture-suite-id"))),
        ("clippyId", Value::String(String::from("fixture-clippy-id"))),
        (
            "suite",
            object_value(vec![
                ("exit", Value::from(0)),
                ("stdout", Value::String(String::new())),
                ("stderr", Value::String(String::new())),
            ]),
        ),
        (
            "clippy",
            object_value(vec![
                ("exit", Value::from(0)),
                ("stdout", Value::String(String::new())),
                ("stderr", Value::String(String::new())),
            ]),
        ),
    ]);
}

/// Create one disposable materialized repository root.
fn disposable_root(prefix: &str) -> tempfile::TempDir {
    let manifest_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let base: PathBuf = manifest_directory.join("target/test-container-workflow-tests");
    fs::create_dir_all(base.as_path()).expect("workflow scratch base exists");
    let root_directory = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("workflow scratch root is created");
    materialize_repository(root_directory.path());
    let bin_directory: PathBuf = install_stand_ins(root_directory.path());
    validate_local_environment(bin_directory.as_path(), root_directory.path());
    return root_directory;
}

/// Write one scenario and reset the local stand-in call log.
fn write_scenario(
    root: &Path,
    scenario: &Value,
) {
    let state_directory: PathBuf = root.join("state");
    fs::create_dir_all(state_directory.as_path()).expect("stand-in state directory exists");
    fs::write(
        state_directory.join("scenario.json"),
        serde_json::to_string(scenario).expect("scenario serializes"),
    )
    .expect("scenario writes");
    fs::write(state_directory.join("calls.jsonl"), b"").expect("call log starts empty");
}

/// Build the closed local environment the workflow's child programs receive.
fn local_environment(
    root: &Path,
    record_path: bool,
) -> BTreeMap<String, String> {
    let bin_directory: PathBuf = root.join("fake-bin");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        bin_directory.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("HOME"),
        root.join("home").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        root.join("runtime").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
        String::from("off"),
    );
    environment.insert(
        String::from("WORKFLOW_STANDIN_LOG"),
        root.join("state/calls.jsonl")
            .to_string_lossy()
            .into_owned(),
    );
    environment.insert(
        String::from("WORKFLOW_STANDIN_STATE"),
        root.join("state").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("WORKFLOW_STANDIN_SCENARIO"),
        root.join("state/scenario.json")
            .to_string_lossy()
            .into_owned(),
    );
    environment.insert(
        String::from("WORKFLOW_STANDIN_ROOT"),
        root.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("WORKFLOW_STANDIN_TOOLCHAIN_RUSTC"),
        root.join("fixture-toolchain/bin/rustc")
            .to_string_lossy()
            .into_owned(),
    );
    if record_path {
        environment.insert(
            String::from("WORKFLOW_STANDIN_RECORD_PATH"),
            String::from("1"),
        );
    }
    return environment;
}

/// Build a process environment whose PATH holds stand-ins that record leaked calls.
fn sentinel_process_environment(root: &Path) -> BTreeMap<String, String> {
    let host_bin: PathBuf = root.join("host-bin");
    fs::create_dir_all(host_bin.as_path()).expect("host sentinel bin exists");
    let helper: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_test_container_workflow_stand_in"));
    for program in ["podman", "cargo", "rustup", "node"] {
        let link: PathBuf = host_bin.join(program);
        std::os::unix::fs::symlink(helper.as_path(), link.as_path())
            .expect("host sentinel link is made");
        let metadata = fs::metadata(link.as_path()).expect("host sentinel link exists");
        assert!(
            metadata.permissions().mode() & 0o111 != 0,
            "host sentinel {program} is executable"
        );
    }
    let host_state: PathBuf = root.join("state-host");
    fs::create_dir_all(host_state.as_path()).expect("host sentinel state exists");
    let host_log: PathBuf = root.join("state/host-calls.jsonl");
    fs::write(host_log.as_path(), b"").expect("host sentinel log starts empty");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        host_bin.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("WORKFLOW_STANDIN_LOG"),
        host_log.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("WORKFLOW_STANDIN_STATE"),
        host_state.to_string_lossy().into_owned(),
    );
    return environment;
}

/// Write the library probe's workflow input and check bounds.
fn write_probe_configuration(
    root: &Path,
    environment: &BTreeMap<String, String>,
    deadline_milliseconds: u64,
    stop_grace_milliseconds: u64,
) {
    let environment_object: serde_json::Map<String, Value> = environment
        .iter()
        .map(|(name, value)| return (name.clone(), Value::String(value.clone())))
        .collect();
    let mut configuration: serde_json::Map<String, Value> = serde_json::Map::new();
    configuration.insert("environment".to_string(), Value::Object(environment_object));
    configuration.insert("arguments".to_string(), Value::Array(Vec::new()));
    configuration.insert(
        "deadlineMilliseconds".to_string(),
        Value::from(deadline_milliseconds),
    );
    configuration.insert(
        "stopGraceMilliseconds".to_string(),
        Value::from(stop_grace_milliseconds),
    );
    fs::write(
        root.join("state/library-probe.json"),
        serde_json::to_string(&Value::Object(configuration))
            .expect("probe configuration serializes"),
    )
    .expect("probe configuration writes");
}

/// Spawn the library probe process with its own process environment.
fn spawn_probe_child(
    root: &Path,
    process_environment: &BTreeMap<String, String>,
    deadline_milliseconds: u64,
    stop_grace_milliseconds: u64,
    input_environment: &BTreeMap<String, String>,
) -> Child {
    write_probe_configuration(
        root,
        input_environment,
        deadline_milliseconds,
        stop_grace_milliseconds,
    );
    return Command::new(env!("CARGO_BIN_EXE_test_container_workflow_library_probe"))
        .arg(root)
        .env_clear()
        .envs(process_environment)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("library probe starts");
}

/// Wait for one child within a bound and kill it when the wait outlives that bound.
fn wait_with_bound(
    child: &mut Child,
    bound: Duration,
) -> ExitStatus {
    let deadline: Instant = Instant::now() + bound;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) => {}
            Err(error) => panic!("child wait failed: {error}"),
        }
        if Instant::now() >= deadline {
            let _killed = child.kill();
            let _waited = child.wait();
            panic!("child outlived its control bound");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// Read the JSON lines one stand-in wrote to its call log.
fn call_records(log_path: &Path) -> Vec<Value> {
    let text: String = fs::read_to_string(log_path).unwrap_or_default();
    let mut records: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        records.push(serde_json::from_str(line).expect("call record is JSON"));
    }
    return records;
}

/// Run the workflow binary over one disposable root and local environment.
fn run_workflow_binary(
    root: &Path,
    environment: &BTreeMap<String, String>,
) -> std::process::Output {
    let working_directory: PathBuf = root.join("package/git-policy/cli");
    return Command::new(env!("CARGO_BIN_EXE_run_test_container"))
        .current_dir(working_directory.as_path())
        .env_clear()
        .envs(environment)
        .stdin(Stdio::null())
        .output()
        .expect("workflow binary runs");
}

/// Poll whether one recorded process number is gone.
fn process_is_gone(pid: u32) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let Some(raw_pid) = i32::try_from(pid).ok() else {
            return true;
        };
        let Some(process_id) = rustix::process::Pid::from_raw(raw_pid) else {
            return true;
        };
        match rustix::process::test_kill_process(process_id) {
            Ok(()) => {}
            Err(_gone) => return true,
        }
        thread::sleep(Duration::from_millis(20));
    }
    return false;
}

/// Kill one recorded pid if it still names a live process.
struct PidGuard {
    /// The process number the test must not leave behind.
    pid: u32,
}

/// End the recorded process when the control returns,
/// whether it passed or failed.
impl Drop for PidGuard {
    fn drop(&mut self) {
        let Some(raw_pid) = i32::try_from(self.pid).ok() else {
            return;
        };
        let Some(process_id) = rustix::process::Pid::from_raw(raw_pid) else {
            return;
        };
        let _sent: Result<(), rustix::io::Errno> =
            rustix::process::kill_process(process_id, rustix::process::Signal::KILL);
    }
}

/// Check every local stand-in call recorded its closed PATH and no host sentinel ran.
fn assert_closed_environment(
    root: &Path,
    records: &[Value],
) {
    assert!(
        !records.is_empty(),
        "the workflow called its local stand-ins"
    );
    let expected_path: String = root.join("fake-bin").to_string_lossy().into_owned();
    for record in records {
        let role: &str = record["role"].as_str().expect("call role");
        let path: &str = record["path"]
            .as_str()
            .expect("local stand-in records the PATH it received");
        assert_eq!(
            path, expected_path,
            "stand-in {role} receives the closed PATH"
        );
    }
    let host_records: Vec<Value> = call_records(root.join("state/host-calls.jsonl").as_path());
    assert!(
        host_records.is_empty(),
        "no child may reach the probe process PATH: {host_records:?}"
    );
}

/// Check the workflow accepts arguments from a caller-supplied environment
/// even when the calling process has a different PATH.
#[test]
fn workflow_passes_the_supplied_closed_environment_to_every_stand_in() {
    let root_directory = disposable_root("control-closed-environment-");
    let root: &Path = root_directory.path();
    write_scenario(root, &base_scenario());
    let input_environment: BTreeMap<String, String> = local_environment(root, true);
    let process_environment: BTreeMap<String, String> = sentinel_process_environment(root);
    let mut child: Child = spawn_probe_child(
        root,
        &process_environment,
        3_600_000,
        180_000,
        &input_environment,
    );
    let status: ExitStatus =
        wait_with_bound(&mut child, Duration::from_millis(CONTROL_WAIT_MILLISECONDS));
    let output = child.wait_with_output().expect("probe output reads");
    assert_eq!(
        status.code(),
        Some(0),
        "probe accepted: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let records: Vec<Value> = call_records(root.join("state/calls.jsonl").as_path());
    assert_closed_environment(root, records.as_slice());
}

/// Check stale sidecar preparation rejection reads the local Cargo stand-in.
#[test]
fn preparation_rejection_uses_the_local_closed_environment() {
    let root_directory = disposable_root("control-preparation-rejection-");
    let root: &Path = root_directory.path();
    let mut scenario: Value = base_scenario();
    scenario["staleSidecar"] = Value::Bool(true);
    write_scenario(root, &scenario);
    let input_environment: BTreeMap<String, String> = local_environment(root, true);
    let process_environment: BTreeMap<String, String> = sentinel_process_environment(root);
    let mut child: Child = spawn_probe_child(
        root,
        &process_environment,
        3_600_000,
        180_000,
        &input_environment,
    );
    let status: ExitStatus =
        wait_with_bound(&mut child, Duration::from_millis(CONTROL_WAIT_MILLISECONDS));
    let output = child.wait_with_output().expect("probe output reads");
    assert_eq!(status.code(), Some(1), "stale sidecar is refused");
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr_text.contains(
            "NativeVerificationError: cli.fuzz: its Cargo.lock no longer agrees with cli/Cargo.lock"
        ),
        "preparation refusal sentence: {stderr_text}"
    );
    let records: Vec<Value> = call_records(root.join("state/calls.jsonl").as_path());
    assert_closed_environment(root, records.as_slice());
}

/// Check that an image which does not say its Git starts neither test container.
#[test]
fn workflow_starts_no_test_container_when_the_image_does_not_say_its_git() {
    let root_directory = disposable_root("control-unknown-git-");
    let root: &Path = root_directory.path();
    let mut scenario: Value = base_scenario();
    // A stand-in: no engine's words are claimed.
    scenario["gitVersion"] = object_value(vec![
        ("status", Value::from(127)),
        ("stdout", Value::String(String::new())),
        (
            "stderr",
            Value::String(String::from("stand-in: no git here\n")),
        ),
    ]);
    write_scenario(root, &scenario);
    let output = run_workflow_binary(root, &local_environment(root, false));
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(output.status.code(), Some(1), "{stderr_text}");
    assert!(
        stderr_text.contains("The test image fixture-test-image-id did not say which Git release it holds, so no test in that image is started"),
        "{stderr_text}"
    );
    assert!(stderr_text.contains("status 127"), "{stderr_text}");
    let started_checks: usize = call_records(root.join("state/calls.jsonl").as_path())
        .iter()
        .filter(|record| {
            return record["args"]
                .as_array()
                .is_some_and(|words| return words.iter().any(|word| return word == "--cidfile"));
        })
        .count();
    assert_eq!(started_checks, 0);
}

/// Check the suite's inherited output reaches stdout and stderr while it still runs.
#[test]
fn suite_output_streams_live_to_its_stdout_and_stderr_destinations() {
    let root_directory = disposable_root("control-live-output-");
    let root: &Path = root_directory.path();
    let release_file: PathBuf = root.join("state/live-release");
    let mut scenario: Value = base_scenario();
    scenario["suiteLive"] = object_value(vec![
        ("stdout", Value::String(String::from("LIVE SUITE OUT\n"))),
        ("stderr", Value::String(String::from("LIVE SUITE ERR\n"))),
    ]);
    scenario["suiteLiveReleaseFile"] = Value::String(release_file.to_string_lossy().into_owned());
    scenario["clippy"] = object_value(vec![
        ("exit", Value::from(0)),
        ("stdout", Value::String(String::from("CLIPPY HIDDEN\n"))),
        ("stderr", Value::String(String::new())),
    ]);
    write_scenario(root, &scenario);
    let environment: BTreeMap<String, String> = local_environment(root, false);
    let working_directory: PathBuf = root.join("package/git-policy/cli");
    let mut child: Child = Command::new(env!("CARGO_BIN_EXE_run_test_container"))
        .current_dir(working_directory.as_path())
        .env_clear()
        .envs(&environment)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("workflow binary starts");
    let standard_output = child.stdout.take().expect("stdout pipe is present");
    let standard_error = child.stderr.take().expect("stderr pipe is present");
    let (sender, receiver) = mpsc::channel::<(bool, String)>();
    let out_sender = sender.clone();
    let out_reader = thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(standard_output);
        for line in reader.lines() {
            let Ok(text) = line else {
                break;
            };
            if out_sender.send((true, text)).is_err() {
                break;
            }
        }
    });
    let err_reader = thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(standard_error);
        for line in reader.lines() {
            let Ok(text) = line else {
                break;
            };
            if sender.send((false, text)).is_err() {
                break;
            }
        }
    });
    let deadline: Instant = Instant::now() + Duration::from_secs(15);
    let mut stdout_lines: Vec<String> = Vec::new();
    let mut stderr_lines: Vec<String> = Vec::new();
    let mut saw_live_stdout: bool = false;
    let mut saw_live_stderr: bool = false;
    while !(saw_live_stdout && saw_live_stderr) && Instant::now() < deadline {
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        let Ok((is_stdout, line)) = receiver.recv_timeout(remaining) else {
            break;
        };
        if is_stdout {
            if line == "LIVE SUITE OUT" {
                saw_live_stdout = true;
            }
            stdout_lines.push(line);
        } else {
            if line == "LIVE SUITE ERR" {
                saw_live_stderr = true;
            }
            stderr_lines.push(line);
        }
    }
    if !(saw_live_stdout && saw_live_stderr) {
        let _killed = child.kill();
        let _waited = child.wait();
        let _ = out_reader.join();
        let _ = err_reader.join();
        panic!("suite output did not arrive live before its release");
    }
    let still_running = child.try_wait().expect("workflow status reads");
    assert!(
        still_running.is_none(),
        "the suite was still running when both live lines arrived"
    );
    fs::write(release_file.as_path(), b"go").expect("live release writes");
    let status: ExitStatus =
        wait_with_bound(&mut child, Duration::from_millis(CONTROL_WAIT_MILLISECONDS));
    let _ = out_reader.join();
    let _ = err_reader.join();
    while let Ok((is_stdout, line)) = receiver.try_recv() {
        if is_stdout {
            stdout_lines.push(line);
        } else {
            stderr_lines.push(line);
        }
    }
    assert_eq!(status.code(), Some(0), "live run succeeds");
    assert!(
        stdout_lines
            .iter()
            .any(|line| return line == "LIVE SUITE OUT")
    );
    assert!(
        !stderr_lines
            .iter()
            .any(|line| return line == "LIVE SUITE OUT")
    );
    assert!(
        stderr_lines
            .iter()
            .any(|line| return line == "LIVE SUITE ERR")
    );
    assert!(
        !stdout_lines
            .iter()
            .any(|line| return line == "LIVE SUITE ERR")
    );
    assert!(
        !stdout_lines
            .iter()
            .chain(stderr_lines.iter())
            .any(|line| return line.contains("CLIPPY HIDDEN")),
        "captured Clippy output does not stream to either destination"
    );
}

/// Check a deadline stops a SIGTERM-ignoring suite and its descendant.
#[test]
fn workflow_deadline_cancels_a_sigterm_ignoring_suite_and_its_descendant() {
    let root_directory = disposable_root("control-descendant-cancel-");
    let root: &Path = root_directory.path();
    let descendant_pid_file: PathBuf = root.join("state/descendant.pid");
    let mut scenario: Value = base_scenario();
    scenario["suiteIgnoreTerm"] = Value::Bool(true);
    scenario["suiteHang"] = Value::Bool(true);
    scenario["suiteDescendantPidFile"] =
        Value::String(descendant_pid_file.to_string_lossy().into_owned());
    scenario["suiteDescendantIgnoreTerm"] = Value::Bool(true);
    write_scenario(root, &scenario);
    let environment: BTreeMap<String, String> = local_environment(root, false);
    let mut child: Child = spawn_probe_child(
        root,
        &environment,
        DESCENDANT_DEADLINE_MILLISECONDS,
        DESCENDANT_STOP_GRACE_MILLISECONDS,
        &environment,
    );
    // Wait for the probe to end, which its timeout does after the suite started,
    // rather than timing how long the loaded machine takes to start the program.
    let status: ExitStatus = wait_with_bound(
        &mut child,
        Duration::from_millis(
            CONTROL_WAIT_MILLISECONDS
                + DESCENDANT_DEADLINE_MILLISECONDS
                + DESCENDANT_STOP_GRACE_MILLISECONDS,
        ),
    );
    let output = child.wait_with_output().expect("probe output reads");
    assert!(
        descendant_pid_file.is_file(),
        "suite descendant wrote its pid file"
    );
    let descendant_text: String =
        fs::read_to_string(descendant_pid_file.as_path()).expect("descendant pid reads");
    let descendant_pid: u32 = descendant_text
        .trim()
        .parse::<u32>()
        .expect("descendant pid is a number");
    let _guard: PidGuard = PidGuard {
        pid: descendant_pid,
    };
    assert_eq!(status.code(), Some(1), "the deadline refuses the run");
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr_text.contains("podman run was still running after 1500 ms"),
        "deadline refusal names the suite bound: {stderr_text}"
    );
    assert!(
        process_is_gone(descendant_pid),
        "the suite descendant {descendant_pid} survived cancellation"
    );
}

/// Check an oversized image listing is stopped at the capture limit.
#[test]
fn workflow_caps_image_listing_output_and_stops_the_writer() {
    let root_directory = disposable_root("control-images-overflow-");
    let root: &Path = root_directory.path();
    let marker_file: PathBuf = root.join("state/images-overflow-marker");
    let mut scenario: Value = base_scenario();
    scenario["imagesOverflow"] = object_value(vec![
        ("bytes", Value::from(OVERFLOW_BYTES)),
        (
            "sleepMilliseconds",
            Value::from(OVERFLOW_SLEEP_MILLISECONDS),
        ),
        (
            "markerFile",
            Value::String(marker_file.to_string_lossy().into_owned()),
        ),
        ("status", Value::from(0)),
    ]);
    write_scenario(root, &scenario);
    let environment: BTreeMap<String, String> = local_environment(root, false);
    let output = run_workflow_binary(root, &environment);
    assert_eq!(
        output.status.code(),
        Some(1),
        "image listing overflow refuses"
    );
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        stderr_text,
        format!(
            "NativeVerificationError: podman images produced more than {CAPTURE_LIMIT} bytes on one output stream.\n"
        ),
        "image listing overflow sentence"
    );
    assert!(
        !marker_file.exists(),
        "the writer was stopped at the capture limit before it wrote its marker"
    );
}

/// Check an oversized security report is stopped at the capture limit.
#[test]
fn workflow_caps_security_report_output_and_stops_the_writer() {
    let root_directory = disposable_root("control-info-overflow-");
    let root: &Path = root_directory.path();
    let marker_file: PathBuf = root.join("state/info-overflow-marker");
    let mut scenario: Value = base_scenario();
    scenario["infoOverflow"] = object_value(vec![
        ("bytes", Value::from(OVERFLOW_BYTES)),
        (
            "sleepMilliseconds",
            Value::from(OVERFLOW_SLEEP_MILLISECONDS),
        ),
        (
            "markerFile",
            Value::String(marker_file.to_string_lossy().into_owned()),
        ),
        ("status", Value::from(0)),
    ]);
    write_scenario(root, &scenario);
    let environment: BTreeMap<String, String> = local_environment(root, false);
    let output = run_workflow_binary(root, &environment);
    assert_eq!(
        output.status.code(),
        Some(1),
        "security report overflow refuses"
    );
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        stderr_text,
        format!(
            "NativeVerificationError: podman info produced more than {CAPTURE_LIMIT} bytes on one output stream.\n"
        ),
        "security report overflow sentence"
    );
    assert!(
        !marker_file.exists(),
        "the writer was stopped at the capture limit before it wrote its marker"
    );
}
