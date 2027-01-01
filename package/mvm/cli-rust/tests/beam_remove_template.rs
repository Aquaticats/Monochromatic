//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam remove-template <name>`,
//!     over the Beam stand-in the TypeScript tests use,
//!     comparing both programs' streams,
//!     exit status,
//!     calls and world left.
//! Why:
//!     The Rust program removes a kept Beam template without starting Node,
//!     keeps today's words and status for every plain and refused case,
//!     and asks Beam the same questions as today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-remove-template.test.ts: write two identical stand-in worlds, run both programs, compare all results.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and read its results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts each program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};
/// Import the clock types that time a hanging removal.
/// What:
///     `Instant` is a monotonic moment on this process's clock,
///     and `Duration` a span of time.
///     Its sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     The hanging case measures how long the Rust program waits before ending Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now().
/// ```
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

/// Longest a Beam template name may have,
/// copied from `BEAM_FULL_NAME_MAX_CHARS` in `package/mvm/cli/src/backend/machine-name-rules.ts:16`.
const BEAM_TEMPLATE_NAME_MAX_CHARS: usize = 24;

/// A long worktree template name cut to fit Beam's template limit,
/// copied from the Beam template column of the worked examples in
/// `package/mvm/cli/doc/running-a-command-on-a-pushed-commit.md:290-309`.
const WORKTREE_TEMPLATE_NAME: &str = "memory-rented-0e03e855";

/// Name of the machine that booted from the template in the plural-user case.
const FIRST_TEMPLATE_USER: &str = "mvm-wt-e1a2b3c4";

/// Name of the second machine that booted from the same template.
const SECOND_TEMPLATE_USER: &str = "mvm-wt-e5f6a7b8";

/// A template name with an underscore,
/// which mvm cannot accept for Beam.
const INVALID_TEMPLATE_NAME: &str = "wt_bad";

/// A dev-tools template name mvm refuses as not a run-commit template.
const DEVTOOLS_TEMPLATE_NAME: &str = "mvm-dt-00000001-01234567";

/// Shortest a removal that never answers may run before the Rust program ends it:
/// half of today's five-minute template deadline in
/// `package/mvm/cli/src/backend/beam/stored-image-store.ts:77`.
const LEAST_HANGING_MILLIS: u128 = 150_000;

/// Longest the Rust program may take to end a removal that never answers:
/// today's five-minute template deadline plus two minutes.
const MOST_HANGING_MILLIS: u128 = 420_000;

/// One case's disposable folder and its stand-in state.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    bin: PathBuf,
    /// The stand-in's state folder holding `world.json` and the call log.
    state: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
}

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
/// ```
fn node_on_path() -> PathBuf {
    // What: the PATH value this test process carries.
    // Why:  Node and the stand-in runtime are found there.
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        // What: this PATH folder's `node` candidate.
        // Why:  an executable regular file is the Node to start.
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            // The first executable candidate is the Node this test runs directly.
            return candidate;
        }
    }
    // What: `panic!` stops the test when no Node exists.
    // Why:  every case needs a real Node to run today's program.
    panic!("no executable node on PATH");
}

/// Build one machine record the stand-in's world holds.
/// What:
///     `fn stand_in_machine` builds one object with `name`,
///     `status`,
///     `spec` and the optional template it booted from.
///     Its sibling is the stand-in's typed `StandInMachine` in TypeScript.
/// Why:
///     The stand-in prints these records back as its `vm list` answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInMachine = (name, template) => ({ name, status: 'running', spec: { cpu: 4000, memory: 8192, cpu_tier: 'spot' }, ...(template ? { template } : {}) });
/// ```
fn stand_in_machine(
    name: &str,
    template: Option<&str>,
) -> Value {
    // What: the spec block holding the numbers mvm reads.
    // Why:  the stand-in copies the record unchanged into its JSON list.
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(4_000));
    spec.insert("memory".to_owned(), Value::from(8_192));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    // What: the machine record itself.
    // Why:  the stand-in's `vm list` prints every world record in order.
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("status".to_owned(), Value::from("running"));
    record.insert("spec".to_owned(), Value::Object(spec));
    if let Some(template_name) = template {
        // What: the template the machine booted from.
        // Why:  today's remove-template refuses while a listed machine names the template.
        record.insert("template".to_owned(), Value::from(template_name));
    }
    // What: `Value::Object` wraps the map as one JSON object.
    // Why:  the world stores records as JSON values.
    return Value::Object(record);
}

