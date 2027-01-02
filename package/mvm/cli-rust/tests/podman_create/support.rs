//! What:
//!     Builds one disposable Podman stand-in world,
//!     runs both programs over matching worlds,
//!     and reads calls,
//!     container state and records back.
//! Why:
//!     Every case compares the Rust `create` answer with today's TypeScript program on the same world.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const makeSandbox = ...; const compareRuns = ...;
//! ```

/// Import the filesystem calls that build the sandbox and its stand-in.
/// What:
///     `std::fs` reads and writes files and permissions.
///     Its sibling `std::path` names them.
/// Why:
///     Each sandbox writes a trap `node`,
///     the stand-in and its state folder.
use std::fs;
/// Import `PermissionsExt` to make the trap script executable.
/// What:
///     `PermissionsExt::from_mode` sets Unix permission bits.
///     Its sibling is the portable `set_readonly`.
/// Why:
///     The trap node script must be executable on the sandbox PATH.
use std::os::unix::fs::PermissionsExt as _;
/// Import the owned path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The sandbox fields and command paths are owned paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and stream types.
/// What:
///     `Command` describes one program to start,
///     `Output` holds what a finished child wrote,
///     and `Stdio` names how each stream is wired.
///     Their sibling `Child` is a still-running process.
/// Why:
///     Both programs run as real child processes and their answers are returned.
use std::process::{
    Command,
    Output,
};
/// Import the disposable folder builder.
/// What:
///     `Builder` configures one temporary folder and `TempDir` removes it on drop.
///     Its sibling `tempdir` uses the default name and folder.
/// Why:
///     Each case gets a named folder under the crate's target temporary folder.
use tempfile::{
    Builder,
    TempDir,
};

/// The process-group and signal helpers the stop cases use.
/// What:
///     `signals` spawns a held program and waits for its signal end.
///     Its sibling `stand_in` holds the Podman script text.
/// Why:
///     The stop cases need process groups and signal numbers apart from the comparison code.
#[path = "support/signals.rs"]
pub(crate) mod signals;
/// The stand-in Podman script both programs start.
/// What:
///     `stand_in` returns the JavaScript source the sandbox writes as its Podman stand-in.
///     Its sibling `signals` spawns and times out the programs.
/// Why:
///     The script and the process helpers stay apart from the comparison code.
#[path = "support/stand_in.rs"]
mod stand_in;

/// The built `mvm` binary under test.
pub const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
pub const TRAP_NODE_STATUS: i32 = 23;

/// One case's disposable folder and its stand-in state.
pub struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    pub home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    pub bin: PathBuf,
    /// The stand-in's state folder holding the call log and container state.
    pub state: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    pub records: PathBuf,
    /// The folder with no `chromapm.lock.json` above it.
    pub nolock: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    pub node_marker: PathBuf,
    /// The `MVM_PODMAN_COMMAND` JSON array naming the Podman stand-in.
    pub podman_command: String,
}

/// Find Node on this test process's `PATH`.
pub fn node_on_path() -> PathBuf {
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

/// Build a sandbox with a trap `node` and one Podman stand-in script.
pub fn make_sandbox(
    prefix: &str,
    _mode: &str,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("podman-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let nolock: PathBuf = root.path().join("no-lock");
    fs::create_dir_all(nolock.as_path()).expect("the no-lock folder must be creatable");
    let node_marker: PathBuf = root.path().join("node-started");
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf 'node-started\\n'\nexit {TRAP_NODE_STATUS}\n",
            node_marker.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = bin.join("podman-stand-in.cjs");
    fs::write(stand_in.as_path(), stand_in::stand_in_source())
        .expect("the stand-in must be writable");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        nolock,
        node_marker,
        podman_command: encoded,
    };
}

/// Build the command that runs one of the two programs.
pub fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    mode: &str,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "podman"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_PODMAN_COMMAND", sandbox.podman_command.as_str());
    command.env("MVM_FAKE_PODMAN_DIR", sandbox.state.as_os_str());
    command.env("MVM_FAKE_PODMAN_MODE", mode);
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_DEV_TOOLS_LOCK_ROOT", "/");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return crate::file_sink_off::with_file_sink_off(command);
}

/// Read the stand-in's call log as one word list per call.
pub fn calls_of(state: &Path) -> Vec<Vec<String>> {
    let text: String = fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        calls.push(
            serde_json::from_str::<Vec<String>>(line).expect("each call line must be a JSON array"),
        );
    }
    return calls;
}

