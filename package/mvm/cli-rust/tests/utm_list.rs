//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend utm list` and its `ls` alias,
//!     over the TypeScript tests' SSH stand-in and made-up Mac state,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers UTM's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before the Mac is asked when a case is not its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // utm-list.test.ts: write a stand-in Mac world and run both programs with one environment.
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
/// Import the shared cell for process handles started by a test.
use std::cell::RefCell;
/// Import the filesystem calls that build the sandbox and its files.
use std::fs;
/// Import the file times used to age an orphan key folder.
use std::fs::FileTimes;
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
    Stdio,
};
/// Import the thread pause between looks at the stand-in's pause gate.
use std::thread;
/// Import the clock that bounds a hanging listing and ages an orphan folder.
use std::time::{
    Duration,
    Instant,
    SystemTime,
};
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
const HOST_ALIAS: &str = "made-up-mac";

/// One case's disposable Mac world,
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
    /// The made-up Mac's root folder on this disk.
    host_root: PathBuf,
    /// This computer's UTM data folder,
    /// holding the machine key folders.
    utm_data: PathBuf,
    /// The file the stand-in `utmctl` prints as its machine list.
    utm_rows: PathBuf,
    /// The file the stand-in `utmctl` appends its arguments to.
    utm_calls: PathBuf,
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
    /// The `MVM_UTMCTL_COMMAND` JSON array naming the stand-in `utmctl`.
    utmctl_command: String,
}

/// One note to write into a sandbox's host root.
struct Note<'a> {
    /// Identifier of the create attempt.
    attempt: &'a str,
    /// Machine name without mvm's prefix.
    name: &'a str,
    /// Computer that wrote the note.
    computer: &'a str,
    /// `ready` or `making`.
    state: &'a str,
    /// Machine identifier when the note carries one.
    machine_id: Option<&'a str>,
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

/// The `ps -o lstart=` start time of a live process,
/// read under the same minimal shell environment the Mac stand-in uses.
fn process_start_of(pid: u32) -> String {
    let script: String = format!("ps -p {pid} -o lstart= | sed 's/^ *//;s/ *$//'");
    let output: Output = Command::new("/bin/sh")
        .args(["-c", script.as_str()])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("the start time read must run");
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

/// Build one sandbox with a trap `node`,
/// a `utmctl` stand-in that prints the rows file and logs its arguments,
/// and a made-up hosts file.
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
    let utm_data: PathBuf = root.path().join("utm-data");
    fs::create_dir_all(utm_data.as_path()).expect("the utm data folder must be creatable");
    let utm_rows: PathBuf = root.path().join("utm-rows.txt");
    fs::write(utm_rows.as_path(), "UUID Status Name\n").expect("the rows file must be writable");
    let utm_calls: PathBuf = root.path().join("utm-calls.txt");
    let utmctl_script: PathBuf = root.path().join("utmctl-stand-in.sh");
    fs::write(
        utmctl_script.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nif [ \"$1\" = list ]; then\n  cat '{}'\nelif [ \"$1\" = stop ]; then\n  awk -v id=\"$2\" '$1 == id {{ $2 = \"stopped\" }} {{ print }}' '{}' > '{}.tmp' && mv '{}.tmp' '{}'\nelif [ \"$1\" = delete ]; then\n  awk -v id=\"$2\" '$1 != id {{ print }}' '{}' > '{}.tmp' && mv '{}.tmp' '{}'\nelse\n  printf 'unexpected utmctl call: %s\\n' \"$*\" >&2\n  exit 1\nfi\n",
            utm_calls.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display()
        ),
    )
    .expect("the utmctl stand-in must be writable");
    fs::set_permissions(utmctl_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the utmctl stand-in must be executable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("utm-")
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
        "{{\n  // made-up comment\n  \"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"utm\"]}}}}\n}}\n"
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
    let utmctl_words: Vec<String> = vec![
        String::from("sh"),
        utmctl_script
            .to_str()
            .expect("the utmctl script path must be UTF-8")
            .to_owned(),
    ];
    let utmctl_command: String =
        serde_json::to_string(&utmctl_words).expect("the utmctl command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        hosts,
        host_root,
        utm_data,
        utm_rows,
        utm_calls,
        runtime,
        _runtime: runtime_dir,
        node_marker,
        node_args,
        ssh_command: encoded,
        utmctl_command,
    };
}

/// Write one note file into a sandbox's host root and answer its folder path.
fn write_note(
    sandbox: &Sandbox,
    note: &Note,
) -> String {
    let folder: String = format!("{}/{}", sandbox.host_root.display(), note.attempt);
    write_note_at(sandbox, note, folder.as_str());
    return folder;
}

/// Write one note file into a sandbox's host root at the named folder and answer it.
fn write_starter_note(
    sandbox: &Sandbox,
    note: &Note,
) -> String {
    let folder: String = format!(
        "{}/macos-{}-{}",
        sandbox.host_root.display(),
        note.name,
        note.attempt
    );
    write_note_at(sandbox, note, folder.as_str());
    return folder;
}

/// Write one note file naming the given attempt folder.
fn write_note_at(
    sandbox: &Sandbox,
    note: &Note,
    folder: &str,
) {
    let notes_folder: PathBuf = sandbox.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(note.attempt));
    object.insert("backend".to_owned(), Value::from("utm"));
    object.insert("computer".to_owned(), Value::from(note.computer));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder));
    object.insert("name".to_owned(), Value::from(note.name));
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("state".to_owned(), Value::from(note.state));
    if let Some(id) = note.machine_id {
        object.insert("machineId".to_owned(), Value::from(id));
    }
    let path: PathBuf = notes_folder.join(format!("{}.json", note.attempt));
    let text: String = Value::Object(object).to_string();
    fs::write(path.as_path(), format!("{text}\n")).expect("the note file must be writable");
}