/// Build one stand-in world from templates and optional scenario fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (templates, scenario) => ({ machines: {}, templates, ...scenario });
/// ```
fn world(
    machine_templates: Vec<(&str, Option<&str>)>,
    templates: Vec<&str>,
    scenario: Vec<(&str, Value)>,
) -> Value {
    // What: the map from full machine name to record.
    // Why:  the stand-in keys its world machines by their names.
    let mut machine_map = serde_json::Map::new();
    for (name, template) in machine_templates {
        machine_map.insert(
            name.to_owned(),
            stand_in_machine(name, template),
        );
    }
    // What: the map from template name to its record marker.
    // Why:  a boolean true is the stand-in's planted-template record.
    let mut template_map = serde_json::Map::new();
    for name in templates {
        template_map.insert(name.to_owned(), Value::from(true));
    }
    // What: the world object holding machines and templates.
    // Why:  the stand-in reads both maps from `world.json`.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machine_map));
    root.insert("templates".to_owned(), Value::Object(template_map));
    for (key, value) in scenario {
        // What: each scenario field this case adds.
        // Why:  failure and stuck-removal worlds need one field each.
        root.insert(key.to_owned(), value);
    }
    // What: `Value::Object` wraps the world as one JSON object.
    // Why:  the stand-in's world file is a JSON object.
    return Value::Object(root);
}

/// Build a sandbox with a trap `node` and the chosen world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, worldValue) => { const s = {...}; writeFileSync(join(s.state, 'world.json'), JSON.stringify(worldValue)); return s; };
/// ```
fn make_sandbox(
    prefix: &str,
    world_value: Value,
) -> Sandbox {
    // What: the disposable folder under Cargo's test temporary folder.
    // Why:  the repository forbids scratch under the system temporary folder.
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    // What: the home folder and the one-entry PATH folder.
    // Why:  both programs read HOME and the Rust program looks for `node` on PATH.
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    // What: the state folder holding the stand-in's world.
    // Why:  `MVM_FAKE_BEAM_DIR` names this folder to the stand-in.
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    fs::write(state.join("world.json").as_path(), world_value.to_string())
        .expect("the world file must be writable");
    // What: the marker files the trap `node` writes.
    // Why:  their presence proves the Rust program started Node instead of answering.
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
    // What: the provider-record folder neither program writes here.
    // Why:  no test reads or writes the real account folder.
    let records: PathBuf = root.path().join("provider-records");
    // What: the trap `node` script.
    // Why:  a hand-over reaches it and ends with status 23 and `node-started` on stdout.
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
    // What: the sandbox record the case runs in.
    // Why:  each case needs its own home, state and trap.
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        node_marker,
        node_args,
        records,
    };
}

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, node) => spawn(program, [...words, '--backend', 'beam', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    node: &Path,
) -> Command {
    // What: the executable and leading arguments of the beam stand-in.
    // Why:  both programs start the same stand-in through `MVM_BEAM_COMMAND`.
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    // What: the JSON array naming the runtime and the stand-in script.
    // Why:  today's `beamCommand` reads exactly this variable.
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    // What: the command builder for the chosen program.
    // Why:  each caller adds its own leading words and shared environment.
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "beam"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_BEAM_COMMAND", encoded);
    command.env("MVM_FAKE_BEAM_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    return file_sink_off::with_file_sink_off(command);
}

/// Replace the timestamp of every info line with `TIME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalize = (text) => text.replace(/^\[info\] \[[^\]]+\] /gm, '[info] [TIME] ');
/// ```
fn normalized_info_times(text: &str) -> String {
    // What: the text rebuilt line by line.
    // Why:  only lines that start with the logger's info prefix change.
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("[info] [")
            && let Some(end) = rest.find("] ")
        {
            // Keep the logger level, put `TIME` where the clock stood and append the message.
            out.push_str("[info] [TIME] ");
            out.push_str(&rest[end + 2..]);
            continue;
        }
        out.push_str(line);
    }
    return out;
}

/// Read the stand-in's call log as sorted lines.
/// What:
///     `fn sorted_calls` reads `calls.jsonl` and sorts its lines.
///     Its sibling is a whole log string,
/// which two concurrent listing calls can order differently.
/// Why:
///     Today's program starts the template and machine listings together,
/// so only the set of calls is fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sortedCalls = (state) => { try { return readFileSync(join(state, 'calls.jsonl'), 'utf8').trim().split('\n').sort().join('\n'); } catch { return ''; } };
/// ```
fn sorted_calls(state: &Path) -> String {
    // What: the call log text, or empty text when the stand-in was never called.
    // Why:  a refusal before any call leaves no log file.
    let text: String = fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
    // What: each finished call line.
    // Why:  sorting makes the two concurrent listing calls comparable.
    let mut lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.is_empty())
        .collect();
    lines.sort();
    return lines.join("\n");
}

