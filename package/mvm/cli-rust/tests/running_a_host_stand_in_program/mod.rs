#![allow(dead_code)]
//! What:
//!     Runs the Rust and TypeScript programs over a host stand-in,
//!     including paused runs and world files.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::{
    BIN,
    HOST_ALIAS,
    Sandbox,
    make_sandbox,
    program_command,
};
/// Import a type the helpers in this module use.
use monochromatic_empty_home::node_on_path;
/// Import a type the helpers in this module use.
use serde_json::Value;
/// Import a type the helpers in this module use.
use std::fs;
/// Import a type the helpers in this module use.
use std::path::{
    Path,
    PathBuf,
};
/// Import a type the helpers in this module use.
use std::process::{
    Output,
    Stdio,
};
/// Import a type the helpers in this module use.
use std::thread;
/// Import a type the helpers in this module use.
use std::time::{
    Duration,
    Instant,
};

/// Run today's TypeScript program over one sandbox.
pub(crate) fn run_typescript(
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

/// Run the Rust program over one sandbox and assert it started no Node.
pub(crate) fn run_rust(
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

/// Compare both programs over two identical fresh sandboxes.
pub(crate) fn check_both<F: Fn(&Sandbox)>(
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
pub(crate) fn run_program_paused<F: FnOnce()>(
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

/// Write the stand-in host's world file with an optional mode.
pub(crate) fn write_world(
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
pub(crate) fn write_world_pause(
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

/// Add one Hyper-V machine record to a sandbox's host state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeVm = (sandbox, id, folder, state) => { const file = join(sandbox.state, HOST_ALIAS, 'hyperv-vms.json'); ...; };
/// ```
pub(crate) fn write_vm(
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

/// Read the stand-in's calls as stable text lines without their clock readings.
/// What:
///     `fn calls_of` parses `calls.jsonl` and joins alias,
///     kind,
///     purpose and whether the call opened the connection.
///     Its sibling is the raw call log the list test reads.
/// Why:
///     Two runs at different moments keep the same sequence only when the clock is left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callsOf = (sandbox) => readFileSync(join(sandbox.state, 'calls.jsonl'), 'utf8').trim().split('\n').map(JSON.parse).map(({ alias, kind, purpose, opensConnection }) => `${alias}|${kind}|${purpose}|${opensConnection === true}`);
/// ```
pub(crate) fn calls_of(sandbox: &Sandbox) -> Vec<String> {
    let text: String =
        fs::read_to_string(sandbox.state.join("calls.jsonl").as_path()).unwrap_or_default();
    let mut calls: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let alias: &str = value.get("alias").and_then(Value::as_str).unwrap_or("");
        let kind: &str = value.get("kind").and_then(Value::as_str).unwrap_or("");
        let purpose: &str = value.get("purpose").and_then(Value::as_str).unwrap_or("");
        let opens: bool = value.get("opensConnection") == Some(&Value::from(true));
        calls.push(format!("{alias}|{kind}|{purpose}|{opens}"));
    }
    return calls;
}