/// Read one sandbox's container state text.
pub fn state_text(state: &Path) -> String {
    return fs::read_to_string(state.join("state.json")).unwrap_or_default();
}

/// Read every file under the provider-record folder as text.
pub fn records_snapshot(records: &Path) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let Ok(entries) = fs::read_dir(records) else {
        return found;
    };
    for entry in entries {
        let Ok(item) = entry else {
            continue;
        };
        let name: String = item.file_name().to_string_lossy().into_owned();
        let text: String = fs::read_to_string(item.path()).unwrap_or_default();
        found.push((name, text));
    }
    found.sort();
    return found;
}

/// Replace each info line's time so two programs' logs compare.
pub fn normalized_info_times(text: &str) -> String {
    let mut out: String = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("[info] [")
            && let Some(end) = rest.find("] ")
        {
            out.push_str("[info] [TIME] ");
            out.push_str(&rest[end + 2..]);
            continue;
        }
        out.push_str(line);
    }
    return out;
}

/// The TypeScript program's path.
pub fn cli_path() -> PathBuf {
    return fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
        .expect("the checkout's TypeScript program must resolve");
}

/// Run both programs over two sandboxes holding the same stand-in and compare their answers.
pub fn compare_runs(
    name: &str,
    args: &[&str],
    rust_sandbox: &Sandbox,
    ts_sandbox: &Sandbox,
    mode: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf = cli_path();
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_output: Output =
        program_command(Path::new(BIN), &[], args, rust_sandbox, mode, extra_env)
            .output()
            .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node"
    );
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        ts_sandbox,
        mode,
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        rust_output.status.code(),
        ts_output.status.code(),
        "the two programs must exit alike for {name}; rust stderr={:?} ts stderr={:?}",
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(
        normalized_info_times(&String::from_utf8_lossy(rust_output.stdout.as_slice())),
        normalized_info_times(&String::from_utf8_lossy(ts_output.stdout.as_slice())),
        "the two programs must print the same standard output for {name}"
    );
    assert_eq!(
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
        "the two programs must print the same standard error for {name}"
    );
    assert_eq!(
        calls_of(rust_sandbox.state.as_path()),
        calls_of(ts_sandbox.state.as_path()),
        "both programs must make the same Podman calls for {name}"
    );
    assert_eq!(
        state_text(rust_sandbox.state.as_path()),
        state_text(ts_sandbox.state.as_path()),
        "both programs must leave the same container state for {name}"
    );
    assert_eq!(
        records_snapshot(rust_sandbox.records.as_path()),
        records_snapshot(ts_sandbox.records.as_path()),
        "both programs must leave the same records for {name}"
    );
    return rust_output;
}

/// Build two sandboxes with the same stand-in and compare both programs over them.
pub fn check_both(
    name: &str,
    args: &[&str],
    mode: &str,
    prestate: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-create-", mode);
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-create-ts-", mode);
    if !prestate.is_empty() {
        fs::write(rust_sandbox.state.join("state.json").as_path(), prestate)
            .expect("the Rust world state must be writable");
        fs::write(ts_sandbox.state.join("state.json").as_path(), prestate)
            .expect("the TypeScript world state must be writable");
    }
    return compare_runs(name, args, &rust_sandbox, &ts_sandbox, mode, extra_env);
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over before Podman.
pub fn expect_handover(
    name: &str,
    args: &[&str],
    extra_env: &[(&str, &str)],
) -> Output {
    let sandbox: Sandbox = make_sandbox("mvm-podman-create-handover-", "ok");
    let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, "ok", extra_env)
        .output()
        .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand over to Node for {name}"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node for {name}"
    );
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "the Rust program must not start Podman before handing over for {name}"
    );
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        "node-started\n",
        "no line may print before the hand-over for {name}"
    );
    return output;
}

/// Count the containers in one sandbox's state file.
pub fn container_count(state: &Path) -> usize {
    let text: String = state_text(state);
    if text.is_empty() {
        return 0;
    }
    let value: serde_json::Value = serde_json::from_str(text.as_str()).unwrap_or_default();
    return value
        .get("containers")
        .and_then(serde_json::Value::as_array)
        .map(|rows| return rows.len())
        .unwrap_or(0);
}