/// Read the stand-in's world file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worldText = (state) => readFileSync(join(state, 'world.json'), 'utf8');
/// ```
fn world_text(state: &Path) -> String {
    return fs::read_to_string(state.join("world.json"))
        .expect("the stand-in world must stay readable");
}

/// Run the Rust program and today's program over identical sandboxes and compare every result.
/// What:
///     `fn check_both` prepares two sandboxes from one world,
///     runs the Rust program in one and today's TypeScript program in the other,
///     and requires the same exit status,
///     streams (outside the logged moment),
///     sorted stand-in calls and world left.
///     Its sibling is the hanging case that starts both programs at once.
/// Why:
///     One call removes a template or leaves it,
/// so each program needs its own world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, worldValue) => { ... };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    world_value: Value,
) -> (Sandbox, Sandbox, Output) {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  the direct run and the stand-in need their absolute paths.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: the two sandboxes, one per program, with the same world.
    // Why:  a removal changes the template list, so neither program may see the other's work.
    let rust_sandbox: Sandbox = make_sandbox("mvm-beam-remove-template-", world_value.clone());
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-beam-remove-template-ts-", world_value);
    // What: the same HOME path for both programs.
    // Why:  a refusal could name a host path, and both answers must hold that same path byte for byte.
    ts_sandbox.home = rust_sandbox.home.clone();
    // What: the Rust program's answer.
    // Why:  it must answer without starting Node.
    let rust_output: Output =
        program_command(Path::new(BIN), &[], args, &rust_sandbox, node.as_path())
            .output()
            .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(rust_sandbox.node_args.as_path()).unwrap_or_default()
    );
    // What: today's TypeScript program's answer over the same world.
    // Why:  every compared field must match it.
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &ts_sandbox,
        node.as_path(),
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        (
            rust_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(rust_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned()
        ),
        (
            ts_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(ts_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned()
        ),
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(
        sorted_calls(rust_sandbox.state.as_path()),
        sorted_calls(ts_sandbox.state.as_path()),
        "both programs must ask Beam the same questions for {name}"
    );
    assert_eq!(
        world_text(rust_sandbox.state.as_path()),
        world_text(ts_sandbox.state.as_path()),
        "both programs must leave the same stand-in world for {name}"
    );
    return (rust_sandbox, ts_sandbox, rust_output);
}

/// A kept template is removed and both programs print the same lines.
#[test]
fn removes_a_kept_template() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a template that stands",
        &["remove-template", "wt-keep"],
        world(
            Vec::new(),
            vec!["wt-keep"],
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(0));
    // What: the world left after the removal.
    // Why:  the template must no longer be listed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert_eq!(
        left.get("templates"),
        Some(&Value::Object(serde_json::Map::new())),
        "the template must be gone from Beam"
    );
}

