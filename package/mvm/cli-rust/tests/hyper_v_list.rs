//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend hyper-v list`,
//!     over the TypeScript tests' SSH stand-in and made-up host state,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers Hyper-V's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before a host is asked when a case is not its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hyper-v-list.test.ts: write a stand-in host world and run both programs with one environment.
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
    Stdio,
};
/// Import the thread pause between looks at the stand-in's pause gate.
use std::thread;
/// Import the clock that bounds a hanging listing.
use std::time::{
    Duration,
    Instant,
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
        .prefix("hv-")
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
        "{{\n  // made-up comment\n  \"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"hyper-v\"]}}}}\n}}\n"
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
    object.insert("backend".to_owned(), Value::from("hyper-v"));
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

/// Build one note JSON value for an old notes file.
fn legacy_note(
    attempt: &str,
    computer: &str,
    folder: &str,
    name: &str,
    pid: i64,
    state: &str,
    machine_id: Option<&str>,
) -> Value {
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(attempt));
    object.insert("backend".to_owned(), Value::from("hyper-v"));
    object.insert("computer".to_owned(), Value::from(computer));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("pid".to_owned(), Value::from(pid));
    object.insert("state".to_owned(), Value::from(state));
    if let Some(id) = machine_id {
        object.insert("machineId".to_owned(), Value::from(id));
    }
    return Value::Object(object);
}

/// Add one Hyper-V machine record to a sandbox's host state.
fn write_vm(
    sandbox: &Sandbox,
    id: &str,
    folder: &str,
    state: &str,
) {
    let alias_folder: PathBuf = sandbox.state.join(HOST_ALIAS);
    fs::create_dir_all(alias_folder.as_path()).expect("the alias folder must be creatable");
    let file: PathBuf = alias_folder.join("hyperv-vms.json");
    let mut vms: Vec<Value> = match fs::read_to_string(file.as_path()) {
        Ok(text) => serde_json::from_str::<Value>(text.as_str())
            .ok()
            .and_then(|value| return value.as_array().cloned())
            .unwrap_or_default(),
        Err(_error) => Vec::new(),
    };
    let mut object = serde_json::Map::new();
    object.insert("id".to_owned(), Value::from(id));
    object.insert("name".to_owned(), Value::from("made-up-vm"));
    object.insert("folder".to_owned(), Value::from(folder));
    object.insert("diskPath".to_owned(), Value::from("C:\\mvm\\disk.vhdx"));
    object.insert("parentPath".to_owned(), Value::from("C:\\mvm\\base.vhdx"));
    object.insert("state".to_owned(), Value::from(state));
    object.insert("computerName".to_owned(), Value::from("made-up-computer"));
    object.insert("mac".to_owned(), Value::from("00:00:00:00:00:01"));
    object.insert("networkAdapter".to_owned(), Value::from(true));
    vms.push(Value::Object(object));
    fs::write(file.as_path(), Value::Array(vms).to_string())
        .expect("the vm state file must be writable");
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
    command.args(["--backend", "hyper-v"]);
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
        "mvm-hyper-v-list-empty-",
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

/// Ready and making notes print today's rows with state,
/// provider,
/// region and owner.
#[test]
fn answers_notes_and_states() {
    let setup = |sandbox: &Sandbox| {
        let ready_folder: String = write_note(
            sandbox,
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("id-1"),
        );
        write_vm(sandbox, "id-1", ready_folder.as_str(), "Running");
        let making_folder: String = write_note(
            sandbox,
            "attempt-2",
            "yd-02",
            "computer-two",
            "making",
            None,
        );
        write_vm(sandbox, "id-2", making_folder.as_str(), "Off");
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "several machines",
        "mvm-hyper-v-list-several-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-01"));
    assert!(stdout.contains("running"));
    assert!(stdout.contains("hyper-v"));
    assert!(stdout.contains("made by computer-one"));
    assert!(stdout.contains("yd-02"));
    assert!(stdout.contains("stopped"));
}

