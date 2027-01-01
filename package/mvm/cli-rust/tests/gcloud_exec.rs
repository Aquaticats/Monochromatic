//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend gcloud exec <name> -- <command…>`,
//!     over a local Compute Engine stand-in and stand-ins for `ssh` and `gcloud`,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program runs the command in a Google machine without starting Node,
//!     keeps today's output,
//!     status,
//!     words and hand-overs,
//!     and opens the connection with `ssh` as today.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-exec.test.ts: run both programs with one environment and compare their answers.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-ins, signals and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Declare the shared sandbox and stand-ins.
mod gcloud_exec_support;

/// Import the shared helpers.
use gcloud_exec_support::{
    BIN,
    FULL_NAME,
    INSTANCE_ID,
    NAME,
    TestServer,
    ZONE,
    break_command,
    check_both,
    expect_handover,
    fail_ssh,
    instance_value,
    make_sandbox,
    node_on_path,
    ordinary_instance,
    program_command,
    requests_of,
    run_rust,
    run_typescript,
    start_server,
};

/// Import the filesystem call that checks the command's marker files.
use std::fs;
/// Import `ExitStatusExt` to read the signal that ended a program.
use std::os::unix::process::ExitStatusExt as _;
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the standard input/output handles for the signal test.
use std::process::Stdio;
/// Import the thread sleep used by the signal test's waits.
use std::thread;
/// Import the time types that bound the signal test's waits.
use std::time::{
    Duration,
    Instant,
};

/// Wait until one path exists or the deadline passes.
fn wait_for(
    path: &Path,
    what: &str,
) {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && !path.exists() {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(path.exists(), "{what} must exist before the deadline");
}

/// A command's exit status and both streams are forwarded unchanged.
#[test]
fn runs_the_command_and_keeps_its_streams_and_status() {
    let (_rust_sandbox, _ts_sandbox, _server, output) = check_both(
        "a command with both streams",
        &[
            "exec",
            NAME,
            "--",
            "printf 'out-line\\n'; printf 'err-line\\n' >&2; exit 7",
        ],
        vec![ordinary_instance()],
        &[],
    );
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout.as_slice(), b"out-line\n");
    assert_eq!(output.stderr.as_slice(), b"err-line\n");
}

/// Several words reach the guest shell quoted as today.
#[test]
fn quotes_several_words_for_the_guest_shell() {
    let (_rust_sandbox, _ts_sandbox, _server, output) = check_both(
        "several quoted words",
        &["exec", NAME, "--", "printf", "%s", "it's"],
        vec![ordinary_instance()],
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout.as_slice(), b"it's");
}

/// Quotes and line breaks in both outputs arrive byte for byte.
#[test]
fn keeps_words_with_quotes_and_line_breaks_unchanged() {
    let (_rust_sandbox, _ts_sandbox, _server, output) = check_both(
        "words with quotes and line breaks",
        &[
            "exec",
            NAME,
            "--",
            r#"printf 'out "q" and '\''s'\''\nline2\n'; printf 'err "q"\nline3\n' >&2; exit 4"#,
        ],
        vec![ordinary_instance()],
        &[],
    );
    assert_eq!(output.status.code(), Some(4));
    assert_eq!(output.stdout.as_slice(), b"out \"q\" and 's'\nline2\n");
    assert_eq!(output.stderr.as_slice(), b"err \"q\"\nline3\n");
}

/// Output written before the command ends arrives with the rest and its status.
#[test]
fn delivers_output_that_arrived_before_the_command_ended() {
    let (_rust_sandbox, _ts_sandbox, _server, output) = check_both(
        "output before the end",
        &[
            "exec",
            NAME,
            "--",
            "printf 'first\\n'; sleep 0.2; printf 'second\\n'; exit 5",
        ],
        vec![ordinary_instance()],
        &[],
    );
    assert_eq!(output.status.code(), Some(5));
    assert_eq!(output.stdout.as_slice(), b"first\nsecond\n");
}