/// A name that no template carries is refused with today's words and changes nothing.
#[test]
fn refuses_a_name_no_template_carries() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a name no template carries",
        &["remove-template", "wt-missing"],
        world(
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("no kept run-commit template named wt-missing")
            && stderr.contains("nothing was removed"),
        "the refusal must say the template does not exist: {stderr:?}"
    );
    // What: the world left after the refusal.
    // Why:  no template may have been added or removed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert_eq!(
        left.get("templates"),
        Some(&Value::Object(serde_json::Map::new())),
        "the world must hold no templates"
    );
}

/// Two machines that booted from one template both stop its removal.
#[test]
fn refuses_while_two_machines_carry_the_template() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "two machines using the template",
        &["remove-template", "wt-busy"],
        world(
            vec![
                (FIRST_TEMPLATE_USER, Some("wt-busy")),
                (SECOND_TEMPLATE_USER, Some("wt-busy")),
            ],
            vec!["wt-busy"],
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("still used by Beam machine(s)")
            && stderr.contains(FIRST_TEMPLATE_USER)
            && stderr.contains(SECOND_TEMPLATE_USER)
            && stderr.contains("those machines")
            && stderr.contains("nothing was removed"),
        "the refusal must name both machines: {stderr:?}"
    );
}

/// A removal Beam refuses keeps the template and prints today's masked words.
#[test]
fn keeps_the_template_when_beam_refuses_the_removal() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a refused removal",
        &["remove-template", "wt-keep"],
        world(
            Vec::new(),
            vec!["wt-keep"],
            vec![
                ("templateRmFails", Value::from("permission denied at 203.0.113.7")),
            ],
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("the beam command for removing template wt-keep exited 1")
            && !stderr.contains("203.0.113.7"),
        "the refusal must word Beam's refusal and mask the address: {stderr:?}"
    );
    // What: the world left after the failed removal.
    // Why:  the template must still be listed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    let templates = left
        .get("templates")
        .and_then(Value::as_object)
        .expect("the world left must hold a templates object");
    assert!(
        templates.contains_key("wt-keep"),
        "the template must still stand after Beam refused: {templates:?}"
    );
}

/// A removal that leaves the template listed says so and exits nonzero.
#[test]
fn refuses_when_the_template_stays_listed_after_removal() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a removal that leaves the template",
        &["remove-template", "wt-keep"],
        world(
            Vec::new(),
            vec!["wt-keep"],
            vec![("templateRmLeaves", Value::from(true))],
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("removing the Beam run-commit template wt-keep left it listed by Beam"),
        "the refusal must say the template stayed listed: {stderr:?}"
    );
}

/// A name mvm cannot accept is refused before any Beam call.
#[test]
fn refuses_a_name_mvm_cannot_have() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "an invalid template name",
        &["remove-template", INVALID_TEMPLATE_NAME],
        world(
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("invalid template name \"wt_bad\"")
            && stderr.contains("only letters, digits, and hyphens are allowed for Beam template names"),
        "the refusal must word the invalid name: {stderr:?}"
    );
}

/// A long worktree template name cut to Beam's template limit is removed.
#[test]
fn removes_a_long_worktree_template_name() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a long worktree template name",
        &["remove-template", WORKTREE_TEMPLATE_NAME],
        world(
            Vec::new(),
            vec![WORKTREE_TEMPLATE_NAME],
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        WORKTREE_TEMPLATE_NAME.len() > 20
            && WORKTREE_TEMPLATE_NAME.len() <= BEAM_TEMPLATE_NAME_MAX_CHARS,
        "the case must test a worktree template name longer than a machine name"
    );
    // What: the world left after the removal.
    // Why:  a template name longer than the machine limit must still be removed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert_eq!(
        left.get("templates"),
        Some(&Value::Object(serde_json::Map::new())),
        "the long template must be gone from Beam"
    );
}

