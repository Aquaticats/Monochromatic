//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend gcloud exec <name> -- <command…>`,
//!     over a local Compute Engine stand-in and stand-ins for `ssh` and `gcloud`,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers the command over a kept connection that already stands,
//!     and hands every other call whole to today's program before asking Google or starting `ssh`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-exec.test.ts: run both programs with one environment and compare their answers.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-ins, signals and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Import the shared helpers of this job.
mod the_checkout_program_path;
/// Import the shared helpers this file uses.
use the_checkout_program_path::cli_path_text;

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
    Sandbox,
    TRAP_NODE_STATUS,
    TestServer,
    ZONE,
    break_command,
    check_both,
    clear_requests,
    expect_handover,
    gcloud_calls,
    guest_commands,
    instance_value,
    make_sandbox,
    node_arguments,
    node_on_path,
    open_kept_connection,
    ordinary_instance,
    program_command,
    requests_of,
    reset_logs,
    run_rust,
    run_typescript,
    set_instances,
    ssh_calls,
    stale_socket,
    start_server,
    use_passthrough_node,
    without_message_file,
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
use std::process::{
    Output,
    Stdio,
};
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

/// A kept connection carries the command with the very words today's program builds,
/// starting no other program and asking Google nothing.
#[test]
fn a_kept_connection_carries_the_command_and_starts_no_other_program() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-kept-", node.as_path());
    open_kept_connection(&sandbox, &server, node.as_path());
    let args: [&str; 4] = ["exec", NAME, "--", "printf 'kept\\n'; exit 3"];
    let rust_output: Output = run_rust(args.as_slice(), &sandbox, &server, &[]);
    assert_eq!(rust_output.status.code(), Some(3));
    assert_eq!(rust_output.stdout.as_slice(), b"kept\n");
    assert_eq!(rust_output.stderr.as_slice(), b"");
    let rust_calls: Vec<Vec<String>> = ssh_calls(&sandbox);
    assert_eq!(
        rust_calls.len(),
        2,
        "the probe and the command are the two ssh calls over the kept connection"
    );
    assert!(gcloud_calls(&sandbox).is_empty());
    assert!(requests_of(&server).is_empty());
    let probe: Vec<String> = without_message_file(rust_calls[0].as_slice());
    assert_eq!(probe[0..2], ["-F", "/dev/null"]);
    assert!(probe[3].starts_with("ControlPath=") && probe[3] != "ControlPath=none");
    assert_eq!(
        probe[4..12],
        [
            "-o",
            "ControlMaster=no",
            "-o",
            "ProxyCommand=false",
            "-o",
            "LogLevel=DEBUG1",
            "-o",
            "BatchMode=yes",
        ]
    );
    assert_eq!(
        probe[12..],
        ["-T", "mvm-kept", "--", "true"],
        "the first call is the probe over the kept socket"
    );
    let carried: Vec<String> = without_message_file(rust_calls[1].as_slice());
    assert_eq!(
        carried[12..],
        [
            "-T",
            "mvm-kept",
            "--",
            "f=/usr/local/lib/mvm-start-where-the-run-works; [ -x \"$f\" ] && exec \"$f\" 'printf '\\''kept\\n'\\''; exit 3'; printf 'kept\\n'; exit 3",
        ],
        "the second call carries the command over the kept socket"
    );
    let rust_ran: Vec<String> = guest_commands(&sandbox);
    reset_logs(&sandbox);
    clear_requests(&server);
    let ts_output: Output = run_typescript(node.as_path(), args.as_slice(), &sandbox, &server, &[]);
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
        "both programs must answer over the kept connection alike"
    );
    let ts_calls: Vec<Vec<String>> = ssh_calls(&sandbox);
    assert_eq!(ts_calls.len(), rust_calls.len());
    for (index, call) in rust_calls.iter().enumerate() {
        assert_eq!(
            without_message_file(call.as_slice()),
            without_message_file(ts_calls[index].as_slice()),
            "ssh call {index} must carry today's words, including the socket's path"
        );
    }
    assert_eq!(guest_commands(&sandbox), rust_ran);
    assert_eq!(
        rust_ran,
        vec![
            String::from("true"),
            String::from(
                "f=/usr/local/lib/mvm-start-where-the-run-works; [ -x \"$f\" ] && exec \"$f\" 'printf '\\''kept\\n'\\''; exit 3'; printf 'kept\\n'; exit 3",
            ),
        ]
    );
    assert!(gcloud_calls(&sandbox).is_empty());
    assert!(requests_of(&server).is_empty());
}

