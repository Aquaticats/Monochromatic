//! What:
//!     Two creates at once and every hand-over form.
//! Why:
//!     One create wins the name race and every other create form hands over before Podman is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman-create.test.ts: race and hand-over cases.
//! ```

/// Import the filesystem calls that write the prestate and sweep records.
/// What:
///     `std::fs` reads and writes files and folders.
///     Its sibling `std::path` names them.
/// Why:
///     The hand-over cases write a lock file and a waiting sweep line.
use std::fs;
/// Import the path names the cases use.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The cases name the built binary,
///     Node and the checkout path.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process and output types.
/// What:
///     `Child` is a running process and `Output` what a finished child wrote.
///     Their sibling `Command` is the builder before start.
/// Why:
///     The race case starts two creates at once and reads both answers.
use std::process::{
    Child,
    Output,
    Stdio,
};

/// Import the sandbox,
/// log and comparison helpers.
/// What:
///     `BIN` is the built binary,
///     `TRAP_NODE_STATUS` the trap script's exit status,
///     and the rest build one case's folders and read its calls and records.
///     Their siblings are the signal helpers in `signals`.
/// Why:
///     Each case runs both programs over matching worlds or expects a hand-over.
use crate::support::{
    BIN,
    Sandbox,
    TRAP_NODE_STATUS,
    calls_of,
    cli_path,
    container_count,
    expect_handover,
    make_sandbox,
    node_on_path,
    program_command,
    records_snapshot,
};