/// A machine the clean-up look finds is left standing with its folder and note.
#[test]
fn leaves_a_machine_found_on_the_clean_up_look() {
    let setup = |sandbox: &Sandbox| {
        let folder: String = write_note(
            sandbox,
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("id-1"),
        );
        fs::create_dir_all(Path::new(folder.as_str()))
            .expect("the attempt folder must be creatable");
        write_world_pause(sandbox, "FOLDER_GONE");
    };
    let during_pause = |sandbox: &Sandbox| {
        let folder: String = format!("{}/attempt-1", sandbox.host_root.display());
        write_vm(sandbox, "id-1", folder.as_str(), "Running");
    };
    let (rust_output, rust_sandbox, _ts_output, ts_sandbox) = check_both_paused(
        "clean-up finds a standing machine",
        "mvm-hyper-v-list-cleanup-machine-",
        &["list"],
        setup,
        during_pause,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(stdout.contains("yd-01"));
    for sandbox in [&rust_sandbox, &ts_sandbox] {
        assert!(
            sandbox
                .host_root
                .join("notes")
                .join("attempt-1.json")
                .is_file()
        );
        assert!(sandbox.host_root.join("attempt-1").is_dir());
        let vms_text: String =
            fs::read_to_string(sandbox.state.join(HOST_ALIAS).join("hyperv-vms.json"))
                .unwrap_or_default();
        assert!(
            vms_text.contains("id-1"),
            "the machine must still stand: {vms_text}"
        );
    }
}

/// `--prefix` shows one round's machines and counts the rest,
/// and `ls` is the same listing.
#[test]
fn answers_prefix_and_ls_alias() {
    let setup = |sandbox: &Sandbox| {
        let first: String = write_note(
            sandbox,
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("id-1"),
        );
        write_vm(sandbox, "id-1", first.as_str(), "Running");
        let second: String = write_note(
            sandbox,
            "attempt-2",
            "ze-02",
            "computer-two",
            "ready",
            Some("id-2"),
        );
        write_vm(sandbox, "id-2", second.as_str(), "Running");
    };
    let (rust_prefix, _rust_sandbox, _ts_prefix, _ts_sandbox) = check_both(
        "prefix filter",
        "mvm-hyper-v-list-prefix-",
        &["list", "--prefix", "yd-"],
        setup,
        &[],
    );
    let prefix_stderr: String = String::from_utf8_lossy(rust_prefix.stderr.as_slice()).into_owned();
    assert!(prefix_stderr.contains("(1 left out)"));
    let (rust_ls, _rust_ls_sandbox, _ts_ls, _ts_ls_sandbox) =
        check_both("ls alias", "mvm-hyper-v-list-ls-", &["ls"], setup, &[]);
    assert_eq!(rust_ls.status.code(), Some(0));
}

/// A named `--host` lists the same rows.
#[test]
fn answers_a_named_host() {
    let setup = |sandbox: &Sandbox| {
        let folder: String = write_note(
            sandbox,
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("id-1"),
        );
        write_vm(sandbox, "id-1", folder.as_str(), "Running");
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "named host",
        "mvm-hyper-v-list-host-",
        &["list", "--host", HOST_ALIAS],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(rust_output.stdout.as_slice()).contains("yd-01"));
}

/// An old single notes file is moved into per-attempt files in one listing.
#[test]
fn moves_an_old_notes_file() {
    let setup = |sandbox: &Sandbox| {
        let first_folder: String = format!("{}/legacy-1", sandbox.host_root.display());
        let second_folder: String = format!("{}/legacy-2", sandbox.host_root.display());
        let legacies: Vec<Value> = vec![
            legacy_note(
                "legacy-1",
                "computer-one",
                first_folder.as_str(),
                "yd-01",
                1,
                "ready",
                Some("id-1"),
            ),
            legacy_note(
                "legacy-2",
                "computer-two",
                second_folder.as_str(),
                "yd-02",
                2,
                "making",
                None,
            ),
        ];
        fs::write(
            sandbox.host_root.join("notes.json").as_path(),
            Value::Array(legacies).to_string(),
        )
        .expect("the old notes file must be writable");
        write_vm(sandbox, "id-1", first_folder.as_str(), "Running");
        write_vm(sandbox, "id-2", second_folder.as_str(), "Running");
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "old notes file",
        "mvm-hyper-v-list-legacy-",
        &["list"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    let notes_folder: PathBuf = rust_sandbox.host_root.join("notes");
    assert!(notes_folder.join("legacy-1.json").is_file());
    assert!(notes_folder.join("legacy-2.json").is_file());
    assert!(!rust_sandbox.host_root.join("notes.json").exists());
}

/// A ready note whose machine is gone is cleaned up and its note removed.
#[test]
fn clears_a_machine_that_ended() {
    let setup = |sandbox: &Sandbox| {
        let gone_folder: String = write_note(
            sandbox,
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("id-1"),
        );
        let kept_folder: String = write_note(
            sandbox,
            "attempt-2",
            "yd-02",
            "computer-two",
            "ready",
            Some("id-2"),
        );
        write_vm(sandbox, "id-2", kept_folder.as_str(), "Running");
        fs::create_dir_all(Path::new(gone_folder.as_str()))
            .expect("the attempt folder must be creatable");
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "ended machine",
        "mvm-hyper-v-list-ended-",
        &["list"],
        setup,
        &[],
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(!stdout.contains("yd-01"));
    assert!(stdout.contains("yd-02"));
    assert!(
        !rust_sandbox
            .host_root
            .join("notes")
            .join("attempt-1.json")
            .exists()
    );
}

/// A failed host read keeps today's wrapped words and status.
#[test]
fn answers_a_broken_connection() {
    let setup = |sandbox: &Sandbox| {
        write_world(sandbox, Some("broke"));
        write_note(
            sandbox,
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("id-1"),
        );
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "broken connection",
        "mvm-hyper-v-list-broken-",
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
    let rust_sandbox: Sandbox = make_sandbox("mvm-hyper-v-list-silent-", node.as_path());
    write_world(&rust_sandbox, Some("silent"));
    write_note(
        &rust_sandbox,
        "attempt-1",
        "yd-01",
        "computer-one",
        "ready",
        Some("id-1"),
    );
    let ts_sandbox: Sandbox = make_sandbox("mvm-hyper-v-list-silent-", node.as_path());
    write_world(&ts_sandbox, Some("silent"));
    write_note(
        &ts_sandbox,
        "attempt-1",
        "yd-01",
        "computer-one",
        "ready",
        Some("id-1"),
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

/// Calls the stand-in recorded,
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

/// A kept connection opened by one program carries the other program's calls,
/// both ways.
#[test]
fn a_kept_connection_opened_by_either_program_carries_the_other() {
    let node: PathBuf = node_on_path();
    let setup = |sandbox: &Sandbox| {
        let folder: String = write_note(
            sandbox,
            "attempt-1",
            "yd-01",
            "computer-one",
            "ready",
            Some("id-1"),
        );
        write_vm(sandbox, "id-1", folder.as_str(), "Running");
    };
    // What: Rust opens the connection first, then TypeScript travels it.
    let forward_sandbox: Sandbox = make_sandbox("mvm-hyper-v-list-kept-forward-", node.as_path());
    setup(&forward_sandbox);
    let rust_output: Output = run_rust(&["list"], &forward_sandbox, &[]);
    let after_rust: Vec<Value> = recorded_calls(&forward_sandbox);
    assert!(
        after_rust
            .iter()
            .any(|call| return call.get("opensConnection") == Some(&Value::from(true)))
    );
    let before_ts: usize = after_rust.len();
    let ts_output: Output = run_typescript(&["list"], &forward_sandbox, &[]);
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
        )
    );
    let after_ts: Vec<Value> = recorded_calls(&forward_sandbox);
    assert!(after_ts.len() > before_ts);
    for call in after_ts[before_ts..].iter() {
        assert_eq!(call.get("kind"), Some(&Value::from("kept")));
        assert!(call.get("opensConnection").is_none());
    }
    // What: TypeScript opens the connection first, then Rust travels it.
    let backward_sandbox: Sandbox = make_sandbox("mvm-hyper-v-list-kept-backward-", node.as_path());
    setup(&backward_sandbox);
    let first_ts: Output = run_typescript(&["list"], &backward_sandbox, &[]);
    let before_rust: usize = recorded_calls(&backward_sandbox).len();
    let second_rust: Output = run_rust(&["list"], &backward_sandbox, &[]);
    assert_eq!(
        (
            first_ts.status.code(),
            first_ts.stdout.as_slice(),
            first_ts.stderr.as_slice()
        ),
        (
            second_rust.status.code(),
            second_rust.stdout.as_slice(),
            second_rust.stderr.as_slice()
        )
    );
    let after_backward_rust: Vec<Value> = recorded_calls(&backward_sandbox);
    assert!(after_backward_rust.len() > before_rust);
    for call in after_backward_rust[before_rust..].iter() {
        assert_eq!(call.get("kind"), Some(&Value::from("kept")));
        assert!(call.get("opensConnection").is_none());
    }
}

/// A verbose call is handed over before the host's stand-in is started.
#[test]
fn hands_over_verbose_before_asking_the_host() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-hyper-v-list-verbose-", node.as_path());
    write_note(
        &sandbox,
        "attempt-1",
        "yd-01",
        "computer-one",
        "ready",
        Some("id-1"),
    );
    let output: Output =
        program_command(Path::new(BIN), &[], &["--verbose", "list"], &sandbox, &[])
            .output()
            .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists());
    assert!(recorded_calls(&sandbox).is_empty());
}

/// A malformed ssh command variable is handed over before the host's stand-in is started.
#[test]
fn hands_over_a_malformed_ssh_command_before_asking_the_host() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-hyper-v-list-bad-ssh-", node.as_path());
    write_note(
        &sandbox,
        "attempt-1",
        "yd-01",
        "computer-one",
        "ready",
        Some("id-1"),
    );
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
    assert!(recorded_calls(&sandbox).is_empty());
}