/// Ctrl-C sent to the started program alone ends both programs by SIGINT,
/// while the guest's command keeps running.
#[test]
fn ends_by_sigint_when_the_started_program_only_is_signalled() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox = make_sandbox("mvm-gcloud-exec-signal-", node.as_path());
    let ts_sandbox = make_sandbox("mvm-gcloud-exec-signal-ts-", node.as_path());
    open_kept_connection(&rust_sandbox, &server, node.as_path());
    open_kept_connection(&ts_sandbox, &server, node.as_path());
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
        &[cli_path_text().as_str()],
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

/// A connection that breaks in the middle keeps both outputs and the status,
/// and the Rust program answers that over the kept connection rather than handing over.
#[test]
fn answers_a_connection_that_breaks_in_the_middle() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox = make_sandbox("mvm-gcloud-exec-break-", node.as_path());
    let ts_sandbox = make_sandbox("mvm-gcloud-exec-break-ts-", node.as_path());
    open_kept_connection(&rust_sandbox, &server, node.as_path());
    open_kept_connection(&ts_sandbox, &server, node.as_path());
    break_command(&rust_sandbox, "break-now");
    break_command(&ts_sandbox, "break-now");
    let args: [&str; 4] = ["exec", NAME, "--", "echo break-now"];
    let rust_output: Output = run_rust(args.as_slice(), &rust_sandbox, &server, &[]);
    let ts_output: Output =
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
    assert_eq!(
        rust_output.stderr.as_slice(),
        b"partial-err\n\nConnection reset by peer"
    );
    assert_eq!(ssh_calls(&rust_sandbox).len(), 2);
    assert!(gcloud_calls(&rust_sandbox).is_empty());
    assert!(requests_of(&server).is_empty());
}

/// With no kept connection standing,
/// the whole call goes to today's program
/// before Google is asked or any program starts.
#[test]
fn hands_over_when_no_kept_connection_stands() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-handover-", node.as_path());
    let args: [&str; 4] = ["exec", NAME, "--", "true"];
    let output: Output =
        program_command(Path::new(BIN), &[], args.as_slice(), &sandbox, &server, &[])
            .output()
            .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand the whole call over; stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(sandbox.node_marker.exists());
    assert_eq!(
        node_arguments(&sandbox),
        {
            let mut expected: Vec<String> = vec![cli_path_text()];
            expected.extend([
                "--backend".to_owned(),
                "gcloud".to_owned(),
                "exec".to_owned(),
                NAME.to_owned(),
                "--".to_owned(),
                "true".to_owned(),
            ]);
            expected
        },
        "the whole call reaches the TypeScript program unchanged"
    );
    assert!(ssh_calls(&sandbox).is_empty());
    assert!(gcloud_calls(&sandbox).is_empty());
    assert!(requests_of(&server).is_empty());
}

/// A name no machine holds is handed over whole before Google is asked.
#[test]
fn hands_over_a_machine_that_is_gone() {
    let (_sandbox, server, _output) = expect_handover(
        "a gone machine",
        &["exec", NAME, "--", "true"],
        Vec::new(),
        &[],
    );
    assert!(requests_of(&server).is_empty());
}

/// A machine that is off is handed over whole before Google or ssh is asked.
#[test]
fn hands_over_a_machine_that_is_off() {
    let (_sandbox, server, _output) = expect_handover(
        "an off machine",
        &["exec", NAME, "--", "true"],
        vec![instance_value(
            FULL_NAME,
            ZONE,
            "TERMINATED",
            INSTANCE_ID,
            &[("mvm", "true")],
        )],
        &[],
    );
    assert!(requests_of(&server).is_empty());
}