/// Two creates of one name at once give one success and one taken-name failure in both programs.
#[test]
fn two_creates_of_one_name_at_once() {
    let node: PathBuf = node_on_path();
    let cli_text: String = cli_path()
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-create-race-", "concurrent");
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-create-race-ts-", "concurrent");
    let run_pair = |program: &Path, words: &[&str], sandbox: &Sandbox| -> Vec<Output> {
        let first: Child = program_command(
            program,
            words,
            &["create", "pc-test"],
            sandbox,
            "concurrent",
            &[],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the first create must start");
        let second: Child = program_command(
            program,
            words,
            &["create", "pc-test"],
            sandbox,
            "concurrent",
            &[],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the second create must start");
        let first_output: Output = first.wait_with_output().expect("first must finish");
        let second_output: Output = second.wait_with_output().expect("second must finish");
        return vec![first_output, second_output];
    };
    let rust_outputs: Vec<Output> = run_pair(Path::new(BIN), &[], &rust_sandbox);
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust creates must not hand over"
    );
    let ts_outputs: Vec<Output> = run_pair(node.as_path(), &[cli_text.as_str()], &ts_sandbox);
    let mut rust_codes: Vec<Option<i32>> = rust_outputs
        .iter()
        .map(|o| return o.status.code())
        .collect();
    let mut ts_codes: Vec<Option<i32>> =
        ts_outputs.iter().map(|o| return o.status.code()).collect();
    rust_codes.sort();
    ts_codes.sort();
    assert_eq!(
        rust_codes, ts_codes,
        "the two creates must give the same statuses"
    );
    let mut rust_errs: Vec<String> = rust_outputs
        .iter()
        .map(|o| return String::from_utf8_lossy(o.stderr.as_slice()).into_owned())
        .collect();
    let mut ts_errs: Vec<String> = ts_outputs
        .iter()
        .map(|o| return String::from_utf8_lossy(o.stderr.as_slice()).into_owned())
        .collect();
    rust_errs.sort();
    ts_errs.sort();
    assert_eq!(
        rust_errs, ts_errs,
        "the two creates must print the same errors"
    );
    let mut rust_calls: Vec<String> = calls_of(rust_sandbox.state.as_path())
        .into_iter()
        .map(|call| return serde_json::to_string(&call).expect("a call must encode"))
        .collect();
    let mut ts_calls: Vec<String> = calls_of(ts_sandbox.state.as_path())
        .into_iter()
        .map(|call| return serde_json::to_string(&call).expect("a call must encode"))
        .collect();
    rust_calls.sort();
    ts_calls.sort();
    assert_eq!(
        rust_calls, ts_calls,
        "the two creates must make the same calls"
    );
    assert_eq!(container_count(rust_sandbox.state.as_path()), 1);
    assert_eq!(container_count(ts_sandbox.state.as_path()), 1);
    assert!(records_snapshot(rust_sandbox.records.as_path()).is_empty());
}

/// Every other create form is handed over to Node before Podman is asked anything.
#[test]
fn hands_over_every_other_form_before_podman() {
    let cases: [(&str, Vec<&str>); 13] = [
        (
            "image fedora",
            vec!["create", "pc-test", "--image", "fedora"],
        ),
        (
            "image cachyos",
            vec!["create", "pc-test", "--image", "cachyos"],
        ),
        ("from", vec!["create", "pc-test", "--from", "src"]),
        (
            "server type",
            vec!["create", "pc-test", "--server-type", "c3"],
        ),
        (
            "delete after",
            vec!["create", "pc-test", "--delete-after", "30m"],
        ),
        (
            "end with process",
            vec!["create", "pc-test", "--end-with-process", "1"],
        ),
        ("location", vec!["create", "pc-test", "--location", "x"]),
        ("needs vm", vec!["create", "pc-test", "--needs-vm", "kvm"]),
        (
            "network none",
            vec!["create", "pc-test", "--network", "none"],
        ),
        (
            "quota wait",
            vec!["create", "pc-test", "--quota-wait-seconds", "0"],
        ),
        ("rental", vec!["create", "pc-test", "--rental", "spot"]),
        ("screen", vec!["create", "pc-test", "--screen", "on"]),
        ("disk", vec!["create", "pc-test", "--disk-gib", "10"]),
    ];
    for (name, args) in cases {
        expect_handover(name, args.as_slice(), &[]);
    }
    expect_handover("verbose", &["--verbose", "create", "pc-test"], &[]);
    expect_handover("host", &["--host", "h", "create", "pc-test"], &[]);
    expect_handover(
        "malformed podman command",
        &["create", "pc-test"],
        &[("MVM_PODMAN_COMMAND", "not-json")],
    );
}

/// A lock above the working folder and a waiting sweep line hand the call over before Podman.
#[test]
fn hands_over_a_lock_or_a_waiting_sweep_line() {
    let sandbox: Sandbox = make_sandbox("mvm-podman-create-lock-", "ok");
    fs::write(sandbox.nolock.join("chromapm.lock.json").as_path(), "{}")
        .expect("the lock file must be writable");
    let lock_root: String = sandbox
        .nolock
        .to_str()
        .expect("the lock root path must be UTF-8")
        .to_owned();
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["create", "pc-test"],
        &sandbox,
        "ok",
        &[("MVM_DEV_TOOLS_LOCK_ROOT", lock_root.as_str())],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(
        sandbox.node_marker.exists(),
        "a lock must hand over to Node"
    );
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "a lock must hand over before Podman"
    );
    let sweep_sandbox: Sandbox = make_sandbox("mvm-podman-create-sweep-", "ok");
    fs::create_dir_all(sweep_sandbox.records.join("run-sweep-messages").as_path())
        .expect("the sweep message folder must be creatable");
    fs::write(
        sweep_sandbox
            .records
            .join("run-sweep-messages")
            .join("podman.x.txt")
            .as_path(),
        "line\n",
    )
    .expect("the sweep message must be writable");
    let sweep_output: Output = program_command(
        Path::new(BIN),
        &[],
        &["create", "pc-test"],
        &sweep_sandbox,
        "ok",
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(sweep_output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(
        sweep_sandbox.node_marker.exists(),
        "a sweep line must hand over"
    );
    assert!(
        !sweep_sandbox.state.join("calls.jsonl").exists(),
        "a sweep line must hand over before Podman"
    );
}