/// Write the rows the stand-in `utmctl list` prints.
fn write_utm_rows(
    sandbox: &Sandbox,
    rows: &[(&str, &str, &str)],
) {
    let mut text: String = String::from("UUID Status Name\n");
    for (uuid, status, name) in rows {
        text.push_str(&format!("{uuid} {status} {name}\n"));
    }
    fs::write(sandbox.utm_rows.as_path(), text).expect("the rows file must be writable");
}

/// Write the stand-in host's world file with an optional mode.
fn write_world(
    sandbox: &Sandbox,
    mode: Option<&str>,
) {
    let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
    let mut object = serde_json::Map::new();
    if let Some(word) = mode {
        object.insert("mode".to_owned(), Value::from(word));
    }
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the host world file must be writable");
}

/// Write the stand-in host's world file pausing the first call carrying the given text.
fn write_world_pause(
    sandbox: &Sandbox,
    pause_contains: &str,
) {
    let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
    let mut object = serde_json::Map::new();
    object.insert("pauseContains".to_owned(), Value::from(pause_contains));
    object.insert(
        "pauseReached".to_owned(),
        Value::from(
            sandbox
                .state
                .join("pause-reached")
                .to_string_lossy()
                .into_owned(),
        ),
    );
    object.insert(
        "pauseRelease".to_owned(),
        Value::from(
            sandbox
                .state
                .join("pause-release")
                .to_string_lossy()
                .into_owned(),
        ),
    );
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the host world file must be writable");
}

/// Make one local machine key folder under the sandbox's UTM data folder.
fn write_machine_key_folder(
    sandbox: &Sandbox,
    uuid: &str,
) -> PathBuf {
    let folder: PathBuf = sandbox.utm_data.join("keys").join(uuid);
    fs::create_dir_all(folder.as_path()).expect("the machine key folder must be creatable");
    return folder;
}