/// A dev-tools template that is not listed is refused with today's remove-image advice.
#[test]
fn refuses_an_unlisted_devtools_template_name() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "an unlisted dev-tools template name",
        &["remove-template", DEVTOOLS_TEMPLATE_NAME],
        world(
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("the name is an mvm dev-tools template")
            && stderr.contains("mvm --backend beam remove-image"),
        "the refusal must point at remove-image: {stderr:?}"
    );
}

/// A listed dev-tools template is refused as not a run-commit template and left.
#[test]
fn refuses_a_listed_devtools_template() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a listed dev-tools template",
        &["remove-template", DEVTOOLS_TEMPLATE_NAME],
        world(
            Vec::new(),
            vec![DEVTOOLS_TEMPLATE_NAME],
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("is an mvm dev-tools template, not a run-commit template")
            && stderr.contains("mvm --backend beam remove-image"),
        "the refusal must point at remove-image: {stderr:?}"
    );
    // What: the world left after the refusal.
    // Why:  the dev-tools template must not be removed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    let templates = left
        .get("templates")
        .and_then(Value::as_object)
        .expect("the world left must hold a templates object");
    assert!(
        templates.contains_key(DEVTOOLS_TEMPLATE_NAME),
        "the dev-tools template must still stand: {templates:?}"
    );
}

/// A machine standing under the typed name is refused and named with destroy.
#[test]
fn refuses_a_machine_name_and_names_destroy() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a machine name instead of a template",
        &["remove-template", "dev"],
        world(
            vec![("mvm-dev", None)],
            Vec::new(),
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("machine named mvm-dev stands instead")
            && stderr.contains("mvm --backend beam destroy dev"),
        "the refusal must name the standing machine and destroy: {stderr:?}"
    );
}

/// A removal that never answers is ended at today's five-minute deadline with today's refusal.
#[test]
fn stops_a_removal_that_never_answers_at_the_deadline() {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  both programs start the same stuck stand-in and are timed alike.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: a world whose template removal never answers.
    // Why:  each program's five-minute deadline must end it with the same refusal.
    let world_value: Value = world(
        Vec::new(),
        vec!["wt-keep"],
        vec![("templateRmHangs", Value::from(true))],
    );
    let rust_sandbox: Sandbox =
        make_sandbox("mvm-beam-remove-template-hang-", world_value.clone());
    let ts_sandbox: Sandbox =
        make_sandbox("mvm-beam-remove-template-hang-ts-", world_value);
    // What: start both programs before waiting on either, timing the Rust one.
    // Why:  their deadlines run at the same time and the test waits one deadline, not two.
    let rust_started: Instant = Instant::now();
    let rust_child = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-keep"],
        &rust_sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the Rust program must start");
    let ts_child = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["remove-template", "wt-keep"],
        &ts_sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the TypeScript program must start");
    // What: the two programs' finished answers.
    // Why:  both children and their stuck stand-ins end at their deadlines before either wait returns.
    let rust_output: Output = rust_child
        .wait_with_output()
        .expect("the Rust program must finish");
    // What: how long the Rust program took to end its stuck removal.
    // Why:  a deadline shortened or widened must turn this case red.
    let rust_elapsed: u128 = rust_started.elapsed().as_millis();
    let ts_output: Output = ts_child
        .wait_with_output()
        .expect("the TypeScript program must finish");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer a stuck removal without starting Node"
    );
    assert!(
        (LEAST_HANGING_MILLIS..=MOST_HANGING_MILLIS).contains(&rust_elapsed),
        "the Rust program must end a stuck removal at today's deadline, but took {rust_elapsed} ms"
    );
    assert_eq!(
        (
            rust_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(rust_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned()
        ),
        (
            ts_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(ts_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned()
        ),
        "the two programs must answer a stuck removal alike"
    );
    assert_eq!(
        sorted_calls(rust_sandbox.state.as_path()),
        sorted_calls(ts_sandbox.state.as_path()),
        "both programs must ask Beam the same questions for a stuck removal"
    );
    assert_eq!(
        world_text(rust_sandbox.state.as_path()),
        world_text(ts_sandbox.state.as_path()),
        "both programs must leave the same stand-in world for a stuck removal"
    );
}