/// Two machines of one name are handed over whole before Google is asked.
#[test]
fn hands_over_two_machines_of_one_name() {
    let other_zone: &str = "us-east1-b";
    let instances: Vec<serde_json::Value> = vec![
        ordinary_instance(),
        instance_value(FULL_NAME, other_zone, "RUNNING", "222", &[("mvm", "true")]),
    ];
    let (_sandbox, _server, _output) = expect_handover(
        "two machines of one name",
        &["exec", NAME, "--", "true"],
        instances,
        &[("MVM_GCLOUD_ZONES", "us-central1-a,us-east1-b")],
    );
}

/// A machine made anew under the same name:
/// the dead kept connection stops the Rust program without asking Google,
/// and today's program replaces the connection and answers.
#[test]
fn a_machine_made_anew_under_the_same_name() {
    let node: PathBuf = node_on_path();
    let args: [&str; 4] = ["exec", NAME, "--", "printf 'anew\\n'"];
    let newer: Vec<serde_json::Value> = vec![instance_value(
        FULL_NAME,
        ZONE,
        "RUNNING",
        "222",
        &[("mvm", "true")],
    )];
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-anew-", node.as_path());
    let ts_sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-anew-ts-", node.as_path());
    open_kept_connection(&rust_sandbox, &server, node.as_path());
    open_kept_connection(&ts_sandbox, &server, node.as_path());
    set_instances(&server, newer);
    stale_socket(&rust_sandbox);
    stale_socket(&ts_sandbox);
    reset_logs(&rust_sandbox);
    reset_logs(&ts_sandbox);
    clear_requests(&server);
    let ts_output: Output =
        run_typescript(node.as_path(), args.as_slice(), &ts_sandbox, &server, &[]);
    let ts_request_log = requests_of(&server);
    assert!(ts_request_log.iter().all(|request| {
        return request.method == "GET" && request.target.contains("/instances");
    }));
    let ts_requests: usize = ts_request_log.len();
    let ts_ssh: usize = ssh_calls(&ts_sandbox).len();
    assert_eq!(
        (
            ts_output.status.code(),
            ts_output.stdout.as_slice(),
            ts_output.stderr.as_slice()
        ),
        (Some(0), b"anew\n".as_slice(), b"".as_slice()),
        "today's program must replace the connection and answer"
    );
    clear_requests(&server);
    reset_logs(&rust_sandbox);
    clear_requests(&server);
    let trap_output: Output = program_command(
        Path::new(BIN),
        &[],
        args.as_slice(),
        &rust_sandbox,
        &server,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(
        trap_output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand the whole call over when the connection no longer answers"
    );
    assert!(rust_sandbox.node_marker.exists());
    let probe_calls: Vec<Vec<String>> = ssh_calls(&rust_sandbox);
    assert_eq!(
        probe_calls.len(),
        1,
        "the Rust program only probes the dead socket"
    );
    let rust_probe: Vec<String> = without_message_file(probe_calls[0].as_slice());
    assert_eq!(rust_probe[12..], ["-T", "mvm-kept", "--", "true"]);
    assert!(gcloud_calls(&rust_sandbox).is_empty());
    assert!(requests_of(&server).is_empty());
    reset_logs(&rust_sandbox);
    clear_requests(&server);
    use_passthrough_node(&rust_sandbox, node.as_path());
    let rust_output: Output = program_command(
        Path::new(BIN),
        &[],
        args.as_slice(),
        &rust_sandbox,
        &server,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    let rust_requests: usize = requests_of(&server).len();
    let rust_ssh: usize = ssh_calls(&rust_sandbox).len();
    assert!(
        rust_sandbox.node_marker.exists(),
        "the whole call went to Node"
    );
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
        "the handed-over call must answer as today's program does"
    );
    assert_eq!(
        rust_requests, ts_requests,
        "both programs must ask Google the same number of times"
    );
    assert_eq!(
        rust_ssh,
        ts_ssh + 1,
        "the Rust program adds only its one probe before handing the call over"
    );
    assert_eq!(guest_commands(&rust_sandbox), guest_commands(&ts_sandbox));
    assert!(gcloud_calls(&rust_sandbox).is_empty());
}

/// Two commands at once each travel the kept connection and keep their output apart.
#[test]
fn two_commands_at_once_travel_the_kept_connection() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-concurrent-", node.as_path());
    let ts_sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-concurrent-ts-", node.as_path());
    open_kept_connection(&rust_sandbox, &server, node.as_path());
    open_kept_connection(&ts_sandbox, &server, node.as_path());
    let first: [&str; 4] = ["exec", NAME, "--", "sleep 0.2; printf 'first\\n'"];
    let second: [&str; 4] = ["exec", NAME, "--", "printf 'second\\n'"];
    let cli: String = cli_path_text();
    let spawn_pair = |program: &Path, words: &[&str], sandbox: &Sandbox| {
        let first_child = program_command(program, words, first.as_slice(), sandbox, &server, &[])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the first program must start");
        let second_child =
            program_command(program, words, second.as_slice(), sandbox, &server, &[])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("the second program must start");
        let first_output: Output = first_child
            .wait_with_output()
            .expect("the first program must end");
        let second_output: Output = second_child
            .wait_with_output()
            .expect("the second program must end");
        return (first_output, second_output);
    };
    let (rust_first, rust_second) = spawn_pair(Path::new(BIN), &[], &rust_sandbox);
    let (ts_first, ts_second) = spawn_pair(node.as_path(), &[cli.as_str()], &ts_sandbox);
    assert!(!rust_sandbox.node_marker.exists());
    assert_eq!(
        (
            rust_first.status.code(),
            rust_first.stdout.as_slice(),
            rust_first.stderr.as_slice()
        ),
        (Some(0), b"first\n".as_slice(), b"".as_slice())
    );
    assert_eq!(
        (
            rust_second.status.code(),
            rust_second.stdout.as_slice(),
            rust_second.stderr.as_slice()
        ),
        (Some(0), b"second\n".as_slice(), b"".as_slice())
    );
    assert_eq!(
        (
            rust_first.status.code(),
            rust_first.stdout.as_slice(),
            rust_first.stderr.as_slice()
        ),
        (
            ts_first.status.code(),
            ts_first.stdout.as_slice(),
            ts_first.stderr.as_slice()
        )
    );
    assert_eq!(
        (
            rust_second.status.code(),
            rust_second.stdout.as_slice(),
            rust_second.stderr.as_slice()
        ),
        (
            ts_second.status.code(),
            ts_second.stdout.as_slice(),
            ts_second.stderr.as_slice()
        )
    );
    assert_eq!(ssh_calls(&rust_sandbox).len(), 4);
    assert_eq!(ssh_calls(&ts_sandbox).len(), 4);
    assert!(gcloud_calls(&rust_sandbox).is_empty());
    assert!(requests_of(&server).is_empty());
    let mut rust_ran: Vec<String> = guest_commands(&rust_sandbox);
    let mut ts_ran: Vec<String> = guest_commands(&ts_sandbox);
    rust_ran.sort();
    ts_ran.sort();
    assert_eq!(rust_ran, ts_ran);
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

/// The removed Cloud NAT route is handed over before any request,
/// so today's
/// program tells the caller that the route is gone.
#[test]
fn hands_over_the_removed_cloud_nat_route_before_any_request() {
    let (_sandbox, server, _output) = expect_handover(
        "the removed Cloud NAT route",
        &["exec", NAME, "--", "true"],
        vec![ordinary_instance()],
        &[("MVM_GCLOUD_NETWORK", "iap-nat")],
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

/// With no kept connection standing,
/// a machine a run-commit made is handed over whole.
#[test]
fn hands_over_a_run_commit_machine_before_ssh() {
    let (_sandbox, server, _output) = expect_handover(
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
    assert!(requests_of(&server).is_empty());
}

/// With no kept connection standing,
/// a machine whose record names no instance number is handed over whole.
#[test]
fn hands_over_a_machine_without_connection_facts_before_ssh() {
    let (_sandbox, server, _output) = expect_handover(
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
    assert!(requests_of(&server).is_empty());
}