/// Age one folder's modification time by the given age.
fn age_folder(
    folder: &Path,
    age: Duration,
) {
    let file = fs::File::open(folder).expect("the folder must open");
    let when: SystemTime = SystemTime::now() - age;
    file.set_times(FileTimes::new().set_modified(when))
        .expect("the folder time must be settable");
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
    command.args(["--backend", "utm"]);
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
    command.env("MVM_UTMCTL_COMMAND", sandbox.utmctl_command.as_str());
    command.env("MVM_UTMCTL_TIMEOUT_MS", "30000");
    command.env("MVM_UTM_DATA_DIR", sandbox.utm_data.as_os_str());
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

/// Run one program until its stand-in pauses,
/// call the given change and release it.
fn run_program_paused<F: FnOnce()>(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
    during_pause: F,
) -> Output {
    let mut child = program_command(program, words, args, sandbox, extra_env)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program must start");
    let reached: PathBuf = sandbox.state.join("pause-reached");
    let release: PathBuf = sandbox.state.join("pause-release");
    let deadline: Instant = Instant::now() + Duration::from_secs(20);
    loop {
        if reached.exists() {
            break;
        }
        if child
            .try_wait()
            .expect("the program state must be readable")
            .is_some()
        {
            return child
                .wait_with_output()
                .expect("the program answer must be readable");
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("the stand-in pause was not reached for {args:?}");
        }
        thread::sleep(Duration::from_millis(10));
    }
    during_pause();
    fs::write(release.as_path(), "go").expect("the pause release must be writable");
    return child
        .wait_with_output()
        .expect("the program answer must be readable");
}

/// Compare both programs over two fresh sandboxes whose stand-in pauses once.
fn check_both_paused<F: Fn(&Sandbox), G: Fn(&Sandbox)>(
    name: &str,
    prefix: &str,
    args: &[&str],
    setup: F,
    during_pause: G,
    extra_env: &[(&str, &str)],
) -> (Output, Sandbox, Output, Sandbox) {
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&rust_sandbox);
    let rust_output: Output =
        run_program_paused(Path::new(BIN), &[], args, &rust_sandbox, extra_env, || {
            during_pause(&rust_sandbox)
        });
    assert!(!rust_sandbox.node_marker.exists());
    let ts_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&ts_sandbox);
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    let ts_output: Output = run_program_paused(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &ts_sandbox,
        extra_env,
        || during_pause(&ts_sandbox),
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
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    return (rust_output, rust_sandbox, ts_output, ts_sandbox);
}

/// Sleep processes a test starts,
/// which are alive after the run and killed on drop even after a panic.
struct RunningSleeps {
    children: RefCell<Vec<std::process::Child>>,
}

impl RunningSleeps {
    fn new() -> RunningSleeps {
        return RunningSleeps {
            children: RefCell::new(Vec::new()),
        };
    }

    fn spawn(&self) -> (u32, String) {
        let child = Command::new("/bin/sleep")
            .arg("30")
            .spawn()
            .expect("the sleep process must start");
        let pid: u32 = child.id();
        let started_at: String = process_start_of(pid);
        self.children.borrow_mut().push(child);
        return (pid, started_at);
    }

    fn all_running(&mut self) -> bool {
        for child in self.children.get_mut().iter_mut() {
            if child
                .try_wait()
                .expect("the sleep state must be readable")
                .is_some()
            {
                return false;
            }
        }
        return true;
    }
}

impl Drop for RunningSleeps {
    fn drop(&mut self) {
        for child in self.children.get_mut().iter_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Calls the stand-in `utmctl` recorded.
fn recorded_utm_calls(sandbox: &Sandbox) -> Vec<String> {
    let text: String = fs::read_to_string(sandbox.utm_calls.as_path()).unwrap_or_default();
    return text.lines().map(str::to_owned).collect();
}

/// Calls the stand-in ssh recorded,
/// parsed.
fn recorded_calls(sandbox: &Sandbox) -> Vec<Value> {
    let path: PathBuf = sandbox.state.join("calls.jsonl");
    let text: String = fs::read_to_string(path.as_path()).unwrap_or_default();
    let mut calls: Vec<Value> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<Value>(line) {
            calls.push(value);
        }
    }
    return calls;
}

/// No notes print today's empty-listing line and exit zero.
#[test]
fn answers_no_machine() {
    let setup = |_sandbox: &Sandbox| {};
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) =
        check_both("no machine", "mvm-utm-list-empty-", &["list"], setup, &[]);
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        "no VMs found\n"
    );
}

