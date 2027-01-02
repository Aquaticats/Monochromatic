//! What:
//!     The files left beside a kept connection when Ctrl-C ends `mvm --backend gcloud exec`,
//!     compared between the built Rust program and today's TypeScript program.
//! Why:
//!     An interrupted call must leave only the connection's socket behind,
//!     as today's program does,
//!     and nothing else in the runtime folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-exec-interrupted.test.ts: interrupt both programs and compare the runtime folder entries.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-ins, signals and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Declare the shared sandbox and stand-ins;
/// this binary uses only the subset the interrupted call needs.
#[allow(dead_code)]
mod gcloud_exec_support;

/// Import the shared helpers.
use gcloud_exec_support::{
    BIN,
    NAME,
    Sandbox,
    TestServer,
    make_sandbox,
    node_on_path,
    open_kept_connection,
    ordinary_instance,
    program_command,
    start_server,
};
/// Import the filesystem calls that read the runtime folder and wait for the guest.
use std::fs;
/// Import `ExitStatusExt` to read the signal that ended each program.
use std::os::unix::process::ExitStatusExt as _;
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child handle and standard-stream kinds the interrupted call needs.
use std::process::{
    Child,
    Output,
    Stdio,
};
/// Import the thread sleep used by the waits.
use std::thread;
/// Import the time types that bound the waits.
use std::time::{
    Duration,
    Instant,
};

/// The command the guest runs while the call is interrupted.
const GUEST_COMMAND: &str = "sleep 1; printf done > done";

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

/// The checkout's TypeScript program path as text.
fn cli_path_text() -> String {
    return fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
        .expect("the checkout's TypeScript program must resolve")
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
}

/// The names in one case's kept-connection folder,
/// sorted.
fn folder_entries(sandbox: &Sandbox) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(sandbox.runtime.join("mvm-gcloud-ssh"))
        .expect("the kept connection folder must exist")
        .filter_map(|entry| return entry.ok())
        .map(|entry| return entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    return names;
}

/// Start one program over the kept connection and end it with SIGINT once the guest's command runs.
fn interrupt_the_call(
    program: &Path,
    words: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
) -> Output {
    fs::remove_file(sandbox.state.join("guest-ran.jsonl").as_path()).ok();
    fs::remove_dir_all(sandbox.state.join("guest").as_path()).ok();
    let args: [&str; 4] = ["exec", NAME, "--", GUEST_COMMAND];
    let child: Child = program_command(program, words, args.as_slice(), sandbox, server, &[])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the program under test must start");
    let guest_record: PathBuf = sandbox.state.join("guest-ran.jsonl");
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let ran: String = fs::read_to_string(guest_record.as_path()).unwrap_or_default();
        if ran.contains("done") {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let result = unsafe { libc::kill(child.id() as i32, libc::SIGINT) };
    assert_eq!(result, 0, "SIGINT must reach the started program");
    let output: Output = child.wait_with_output().expect("the program must end");
    wait_for(
        sandbox.state.join("guest").join("done").as_path(),
        "the guest command's end after the interrupt",
    );
    return output;
}

/// Ctrl-C ends both programs by SIGINT and both leave the same one socket behind.
#[test]
fn an_interrupted_call_leaves_no_message_file_beside_the_connection() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-interrupted-", node.as_path());
    open_kept_connection(&sandbox, &server, node.as_path());
    let cli: String = cli_path_text();
    let ts_output: Output = interrupt_the_call(node.as_path(), &[cli.as_str()], &sandbox, &server);
    let ts_entries: Vec<String> = folder_entries(&sandbox);
    let rust_output: Output = interrupt_the_call(Path::new(BIN), &[], &sandbox, &server);
    let rust_entries: Vec<String> = folder_entries(&sandbox);
    assert_eq!(rust_output.status.signal(), Some(libc::SIGINT));
    assert_eq!(ts_output.status.signal(), Some(libc::SIGINT));
    assert_eq!(
        rust_entries, ts_entries,
        "an interrupted call must leave the same entries in both programs' runtime folder"
    );
    assert!(
        rust_entries
            .iter()
            .all(|name| return !name.starts_with("log-")),
        "an interrupted call must leave no ssh message file: {rust_entries:?}"
    );
    assert_eq!(
        rust_entries.len(),
        1,
        "only the connection socket must stand"
    );
}