/// Ctrl-C sent to the started program alone ends both programs by SIGINT,
/// while the guest's command keeps running.
#[test]
fn ends_by_sigint_when_the_started_program_only_is_signalled() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox = make_sandbox("mvm-gcloud-exec-signal-", node.as_path());
    let ts_sandbox = make_sandbox("mvm-gcloud-exec-signal-ts-", node.as_path());
    let command: &str = "printf started > started; while [ ! -e hold-release ]; do sleep 0.05; done; printf done > done";
    let args: [&str; 4] = ["exec", NAME, "--", command];
    let mut rust_child = program_command(
        Path::new(BIN),
        &[],
        args.as_slice(),
        &rust_sandbox,
        &server,
        &[],
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    let mut ts_child = program_command(
        node.as_path(),
        &[
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
                .expect("the checkout's TypeScript program must resolve")
                .to_str()
                .expect("the checkout path must be UTF-8"),
        ],
        args.as_slice(),
        &ts_sandbox,
        &server,
        &[],
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the TypeScript program must start");
    let rust_started: PathBuf = rust_sandbox.state.join("guest").join("started");
    let ts_started: PathBuf = ts_sandbox.state.join("guest").join("started");
    wait_for(
        rust_started.as_path(),
        "the Rust guest command's started file",
    );
    wait_for(
        ts_started.as_path(),
        "the TypeScript guest command's started file",
    );
    let rust_result = unsafe { libc::kill(rust_child.id() as i32, libc::SIGINT) };
    let ts_result = unsafe { libc::kill(ts_child.id() as i32, libc::SIGINT) };
    assert_eq!(rust_result, 0);
    assert_eq!(ts_result, 0);
    let rust_status = rust_child.wait().expect("the Rust program must end");
    let ts_status = ts_child.wait().expect("the TypeScript program must end");
    assert_eq!(rust_status.signal(), Some(libc::SIGINT));
    assert_eq!(ts_status.signal(), Some(libc::SIGINT));
    assert!(!rust_sandbox.state.join("guest").join("done").exists());
    assert!(!ts_sandbox.state.join("guest").join("done").exists());
    fs::write(
        rust_sandbox
            .state
            .join("guest")
            .join("hold-release")
            .as_path(),
        "",
    )
    .expect("the Rust hold release must be writable");
    fs::write(
        ts_sandbox
            .state
            .join("guest")
            .join("hold-release")
            .as_path(),
        "",
    )
    .expect("the TypeScript hold release must be writable");
    wait_for(
        rust_sandbox.state.join("guest").join("done").as_path(),
        "the Rust guest command's done file",
    );
    wait_for(
        ts_sandbox.state.join("guest").join("done").as_path(),
        "the TypeScript guest command's done file",
    );
}

/// A name no machine holds gets today's refusal and starts no ssh.
#[test]
fn answers_a_machine_that_is_gone() {
    let (rust_sandbox, _ts_sandbox, server, output) = check_both(
        "a gone machine",
        &["exec", NAME, "--", "true"],
        Vec::new(),
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        format!(
            "mvm: no Google Cloud machine is named {FULL_NAME} in the selected zones ({ZONE}): list the machines with `mvm --backend gcloud list`\n"
        )
    );
    assert!(!rust_sandbox.state.join("ssh-calls.jsonl").exists());
    assert_eq!(requests_of(&server).len(), 2);
    assert!(requests_of(&server).iter().all(|request| {
        return request.method == "GET" && request.target.contains("/instances");
    }));
}

/// A machine that is off fails with the connection's own words and status.
#[test]
fn answers_a_machine_that_is_off() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![instance_value(
        FULL_NAME,
        ZONE,
        "TERMINATED",
        INSTANCE_ID,
        &[("mvm", "true")],
    )]);
    let rust_sandbox = make_sandbox("mvm-gcloud-exec-off-", node.as_path());
    let ts_sandbox = make_sandbox("mvm-gcloud-exec-off-ts-", node.as_path());
    let failure: &str = "ssh: connect to host compute.111 port 22: Connection refused\n";
    fail_ssh(&rust_sandbox, failure);
    fail_ssh(&ts_sandbox, failure);
    let args: [&str; 4] = ["exec", NAME, "--", "true"];
    let rust_output: std::process::Output = run_rust(args.as_slice(), &rust_sandbox, &server, &[]);
    let ts_output: std::process::Output =
        run_typescript(node.as_path(), args.as_slice(), &ts_sandbox, &server, &[]);
    assert_eq!(
        (
            rust_output.status.code(),
            rust_output.stdout.as_slice(),
            rust_output.stderr.as_slice()
        ),
        (
            ts_output.status.code(),
            ts_output.stdout.as_slice(),
            ts_output.stderr.as_slice()
        ),
        "both programs must answer an off machine alike; rust={:?} ts={:?}",
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(rust_output.status.code(), Some(255));
    assert_eq!(rust_output.stderr.as_slice(), failure.as_bytes());
}

/// A connection that breaks in the middle keeps both outputs and the status.
#[test]
fn answers_a_connection_that_breaks_in_the_middle() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox = make_sandbox("mvm-gcloud-exec-break-", node.as_path());
    let ts_sandbox = make_sandbox("mvm-gcloud-exec-break-ts-", node.as_path());
    break_command(&rust_sandbox, "break-now");
    break_command(&ts_sandbox, "break-now");
    let args: [&str; 4] = ["exec", NAME, "--", "echo break-now"];
    let rust_output: std::process::Output = run_rust(args.as_slice(), &rust_sandbox, &server, &[]);
    let ts_output: std::process::Output =
        run_typescript(node.as_path(), args.as_slice(), &ts_sandbox, &server, &[]);
    assert_eq!(
        (
            rust_output.status.code(),
            rust_output.stdout.as_slice(),
            rust_output.stderr.as_slice()
        ),
        (
            ts_output.status.code(),
            ts_output.stdout.as_slice(),
            ts_output.stderr.as_slice()
        ),
        "both programs must word a broken connection alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(rust_output.status.code(), Some(255));
    assert_eq!(rust_output.stdout.as_slice(), b"partial-out\n");
}