/// Ready,
/// making and starter notes print today's rows with state,
/// provider,
/// region and owner.
#[test]
fn answers_notes_and_states() {
    let started_at: String = process_start_of(std::process::id());
    let setup = move |sandbox: &Sandbox| {
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-1",
                name: "yd-01",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-1"),
            },
        );
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-2",
                name: "yd-02",
                computer: "computer-two",
                state: "making",
                machine_id: None,
            },
        );
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-3",
                name: "ze-03",
                computer: "computer-three",
                state: "ready",
                machine_id: Some("uuid-3"),
            },
        );
        let live_folder: String = write_starter_note(
            sandbox,
            &Note {
                attempt: "attempt-4",
                name: "yd-04",
                computer: "computer-four",
                state: "ready",
                machine_id: Some("uuid-4"),
            },
        );
        fs::create_dir_all(Path::new(live_folder.as_str()))
            .expect("the starter folder must be creatable");
        fs::write(
            Path::new(live_folder.as_str()).join("guest-process"),
            format!("{}	{started_at}\n", std::process::id()),
        )
        .expect("the starter process record must be writable");
        let quiet_folder: String = write_starter_note(
            sandbox,
            &Note {
                attempt: "attempt-5",
                name: "yd-05",
                computer: "computer-five",
                state: "ready",
                machine_id: Some("uuid-5"),
            },
        );
        fs::create_dir_all(Path::new(quiet_folder.as_str()))
            .expect("the starter folder must be creatable");
        fs::write(
            Path::new(quiet_folder.as_str()).join("guest-process"),
            "999999\tlong-gone-start\n",
        )
        .expect("the starter process record must be writable");
        write_utm_rows(
            sandbox,
            &[
                ("uuid-1", "started", "mvm-yd-01"),
                ("uuid-3", "stopped", "mvm-ze-03"),
            ],
        );
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "several machines",
        "mvm-utm-list-several-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-01"));
    assert!(stdout.contains("running"));
    assert!(stdout.contains("utm"));
    assert!(stdout.contains("made by computer-one"));
    assert!(stdout.contains("yd-02"));
    assert!(stdout.contains("making"));
    assert!(stdout.contains("ze-03"));
    assert!(stdout.contains("stopped"));
    assert!(stdout.contains("yd-04"));
    assert!(stdout.contains("stopped"));
    assert!(!stdout.contains("yd-05"));
}

/// A machine UTM lists under the same name but another identifier is not ours,
/// and a UTM machine no note names is never shown.
#[test]
fn never_shows_a_foreign_machine_as_ours() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-1",
                name: "yd-01",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-1"),
            },
        );
        write_utm_rows(
            sandbox,
            &[
                ("uuid-1", "stopped", "mvm-yd-01"),
                ("uuid-2", "started", "mvm-yd-01"),
                ("uuid-3", "started", "mvm-yd-99"),
            ],
        );
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "foreign machine",
        "mvm-utm-list-foreign-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-01"));
    assert!(stdout.contains("stopped"));
    assert!(!stdout.contains("running"));
    assert!(!stdout.contains("yd-99"));
    let calls: Vec<String> = recorded_utm_calls(&_rust_sandbox);
    assert!(
        calls.iter().all(|call| return call.starts_with("list")),
        "a machine that is not ours must never be stopped or deleted: {calls:?}"
    );
}

