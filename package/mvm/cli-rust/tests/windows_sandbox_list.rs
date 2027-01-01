//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend windows-sandbox list`,
//!     over the TypeScript tests' SSH stand-in and made-up host state,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers Windows Sandbox's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before a host is asked when a case is not its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // windows-sandbox-list.test.ts: write a stand-in host world and run both programs with one environment.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and its files.
use std::fs;
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and stream handles that start each program.
use std::process::{
    Command,
    Output,
};
/// Import the clock that bounds a hanging listing.
use std::time::Instant;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
const TRAP_NODE_STATUS: i32 = 23;

/// The made-up SSH alias every sandbox uses.
const HOST_ALIAS: &str = "made-up-host";

/// One case's disposable host world,
/// its home,
/// the trap `node` and the stand-in command.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node`.
    bin: PathBuf,
    /// The stand-in's state folder.
    state: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The hosts file naming the made-up host.
    hosts: PathBuf,
    /// The made-up host's root folder on this disk.
    host_root: PathBuf,
    /// The runtime folder the sockets stand in.
    runtime: PathBuf,
    /// The runtime folder kept alive while the case runs.
    _runtime: TempDir,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_HOST_SSH_COMMAND` JSON array naming the stand-in command.
    ssh_command: String,
}

/// Find Node on this test process's `PATH`.
fn node_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

/// Build one sandbox with a trap `node` and a made-up hosts file.
fn make_sandbox(
    prefix: &str,
    node: &Path,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("ws-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf 'node-started\\n'\nexit {TRAP_NODE_STATUS}\n",
            node_marker.display(),
            node_args.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    let hosts_text: String = format!(
        "{{\n  // made-up comment\n  \"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"windows-sandbox\"]}}}}\n}}\n"
    );
    fs::write(hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    let encoded: String =
        serde_json::to_string(&words).expect("the stand-in command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        hosts,
        host_root,
        runtime,
        _runtime: runtime_dir,
        node_marker,
        node_args,
        ssh_command: encoded,
    };
}

/// Write one note file into a sandbox's host root.
fn write_note(
    sandbox: &Sandbox,
    backend: &str,
    attempt: &str,
    name: &str,
    computer: &str,
    state: &str,
    machine_id: Option<&str>,
) -> String {
    let folder: String = format!("{}/{}", sandbox.host_root.display(), attempt);
    let notes_folder: PathBuf = sandbox.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(attempt));
    object.insert("backend".to_owned(), Value::from(backend));
    object.insert("computer".to_owned(), Value::from(computer));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder.as_str()));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("state".to_owned(), Value::from(state));
    if let Some(id) = machine_id {
        object.insert("machineId".to_owned(), Value::from(id));
    }
    let path: PathBuf = notes_folder.join(format!("{attempt}.json"));
    let text: String = Value::Object(object).to_string();
    fs::write(path.as_path(), format!("{text}\n")).expect("the note file must be writable");
    return folder;
}

/// Write the open sandbox identifiers the stand-in host answers with.
fn write_open_sandboxes(
    sandbox: &Sandbox,
    ids: &[&str],
) {
    let alias_folder: PathBuf = sandbox.state.join(HOST_ALIAS);
    fs::create_dir_all(alias_folder.as_path()).expect("the alias folder must be creatable");
    let value = Value::Array(
        ids.iter()
            .map(|id| return Value::from(*id))
            .collect::<Vec<Value>>(),
    );
    fs::write(
        alias_folder.join("sandboxes.json").as_path(),
        value.to_string(),
    )
    .expect("the sandbox list must be writable");
}

/// Write the sandbox identity file an unfinished create leaves in its folder.
fn write_sandbox_id_file(
    folder: &str,
    sandbox_id: &str,
) {
    let path: PathBuf = Path::new(folder).join("sandbox-id");
    fs::create_dir_all(Path::new(folder)).expect("the attempt folder must be creatable");
    fs::write(path.as_path(), sandbox_id).expect("the sandbox identity file must be writable");
}

/// Write the stand-in host's world file with an optional mode.
fn write_world(
    sandbox: &Sandbox,
    mode: &str,
) {
    let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
    let mut object = serde_json::Map::new();
    object.insert("mode".to_owned(), Value::from(mode));
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the host world file must be writable");
}

/// Build the command that runs one of the two programs.
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "windows-sandbox"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.runtime.as_os_str());
    command.env("MVM_FAKE_HOST_ALIAS", HOST_ALIAS);
    command.env("MVM_FAKE_SSH_DIR", sandbox.state.as_os_str());
    command.env("MVM_HOST_ROOT_FOLDER", sandbox.host_root.as_os_str());
    command.env("MVM_HOSTS_FILE", sandbox.hosts.as_os_str());
    command.env("MVM_HOST_SSH_COMMAND", sandbox.ssh_command.as_str());
    command.env("MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
    command.env("MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
    command.env("MVM_HOST_CONNECTION_PROBE_MS", "500");
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

/// Run the Rust program over one sandbox and assert it started no Node.
fn run_rust(
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Output {
    let output: Output = program_command(Path::new(BIN), &[], args, sandbox, extra_env)
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {args:?} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    return output;
}

/// Run today's TypeScript program over one sandbox.
fn run_typescript(
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Output {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    return program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        sandbox,
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
}

/// Compare both programs over two identical fresh sandboxes.
fn check_both<F: Fn(&Sandbox)>(
    name: &str,
    prefix: &str,
    args: &[&str],
    setup: F,
    extra_env: &[(&str, &str)],
) -> (Output, Sandbox, Output, Sandbox) {
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&rust_sandbox);
    let rust_output: Output = run_rust(args, &rust_sandbox, extra_env);
    let ts_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&ts_sandbox);
    let ts_output: Output = run_typescript(args, &ts_sandbox, extra_env);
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
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    return (rust_output, rust_sandbox, ts_output, ts_sandbox);
}

/// No notes print today's empty-listing line and exit zero.
#[test]
fn answers_no_machine() {
    let setup = |_sandbox: &Sandbox| {};
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "no machine",
        "mvm-windows-sandbox-list-empty-",
        &["list"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        "no VMs found\n"
    );
}

/// A ready note whose sandbox the host lists open prints today's row with running,
/// provider,
/// region and owner.
#[test]
fn answers_a_note_and_its_state() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            "windows-sandbox",
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("sb-1"),
        );
        write_open_sandboxes(sandbox, &["sb-1"]);
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "one running sandbox",
        "mvm-windows-sandbox-list-running-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-01"));
    assert!(stdout.contains("running"));
    assert!(stdout.contains("windows-sandbox"));
    assert!(stdout.contains("made by computer-one"));
    assert!(stdout.contains("in made-up-host"));
}

/// A open sandbox no note of ours names is never shown as ours.
#[test]
fn never_shows_a_sandbox_that_is_not_ours() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            "windows-sandbox",
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("sb-1"),
        );
        write_open_sandboxes(sandbox, &["sb-1", "stranger-1"]);
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "a sandbox of another maker",
        "mvm-windows-sandbox-list-stranger-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-01"));
    assert!(!stdout.contains("stranger-1"));
}

/// `--prefix` shows one round's machines and counts the rest,
/// and `ls` is the same listing.
#[test]
fn answers_prefix_and_ls_alias() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            "windows-sandbox",
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("sb-1"),
        );
        write_note(
            sandbox,
            "windows-sandbox",
            "attempt-2",
            "ze-02",
            "computer-two",
            "ready",
            Some("sb-2"),
        );
        write_open_sandboxes(sandbox, &["sb-1", "sb-2"]);
    };
    let (rust_prefix, _rust_sandbox, _ts_prefix, _ts_sandbox) = check_both(
        "prefix filter",
        "mvm-windows-sandbox-list-prefix-",
        &["list", "--prefix", "yd-"],
        setup,
        &[],
    );
    let prefix_stderr: String = String::from_utf8_lossy(rust_prefix.stderr.as_slice()).into_owned();
    assert!(prefix_stderr.contains("(1 left out)"));
    let (rust_ls, _rust_ls_sandbox, _ts_ls, _ts_ls_sandbox) = check_both(
        "ls alias",
        "mvm-windows-sandbox-list-ls-",
        &["ls"],
        setup,
        &[],
    );
    assert_eq!(rust_ls.status.code(), Some(0));
}

/// A named `--host` lists the same rows.
#[test]
fn answers_a_named_host() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            "windows-sandbox",
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("sb-1"),
        );
        write_open_sandboxes(sandbox, &["sb-1"]);
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "named host",
        "mvm-windows-sandbox-list-host-",
        &["list", "--host", HOST_ALIAS],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(rust_output.stdout.as_slice()).contains("yd-01"));
}

/// A note of a sandbox that ended prints ended and keeps its note.
#[test]
fn answers_a_note_of_a_sandbox_that_ended() {
    let setup = |sandbox: &Sandbox| {
        let folder: String = write_note(
            sandbox,
            "windows-sandbox",
            "attempt-1",
            "yd-01",
            "computer-one",
            "making",
            None,
        );
        write_sandbox_id_file(folder.as_str(), "sb-gone");
        write_open_sandboxes(sandbox, &["sb-other"]);
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "ended sandbox",
        "mvm-windows-sandbox-list-ended-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-01"));
    assert!(stdout.contains("ended"));
    assert!(
        rust_sandbox
            .host_root
            .join("notes")
            .join("attempt-1.json")
            .is_file()
    );
}

/// A failed host read keeps today's wrapped words and status.
#[test]
fn answers_a_broken_connection() {
    let setup = |sandbox: &Sandbox| {
        write_world(sandbox, "broke");
        write_note(
            sandbox,
            "windows-sandbox",
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("sb-1"),
        );
        write_open_sandboxes(sandbox, &["sb-1"]);
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "broken connection",
        "mvm-windows-sandbox-list-broken-",
        &["list"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("no host answered: host made-up-host"));
}

/// A silent host is named inside its bound and never taken for an answer.
#[test]
fn answers_a_host_that_never_answers() {
    let node: PathBuf = node_on_path();
    let extra_env: &[(&str, &str)] = &[("MVM_HOST_COMMAND_TIMEOUT_MS", "1500")];
    let setup = |sandbox: &Sandbox| {
        write_world(sandbox, "silent");
        write_note(
            sandbox,
            "windows-sandbox",
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("sb-1"),
        );
        write_open_sandboxes(sandbox, &["sb-1"]);
    };
    let rust_sandbox: Sandbox = make_sandbox("mvm-windows-sandbox-list-silent-", node.as_path());
    setup(&rust_sandbox);
    let ts_sandbox: Sandbox = make_sandbox("mvm-windows-sandbox-list-silent-", node.as_path());
    setup(&ts_sandbox);
    let started: Instant = Instant::now();
    let rust_child = program_command(Path::new(BIN), &[], &["list"], &rust_sandbox, extra_env)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the Rust program must start");
    let ts_child = {
        let cli_path: PathBuf =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
                .expect("the checkout's TypeScript program must resolve");
        let cli_text: String = cli_path.to_string_lossy().into_owned();
        program_command(
            node.as_path(),
            &[cli_text.as_str()],
            &["list"],
            &ts_sandbox,
            extra_env,
        )
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the TypeScript program must start")
    };
    let rust_output: Output = rust_child
        .wait_with_output()
        .expect("the Rust program must finish");
    let elapsed_ms: u128 = started.elapsed().as_millis();
    let ts_output: Output = ts_child
        .wait_with_output()
        .expect("the TypeScript program must finish");
    assert!(!rust_sandbox.node_marker.exists());
    assert!(elapsed_ms < 8_000, "the Rust listing took {elapsed_ms} ms");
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
        "the two programs must answer a silent host alike"
    );
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("did not answer within 1500 ms"));
}

/// A verbose call is handed over before the host's stand-in is started.
#[test]
fn hands_over_verbose_before_asking_the_host() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-windows-sandbox-list-verbose-", node.as_path());
    write_note(
        &sandbox,
        "windows-sandbox",
        "attempt-1",
        "yd-01",
        "computer-one",
        "ready",
        Some("sb-1"),
    );
    let output: Output =
        program_command(Path::new(BIN), &[], &["--verbose", "list"], &sandbox, &[])
            .output()
            .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists());
}