/// `--stdin` is handed over before Google or ssh is asked.
#[test]
fn hands_over_stdin_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a call forwarding standard input",
        &["exec", "--stdin", NAME, "--", "cat"],
        vec![ordinary_instance()],
        &[],
    );
    assert!(requests_of(&server).is_empty());
}

/// An invalid machine name is handed over before Google or ssh is asked.
#[test]
fn hands_over_an_invalid_machine_name_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "an invalid machine name",
        &["exec", "Bad_Name", "--", "true"],
        vec![ordinary_instance()],
        &[],
    );
    assert!(requests_of(&server).is_empty());
}

/// A verbose call is handed over before Google or ssh is asked.
#[test]
fn hands_over_a_verbose_call_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a verbose call",
        &["--verbose", "exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[],
    );
    assert!(requests_of(&server).is_empty());
}

/// A host alias is handed over before Google or ssh is asked.
#[test]
fn hands_over_a_host_call_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a host alias",
        &["--host", "other", "exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[],
    );
    assert!(requests_of(&server).is_empty());
}

/// A malformed ssh command variable is handed over before Google or ssh is asked.
#[test]
fn hands_over_a_malformed_ssh_command_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a malformed ssh command variable",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[("MVM_GCLOUD_SSH_COMMAND", "not json")],
    );
    assert!(requests_of(&server).is_empty());
}

/// A configured stand-in gcloud command belongs to today's program.
#[test]
fn hands_over_a_gcloud_stand_in_command_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a stand-in gcloud command",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[("MVM_GCLOUD_COMMAND", "[\"gcloud\"]")],
    );
    assert!(requests_of(&server).is_empty());
}

/// An auth setting that changes who asks belongs to today's program.
#[test]
fn hands_over_an_auth_setting_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "an auth setting",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[(
            "CLOUDSDK_AUTH_CREDENTIAL_FILE_OVERRIDE",
            "/stand-in/credential",
        )],
    );
    assert!(requests_of(&server).is_empty());
}

/// Another logger level is handed over before any request.
#[test]
fn hands_over_another_logger_setting_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "another logger setting",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[("MONOCHROMATIC_VERBOSE", "true")],
    );
    assert!(requests_of(&server).is_empty());
}

/// A malformed connection idle value is handed over before any request.
#[test]
fn hands_over_a_malformed_connection_idle_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a malformed connection idle value",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[("MVM_GCLOUD_CONNECTION_IDLE_SECONDS", "not a number")],
    );
    assert!(requests_of(&server).is_empty());
}

/// A malformed network route is handed over before any request.
#[test]
fn hands_over_a_malformed_network_route_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a malformed network route",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[("MVM_GCLOUD_NETWORK", "not-a-route")],
    );
    assert!(requests_of(&server).is_empty());
}

/// A runtime folder that cannot hold sockets hands the call over.
#[test]
fn hands_over_an_unusable_runtime_folder_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "an unusable runtime folder",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[("XDG_RUNTIME_DIR", "")],
    );
    assert!(requests_of(&server).is_empty());
}

/// A call with no command word is handed over before Google is asked.
#[test]
fn hands_over_an_exec_with_no_command_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "a call with no command",
        &["exec", NAME, "--"],
        vec![ordinary_instance()],
        &[],
    );
    assert!(requests_of(&server).is_empty());
}

/// A machine a run-commit made is handed over before ssh is asked.
#[test]
fn hands_over_a_run_commit_machine_before_ssh() {
    let (_sandbox, _server, _output) = expect_handover(
        "a run-commit machine",
        &["exec", NAME, "--", "true"],
        vec![instance_value(
            FULL_NAME,
            ZONE,
            "RUNNING",
            INSTANCE_ID,
            &[("mvm", "true"), ("mvm-run-commit", "run-1")],
        )],
        &[],
    );
}

/// A machine whose record names no instance number is handed over before ssh is asked.
#[test]
fn hands_over_a_machine_without_connection_facts_before_ssh() {
    let (_sandbox, _server, _output) = expect_handover(
        "a machine without an instance number",
        &["exec", NAME, "--", "true"],
        vec![instance_value(
            FULL_NAME,
            ZONE,
            "RUNNING",
            "",
            &[("mvm", "true")],
        )],
        &[],
    );
}

/// Two machines of the name are refused in today's words and start no ssh.
#[test]
fn refuses_two_machines_of_one_name_and_starts_no_ssh() {
    let other_zone: &str = "us-east1-b";
    let instances: Vec<serde_json::Value> = vec![
        ordinary_instance(),
        instance_value(FULL_NAME, other_zone, "RUNNING", "222", &[("mvm", "true")]),
    ];
    let (rust_sandbox, _ts_sandbox, _server, output) = check_both(
        "two machines of one name",
        &["exec", NAME, "--", "true"],
        instances,
        &[("MVM_GCLOUD_ZONES", "us-central1-a,us-east1-b")],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice())
            .contains("more than one Google Cloud machine is named")
    );
    assert!(!rust_sandbox.state.join("ssh-calls.jsonl").exists());
}