/// `--prefix` shows one round's machines and counts the rest,
/// and `ls` is the same listing.
#[test]
fn answers_prefix_and_ls_alias() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-1",
                name: "yd-01",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-1"),
            },
        );
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-2",
                name: "ze-02",
                computer: "computer-two",
                state: "ready",
                machine_id: Some("uuid-2"),
            },
        );
        write_utm_rows(
            sandbox,
            &[
                ("uuid-1", "started", "mvm-yd-01"),
                ("uuid-2", "started", "mvm-ze-02"),
            ],
        );
    };
    let (rust_prefix, _rust_sandbox, _ts_prefix, _ts_sandbox) = check_both(
        "prefix filter",
        "mvm-utm-list-prefix-",
        &["list", "--prefix", "yd-"],
        setup,
        &[],
    );
    let prefix_stderr: String = String::from_utf8_lossy(rust_prefix.stderr.as_slice()).into_owned();
    assert!(prefix_stderr.contains("(1 left out)"));
    let (rust_ls, _rust_ls_sandbox, _ts_ls, _ts_ls_sandbox) =
        check_both("ls alias", "mvm-utm-list-ls-", &["ls"], setup, &[]);
    assert_eq!(rust_ls.status.code(), Some(0));
}

/// A named `--host` lists the same rows and leaves orphan key folders alone,
/// while a listing of every Mac clears old ones.
#[test]
fn answers_a_named_host() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-1",
                name: "yd-01",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-1"),
            },
        );
        write_utm_rows(sandbox, &[("uuid-1", "started", "mvm-yd-01")]);
        let orphan: PathBuf = write_machine_key_folder(sandbox, "uuid-orphan");
        age_folder(orphan.as_path(), Duration::from_secs(20 * 60));
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "named host",
        "mvm-utm-list-host-",
        &["list", "--host", HOST_ALIAS],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(rust_output.stdout.as_slice()).contains("yd-01"));
    assert!(
        rust_sandbox
            .utm_data
            .join("keys")
            .join("uuid-orphan")
            .exists()
    );
    let (every_output, every_sandbox, _ts_every, _ts_every_sandbox) =
        check_both("every Mac", "mvm-utm-list-all-", &["list"], setup, &[]);
    assert_eq!(every_output.status.code(), Some(0));
    assert!(
        !every_sandbox
            .utm_data
            .join("keys")
            .join("uuid-orphan")
            .exists()
    );
}

/// A ready note whose machine ended is cleared with its key folder,
/// for a Linux machine UTM no longer lists and a starter machine whose folder is gone.
#[test]
fn clears_ended_machine_notes() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-gone",
                name: "yd-gone",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-gone"),
            },
        );
        write_machine_key_folder(sandbox, "uuid-gone");
        write_starter_note(
            sandbox,
            &Note {
                attempt: "attempt-starter-gone",
                name: "yd-starter-gone",
                computer: "computer-two",
                state: "ready",
                machine_id: Some("uuid-starter-gone"),
            },
        );
        write_machine_key_folder(sandbox, "uuid-starter-gone");
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-kept",
                name: "yd-kept",
                computer: "computer-three",
                state: "ready",
                machine_id: Some("uuid-kept"),
            },
        );
        write_machine_key_folder(sandbox, "uuid-kept");
        write_utm_rows(sandbox, &[("uuid-kept", "started", "mvm-yd-kept")]);
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "ended machine",
        "mvm-utm-list-ended-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(!stdout.contains("yd-gone"));
    assert!(!stdout.contains("yd-starter-gone"));
    assert!(stdout.contains("yd-kept"));
    let notes: PathBuf = rust_sandbox.host_root.join("notes");
    assert!(!notes.join("attempt-gone.json").exists());
    assert!(!notes.join("attempt-starter-gone.json").exists());
    assert!(notes.join("attempt-kept.json").is_file());
    assert!(
        !rust_sandbox
            .utm_data
            .join("keys")
            .join("uuid-gone")
            .exists()
    );
    assert!(
        !rust_sandbox
            .utm_data
            .join("keys")
            .join("uuid-starter-gone")
            .exists()
    );
    assert!(
        rust_sandbox
            .utm_data
            .join("keys")
            .join("uuid-kept")
            .is_dir()
    );
}

/// A machine UTM names only on the second answer stays standing,
/// with its folder,
/// note and key folder.
#[test]
fn leaves_a_machine_utm_names_on_its_second_answer() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-gone",
                name: "yd-gone",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-gone"),
            },
        );
        fs::create_dir_all(sandbox.host_root.join("attempt-gone").as_path())
            .expect("the attempt folder must be creatable");
        write_machine_key_folder(sandbox, "uuid-gone");
        write_utm_rows(sandbox, &[]);
        write_world_pause(sandbox, "attempt-gone/maker-process");
    };
    let during_pause = |sandbox: &Sandbox| {
        write_utm_rows(sandbox, &[("uuid-gone", "started", "mvm-yd-gone")]);
    };
    let (rust_output, rust_sandbox, _ts_output, ts_sandbox) = check_both_paused(
        "second answer lists the machine",
        "mvm-utm-list-second-answer-",
        &["list"],
        setup,
        during_pause,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-gone"));
    for sandbox in [&rust_sandbox, &ts_sandbox] {
        assert!(
            sandbox
                .host_root
                .join("notes")
                .join("attempt-gone.json")
                .is_file()
        );
        assert!(sandbox.host_root.join("attempt-gone").is_dir());
        assert!(sandbox.utm_data.join("keys").join("uuid-gone").is_dir());
        let calls: Vec<String> = recorded_utm_calls(sandbox);
        assert!(
            calls.iter().all(|call| return call.starts_with("list")),
            "a list must stop or delete no machine UTM names: {calls:?}"
        );
    }
}

/// A starter machine whose process lives at the second look stays standing,
/// with its folder,
/// note and key folder.
#[test]
fn leaves_a_starter_machine_whose_process_lives_at_the_second_look() {
    let mut sleeps: RunningSleeps = RunningSleeps::new();
    let setup = |sandbox: &Sandbox| {
        let folder: String = write_starter_note(
            sandbox,
            &Note {
                attempt: "attempt-starter",
                name: "yd-starter",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-starter"),
            },
        );
        let folder_path: PathBuf = PathBuf::from(folder.as_str());
        fs::create_dir_all(folder_path.as_path()).expect("the starter folder must be creatable");
        fs::write(
            folder_path.join("guest-process"),
            "999999\tlong-gone-start\n",
        )
        .expect("the starter process record must be writable");
        write_machine_key_folder(sandbox, "uuid-starter");
        write_world_pause(sandbox, "999999");
    };
    let (rust_output, rust_sandbox, _ts_output, ts_sandbox) = check_both_paused(
        "starter lives at the second look",
        "mvm-utm-list-starter-second-",
        &["list"],
        setup,
        |sandbox: &Sandbox| {
            let (starter_pid, starter_started_at) = sleeps.spawn();
            let (maker_pid, maker_started_at) = sleeps.spawn();
            let folder: PathBuf = sandbox.host_root.join("macos-yd-starter-attempt-starter");
            fs::write(
                folder.join("guest-process"),
                format!("{starter_pid}\t{starter_started_at}\n"),
            )
            .expect("the starter process record must be writable");
            fs::write(
                folder.join("maker-process"),
                format!("{maker_pid}\t{maker_started_at}\n"),
            )
            .expect("the maker process record must be writable");
        },
        &[("MVM_UTM_MACOS_SHUTDOWN_WAIT_MS", "50")],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-starter"));
    for sandbox in [&rust_sandbox, &ts_sandbox] {
        assert!(
            sandbox
                .host_root
                .join("notes")
                .join("attempt-starter.json")
                .is_file()
        );
        assert!(
            sandbox
                .host_root
                .join("macos-yd-starter-attempt-starter")
                .is_dir()
        );
        assert!(sandbox.utm_data.join("keys").join("uuid-starter").is_dir());
    }
    assert!(sleeps.all_running());
}

/// A failed host read keeps today's wrapped words and status.
#[test]
fn answers_a_broken_connection() {
    let setup = |sandbox: &Sandbox| {
        write_world(sandbox, Some("broke"));
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-1",
                name: "yd-01",
                computer: "computer-one",
                state: "ready",
                machine_id: Some("uuid-1"),
            },
        );
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "broken connection",
        "mvm-utm-list-broken-",
        &["list"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("no host answered: host made-up-mac"));
}

/// A silent host is named inside its bound and never taken for an answer.
#[test]
fn answers_a_host_that_never_answers() {
    let node: PathBuf = node_on_path();
    let extra_env: &[(&str, &str)] = &[("MVM_HOST_COMMAND_TIMEOUT_MS", "1500")];
    let rust_sandbox: Sandbox = make_sandbox("mvm-utm-list-silent-", node.as_path());
    write_world(&rust_sandbox, Some("silent"));
    write_note(
        &rust_sandbox,
        &Note {
            attempt: "attempt-1",
            name: "yd-01",
            computer: "computer-one",
            state: "ready",
            machine_id: Some("uuid-1"),
        },
    );
    let ts_sandbox: Sandbox = make_sandbox("mvm-utm-list-silent-", node.as_path());
    write_world(&ts_sandbox, Some("silent"));
    write_note(
        &ts_sandbox,
        &Note {
            attempt: "attempt-1",
            name: "yd-01",
            computer: "computer-one",
            state: "ready",
            machine_id: Some("uuid-1"),
        },
    );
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

/// A verbose call is answered from the files first,
/// and then handed over before the Mac's stand-in is started.
#[test]
fn hands_over_verbose_before_asking_the_host() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-utm-list-verbose-", node.as_path());
    write_note(
        &sandbox,
        &Note {
            attempt: "attempt-1",
            name: "yd-01",
            computer: "computer-one",
            state: "ready",
            machine_id: Some("uuid-1"),
        },
    );
    write_utm_rows(&sandbox, &[("uuid-1", "started", "mvm-yd-01")]);
    let answered: Output = program_command(Path::new(BIN), &[], &["list"], &sandbox, &[])
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the plain listing must be answered without Node"
    );
    assert_eq!(answered.status.code(), Some(0));
    let calls_before: usize = recorded_calls(&sandbox).len();
    let output: Output =
        program_command(Path::new(BIN), &[], &["--verbose", "list"], &sandbox, &[])
            .output()
            .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists());
    assert_eq!(recorded_calls(&sandbox).len(), calls_before);
}

/// A malformed ssh command variable is handed over before the Mac's stand-in is started,
/// while a plain listing is answered without Node.
#[test]
fn hands_over_a_malformed_ssh_command_before_asking_the_host() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-utm-list-bad-ssh-", node.as_path());
    write_note(
        &sandbox,
        &Note {
            attempt: "attempt-1",
            name: "yd-01",
            computer: "computer-one",
            state: "ready",
            machine_id: Some("uuid-1"),
        },
    );
    write_utm_rows(&sandbox, &[("uuid-1", "started", "mvm-yd-01")]);
    let answered: Output = program_command(Path::new(BIN), &[], &["list"], &sandbox, &[])
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the plain listing must be answered without Node"
    );
    assert_eq!(answered.status.code(), Some(0));
    let calls_before: usize = recorded_calls(&sandbox).len();
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["list"],
        &sandbox,
        &[("MVM_HOST_SSH_COMMAND", "not json")],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists());
    assert_eq!(recorded_calls(&sandbox).len(), calls_before);
}

/// A malformed `utmctl` command variable is handed over before the Mac's stand-in is started,
/// while a plain listing is answered without Node.
#[test]
fn hands_over_a_malformed_utmctl_command_before_asking_the_host() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-utm-list-bad-utmctl-", node.as_path());
    write_note(
        &sandbox,
        &Note {
            attempt: "attempt-1",
            name: "yd-01",
            computer: "computer-one",
            state: "ready",
            machine_id: Some("uuid-1"),
        },
    );
    write_utm_rows(&sandbox, &[("uuid-1", "started", "mvm-yd-01")]);
    let answered: Output = program_command(Path::new(BIN), &[], &["list"], &sandbox, &[])
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the plain listing must be answered without Node"
    );
    assert_eq!(answered.status.code(), Some(0));
    let calls_before: usize = recorded_calls(&sandbox).len();
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["list"],
        &sandbox,
        &[("MVM_UTMCTL_COMMAND", "not json")],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists());
    assert_eq!(recorded_calls(&sandbox).len(), calls_before);
}
