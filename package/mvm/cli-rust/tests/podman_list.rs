//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend podman list`,
//!     over the Podman stand-in the TypeScript tests use,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers Podman's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before starting Podman when today's program reads provider records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman-list.test.ts: write the stand-in's world and run both programs with one environment.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that writes the stand-in's state.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and its state file.
use std::fs;
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and stream handles that start each program.
/// What:
///     `Command` describes one program to start,
///     `Output` holds what a finished child wrote,
///     and `Stdio` names how each stream is wired.
///     Their sibling `Child` is a still-running process.
/// Why:
///     Both programs run as real child processes and the hanging case starts both at once.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// Import the clock that times the hanging listing.
/// What:
///     `Instant` is a monotonic moment on this process's clock.
///     Its sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     The hanging case measures how long the Rust program waits before ending Podman.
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

/// Deadline both programs are given for a listing that never answers,
/// in milliseconds.
/// Why:
///     two seconds keeps the case quick while still proving the limit stops it.
const HANGING_DEADLINE_MS: &str = "2000";

/// Shortest a listing that never answers may run before the Rust program ends it:
/// three quarters of the configured two-second deadline,
/// chosen to catch the deadline not reaching the listing start.
const LEAST_HANGING_MILLIS: u128 = 1_500;

/// Longest the Rust program may take to end a listing that never answers:
/// four times the configured two-second deadline,
/// chosen to catch a deadline widened or missing while keeping the case bounded.
const MOST_HANGING_MILLIS: u128 = 8_000;

/// One case's disposable folder,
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
    /// The stand-in's state folder holding `state.json` and the call log.
    state: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_PODMAN_COMMAND` JSON array naming the Podman stand-in.
    podman_command: String,
}

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
/// ```
fn node_on_path() -> PathBuf {
    // What: the PATH value this test process carries.
    // Why:  Node and the stand-in's runtime are found there.
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        // What: this PATH folder's `node` candidate.
        // Why:  an executable regular file is the Node to start.
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    // What: `panic!` stops the test when no Node exists.
    // Why:  every case needs a real Node to run today's program.
    panic!("no executable node on PATH");
}

/// Build one container row in the stand-in state.
/// What:
///     `fn stand_in_container` builds one object with `Image`,
///     `Labels.mvm` set to true,
///     `Names` holding the full name and the reported `State`.
///     Its sibling is TypeScript's `FakeContainer` in `package/mvm/cli/src/fixture.fake-podman.ts`.
/// Why:
///     The stand-in prints these rows back as Podman's `ps --format json` answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInContainer = (name, state) => ({ Image: 'docker.io/library/ubuntu:26.04', Labels: { mvm: 'true' }, Names: [name], State: state });
/// ```
fn stand_in_container(
    name: &str,
    state: &str,
) -> Value {
    // What: the labels the stand-in's `label=mvm=true` filter reads.
    // Why:  only containers carrying this label reach the ps answer.
    let mut labels = serde_json::Map::new();
    labels.insert("mvm".to_owned(), Value::from("true"));
    // What: the row itself.
    // Why:  mvm reads its name and state from these fields.
    let mut container = serde_json::Map::new();
    container.insert(
        "Image".to_owned(),
        Value::from("docker.io/library/ubuntu:26.04"),
    );
    container.insert("Labels".to_owned(), Value::Object(labels));
    container.insert("Names".to_owned(), Value::Array(vec![Value::from(name)]));
    container.insert("State".to_owned(), Value::from(state));
    return Value::Object(container);
}

/// Build the stand-in state file's JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = (containers) => ({ builds: [], containers, images: [] });
/// ```
fn stand_in_state(containers: Vec<Value>) -> Value {
    // What: the root object the stand-in expects.
    // Why:  a state file missing any empty array is ignored by the stand-in.
    let mut root = serde_json::Map::new();
    root.insert("builds".to_owned(), Value::Array(Vec::new()));
    root.insert("containers".to_owned(), Value::Array(containers));
    root.insert("images".to_owned(), Value::Array(Vec::new()));
    return Value::Object(root);
}

/// Build a sandbox with a trap `node` and the chosen stand-in state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, containers, leading, node) => ({ root, home, bin, state, podmanCommand });
/// ```
fn make_sandbox(
    prefix: &str,
    containers: Vec<Value>,
    leading: &[&str],
    node: &Path,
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
    // What: the state folder holding the stand-in's state.
    // Why:  `MVM_FAKE_PODMAN_DIR` names this folder to the stand-in.
    let state: PathBuf = root.path().join("podman-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    // What: the provider-record folder this case may fill or leave absent.
    // Why:  no test reads or writes the real account folder.
    let records: PathBuf = root.path().join("provider-records");
    fs::write(
        state.join("state.json").as_path(),
        stand_in_state(containers).to_string(),
    )
    .expect("the state file must be writable");
    // What: the marker files the trap `node` writes.
    // Why:  their presence proves the Rust program started Node instead of answering.
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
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
    // What: the stand-in script's path.
    // Why:  both programs start the same stand-in through `MVM_PODMAN_COMMAND`.
    let stand_in: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/fixture.fake-podman.ts");
    // What: the fixture command words: Node,
    // the stand-in script and any leading words that make the stand-in fail.
    // Why:  the stand-in runs its own `run` over the command line after Node and this script.
    let mut words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    for word in leading {
        words.push((*word).to_owned());
    }
    // What: the JSON array naming the runtime and the stand-in script.
    // Why:  today's `podmanCommand` reads exactly this variable.
    let encoded: String =
        serde_json::to_string(&words).expect("the stand-in command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        node_marker,
        node_args,
        podman_command: encoded,
    };
}

/// Build the command that runs one of the two programs.
/// What:
///     `fn program_command` gives `program` and its leading `words` the call's
///     arguments and the environment both programs read.
///     Its sibling is the TypeScript `runCli` test helper.
/// Why:
///     Both programs must see the same HOME,
///     PATH,
///     stand-in command,
///     state folder and extra variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, extraEnv) => spawn(program, [...words, '--backend', 'podman', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Command {
    // What: the command builder for the chosen program.
    // Why:  each caller adds its own leading words and shared environment.
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "podman"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_PODMAN_COMMAND", sandbox.podman_command.as_str());
    command.env("MVM_FAKE_PODMAN_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

/// Run both programs over one sandbox and assert the Rust one prints the same bytes and status without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, sandbox) => { const rust = runRust(); expectNoNode(); const ts = runTs(); expect(rust).toEqual(ts); };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  the direct run and the stand-in need their absolute paths.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    // What: the Rust program's answer.
    // Why:  it must print today's lines without starting Node.
    let rust_output: Output = program_command(Path::new(BIN), &[], args, sandbox, extra_env)
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    // What: today's TypeScript program's answer over the same sandbox.
    // Why:  the two answers must match byte for byte.
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        sandbox,
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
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
}

/// No container prints today's empty-listing line and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints no VMs found for an empty listing', () => { checkBoth('no machine', ['list'], sandbox([])); });
/// ```
#[test]
fn answers_no_machine() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-podman-list-empty-", Vec::new(), &[], node.as_path());
    check_both("no machine", &["list"], &sandbox, &[]);
}

/// Several containers print today's rows in the stand-in's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints several containers', () => { checkBoth('several containers', ['list'], sandbox([...])); });
/// ```
#[test]
fn answers_several_machines() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-several-",
        vec![
            stand_in_container("mvm-yd-01", "running"),
            stand_in_container("mvm-yd-02", "stopped"),
        ],
        &[],
        node.as_path(),
    );
    check_both("several containers", &["list"], &sandbox, &[]);
}

/// A container of somebody else is not listed at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops a foreign container', () => { checkBoth('a container of somebody else', ['list'], sandbox([container('other-01')])); });
/// ```
#[test]
fn answers_container_of_somebody_else() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-foreign-",
        vec![stand_in_container("other-01", "running")],
        &[],
        node.as_path(),
    );
    check_both("a container of somebody else", &["list"], &sandbox, &[]);
}

/// A foreign container beside an owned one is dropped and the owned row shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops a foreign container beside an owned one', () => { checkBoth('foreign beside owned', ['list'], sandbox([...])); });
/// ```
#[test]
fn answers_owned_container_beside_a_foreign_one() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-mixed-",
        vec![
            stand_in_container("mvm-yd-01", "running"),
            stand_in_container("other-01", "running"),
        ],
        &[],
        node.as_path(),
    );
    check_both(
        "a foreign container beside an owned one",
        &["list"],
        &sandbox,
        &[],
    );
}

/// `--prefix` shows one round's containers and counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('filters by prefix and counts the others', () => { checkBoth('prefix', ['list', '--prefix', 'yd-'], sandbox([...])); });
/// ```
#[test]
fn answers_only_the_prefix_machines_and_counts_the_rest() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-prefix-",
        vec![
            stand_in_container("mvm-yd-01", "running"),
            stand_in_container("mvm-ze-02", "running"),
        ],
        &[],
        node.as_path(),
    );
    check_both("prefix filter", &["list", "--prefix", "yd-"], &sandbox, &[]);
}

/// The hidden `ls` alias prints the same listing as `list`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers ls like list', () => { checkBoth('ls alias', ['ls'], sandbox([container('mvm-yd-01')])); });
/// ```
#[test]
fn answers_the_ls_alias_like_list() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-ls-",
        vec![stand_in_container("mvm-yd-01", "running")],
        &[],
        node.as_path(),
    );
    check_both("ls alias", &["ls"], &sandbox, &[]);
}

/// An empty `--prefix` is refused after Podman answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an empty prefix', () => { checkBoth('empty prefix', ['list', '--prefix', ''], sandbox([])); });
/// ```
#[test]
fn refuses_an_empty_prefix() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-empty-prefix-",
        Vec::new(),
        &[],
        node.as_path(),
    );
    check_both("empty prefix", &["list", "--prefix", ""], &sandbox, &[]);
}

/// An answer that is not JSON prints mvm's own sentence,
/// exits one and asks Podman once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports no JSON in mvm words', () => { ... write a stand-in printing 'not json\n' ... expect(rust.stderr).toBe('mvm: podman ps printed no JSON: not json\n'); });
/// ```
#[test]
fn answers_an_answer_that_is_no_json() {
    let node: PathBuf = node_on_path();
    let mut sandbox: Sandbox =
        make_sandbox("mvm-podman-list-no-json-", Vec::new(), &[], node.as_path());
    // What: a small executable that records its call and prints text which is not JSON.
    // Why:  the fixture stand-in always prints JSON, so this case needs its own stand-in.
    let script: PathBuf = sandbox.bin.join("podman-no-json");
    let calls: PathBuf = sandbox.state.join("no-json-calls");
    fs::write(
        script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'called\\n' >> \"{}\"\nprintf 'not json\\n'\n",
            calls.display()
        ),
    )
    .expect("the no-JSON stand-in must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the no-JSON stand-in must be executable");
    sandbox.podman_command =
        serde_json::to_string(&[script.to_str().expect("the script path must be UTF-8")])
            .expect("the no-JSON command must encode as JSON");
    // What: the Rust program's answer with the trap Node on PATH.
    // Why:  it must pin mvm's sentence without starting Node.
    let output: Output = program_command(Path::new(BIN), &[], &["list"], &sandbox, &[])
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer no JSON without starting Node"
    );
    assert_eq!(output.status.code(), Some(1), "no JSON must exit one");
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        "",
        "no JSON must print nothing on standard output"
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "mvm: podman ps printed no JSON: not json\n",
        "no JSON must print mvm's own sentence"
    );
    // What: how many times the stand-in recorded a call.
    // Why:  a hand-over after the answer would ask Podman a second time.
    let call_log: String =
        fs::read_to_string(calls.as_path()).expect("the stand-in must have recorded its call");
    assert_eq!(call_log.lines().count(), 1, "Podman must be asked once");
}

/// A failing listing command keeps today's error words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a failing command', () => { checkBoth('failing command', ['list'], sandbox empty with leading ['image','rm','unknown']); });
/// ```
#[test]
fn answers_a_failing_command() {
    let node: PathBuf = node_on_path();
    // What: leading words that make the stand-in answer nonzero on stderr.
    // Why:  today's fixture already refuses an unknown image removal with status one.
    let leading: &[&str] = &["image", "rm", "unknown"];
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-failing-",
        Vec::new(),
        leading,
        node.as_path(),
    );
    check_both("a failing command", &["list"], &sandbox, &[]);
}

/// A long failed answer is quoted by its beginning and end,
/// not whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('quotes a long failed answer by its ends', () => { ... write a stand-in printing a long failing answer ... checkBoth(...); });
/// ```
#[test]
fn quotes_a_long_failed_answer_by_its_ends() {
    let node: PathBuf = node_on_path();
    let mut sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-long-failure-",
        Vec::new(),
        &[],
        node.as_path(),
    );
    // What: a stand-in script that prints ten thousand filler characters between two words and exits one.
    // Why:  the message must keep both ends and say how much it left out.
    let script: PathBuf = sandbox.bin.join("podman-long-failure");
    fs::write(
        script.as_path(),
        "process.stderr.write(`START ${\"a\".repeat(10000)} FINISH\\n`);\nprocess.exitCode = 1;\n",
    )
    .expect("the long-failure stand-in must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the long-failure stand-in must be executable");
    sandbox.podman_command = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        script.to_str().expect("the script path must be UTF-8"),
    ])
    .expect("the long-failure command must encode as JSON");
    check_both("a long failing answer", &["list"], &sandbox, &[]);
}

/// A listing command that never answers is ended at its deadline with today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends a hanging listing at the deadline', () => { run both concurrently; expect same timeout answer; });
/// ```
#[test]
fn answers_a_listing_that_never_answers() {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  both programs start the same hanging stand-in and are timed alike.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: a sandbox whose stand-in pauses far past the deadline before answering.
    // Why:  each program's sixty-second deadline ends it with the same timeout sentence.
    let sandbox: Sandbox = make_sandbox("mvm-podman-list-hang-", Vec::new(), &[], node.as_path());
    // What: the pause the stand-in reads and the listing deadline both programs get.
    // Why:  the stand-in pauses far past the configured two-second deadline.
    let extra_env: &[(&str, &str)] = &[
        ("MVM_STAND_IN_PAUSE_MS", "120000"),
        ("MVM_PODMAN_LIST_TIMEOUT_MS", HANGING_DEADLINE_MS),
    ];
    // What: start both programs before waiting on either, timing the Rust one.
    // Why:  their deadlines run at the same time, and the Rust program must keep today's sixty seconds.
    let rust_started: Instant = Instant::now();
    let rust_child = program_command(Path::new(BIN), &[], &["list"], &sandbox, extra_env)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the Rust program must start");
    let ts_child = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["list"],
        &sandbox,
        extra_env,
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the TypeScript program must start");
    // What: the two programs' finished answers.
    // Why:  both children and their hanging stand-ins end at their deadlines before either wait returns.
    let rust_output: Output = wait_bounded(rust_child, MOST_HANGING_MILLIS);
    // What: how long the Rust program took to end its hanging listing.
    // Why:  a deadline shortened or widened must turn this case red.
    let rust_elapsed: u128 = rust_started.elapsed().as_millis();
    let ts_output: Output = wait_bounded(ts_child, MOST_HANGING_MILLIS);
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer a hanging listing without starting Node"
    );
    assert!(
        (LEAST_HANGING_MILLIS..=MOST_HANGING_MILLIS).contains(&rust_elapsed),
        "the Rust program must end a hanging listing at today's deadline, but took {rust_elapsed} ms"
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
        "the two programs must answer a hanging listing alike"
    );
}

/// Version number `isProviderRecord` accepts,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
const PROVIDER_RECORD_VERSION: i64 = 1;

/// Index of the start-time field after the process name in `/proc/<pid>/stat`,
/// copied from `PROCESS_START_FIELD_INDEX` in `package/mvm/cli/src/backend/process-owner.ts:24`.
const PROCESS_START_FIELD_INDEX: usize = 19;

/// One made-up provider record a case writes into its own records folder.
/// What:
///     These fields are the ones a listing and a sweep read,
///     with absent optional fields left out of the JSON object.
///     Their sibling is the TypeScript `ProviderRecord` type.
/// Why:
///     Each case needs one record with chosen provider,
/// computer,
/// owner and worktree.
struct TestRecord<'a> {
    /// Machine name without mvm's prefix,
    /// also the record file's stem.
    name: &'a str,
    /// Provider the record names.
    provider: &'a str,
    /// Owner word,
    /// or nothing for a machine a person made.
    owner: Option<&'a str>,
    /// Mark of the computer the record was written on.
    computer: Option<&'a str>,
    /// Worktree words the record names.
    worktree: Option<&'a str>,
    /// Process number of the record's owner.
    pid: u32,
    /// Start field of the owner process.
    process_start: &'a str,
    /// PID namespace link of the owner process.
    process_namespace: Option<&'a str>,
}

/// Write one made-up provider record into the sandbox's own records folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeTestRecord = (sandbox, record) => { mkdirSync(sandbox.records); writeFileSync(join(sandbox.records, `${record.name}.json`), JSON.stringify(plain)); };
/// ```
fn write_test_record(
    sandbox: &Sandbox,
    record: &TestRecord<'_>,
) {
    // What: create the case's own record folder before writing into it.
    // Why:  no test touches the account's real provider-record folder.
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the sandbox provider-record folder must be creatable");
    // What: the JSON object with every required record field.
    // Why:  today's `isProviderRecord` accepts only a record with these fields.
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(PROVIDER_RECORD_VERSION));
    object.insert("name".to_owned(), Value::from(record.name));
    object.insert("provider".to_owned(), Value::from(record.provider));
    object.insert("state".to_owned(), Value::from("ready"));
    object.insert("attempt".to_owned(), Value::from("attempt-1"));
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00+00:00"),
    );
    object.insert("pid".to_owned(), Value::from(record.pid));
    object.insert("processStart".to_owned(), Value::from(record.process_start));
    if let Some(owner) = record.owner {
        object.insert("owner".to_owned(), Value::from(owner));
    }
    if let Some(computer) = record.computer {
        object.insert("computer".to_owned(), Value::from(computer));
    }
    if let Some(worktree) = record.worktree {
        object.insert("worktree".to_owned(), Value::from(worktree));
    }
    if let Some(process_namespace) = record.process_namespace {
        object.insert(
            "processNamespace".to_owned(),
            Value::from(process_namespace),
        );
    }
    // What: the record file's path, `<name>.json` inside the case's folder.
    // Why:  today's record store reads every `.json` file in its folder.
    let path: PathBuf = sandbox.records.join(format!("{}.json", record.name));
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the test record must be writable");
}

/// Read this computer's mark as `computerMark` reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const computerMark = () => trim(readFileSync('/etc/machine-id')) || trim(readFileSync('/proc/sys/kernel/hostname'));
/// ```
fn computer_mark() -> String {
    // What: the trimmed text of `/etc/machine-id`, when readable and non-empty.
    // Why:  today's `computerMark` prefers this file.
    if let Ok(bytes) = fs::read("/etc/machine-id") {
        let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
        let trimmed: String = text.trim().to_owned();
        if !trimmed.is_empty() {
            return trimmed;
        }
    }
    // What: the trimmed kernel host name, today's fallback when no machine id is read.
    // Why:  a machine without `/etc/machine-id` gets its host name as the mark.
    let bytes: Vec<u8> =
        fs::read("/proc/sys/kernel/hostname").expect("this Unix host must name itself");
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    return text.trim().to_owned();
}

/// Read one process's start field from `/proc/<pid>/stat` as `readProcessStart` reads it.
/// What:
///     The text after the last `)` is trimmed,
/// split on single spaces,
///     and its field at `PROCESS_START_FIELD_INDEX` is answered.
/// Why:
///     A living owner record must carry this exact field for today's liveness check.
fn process_start_of(pid: u32) -> String {
    // What: the whole stat line of the chosen process.
    // Why:  the start field is one field inside it.
    let text: String = fs::read_to_string(format!("/proc/{pid}/stat"))
        .expect("the process stat line must be readable");
    // What: byte position of the last `)`, the end of the parenthesized command name.
    // Why:  the command name may hold spaces and parentheses.
    let close: usize = text
        .rfind(')')
        .expect("a process stat line must close its command name");
    // What: the fields after the command name, starting at field 3.
    // Why:  the start field stands at index 19 among them.
    let fields: Vec<&str> = text[close + 2..].trim().split(' ').collect();
    return fields
        .get(PROCESS_START_FIELD_INDEX)
        .copied()
        .expect("the stat line must hold its start field")
        .to_owned();
}

/// Read one process's PID namespace link as `readProcessNamespace` reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaceOf = (pid) => readlinkSync(`/proc/${pid}/ns/pid`);
/// ```
fn process_namespace_of(pid: u32) -> String {
    return fs::read_link(format!("/proc/{pid}/ns/pid"))
        .expect("the process PID namespace link must be readable")
        .to_string_lossy()
        .into_owned();
}

/// Start and reap one short process and answer its process number.
/// What:
///     The returned number named a process that ended before this function answered.
/// Why:
///     A record whose owner has ended starts a sweep worker in today's program.
fn ended_process_number() -> u32 {
    // What: the short shell process this helper starts and waits for.
    // Why:  its number is a real process number that no live process holds now.
    let mut child = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .spawn()
        .expect("the short helper process must start");
    // What: the number the operating system gave that helper.
    // Why:  the record names it as its owner.
    let pid: u32 = child.id();
    let status = child.wait().expect("the short helper process must end");
    assert!(status.success(), "the short helper process must exit zero");
    return pid;
}

/// Run the Rust program over a prepared sandbox and require a hand-over before Podman.
/// What:
///     `fn expect_handover_before_podman` starts the Rust program with the trap `node` on `PATH`
///     and asserts the trap ran and no Podman call was recorded.
///     Its sibling is `check_both`,
/// which requires an answer without Node.
/// Why:
///     The hand-over cases must reach Node without asking Podman first.
fn expect_handover_before_podman(
    name: &str,
    sandbox: &Sandbox,
) -> Output {
    // What: the Rust program's whole run with the trap Node on PATH.
    // Why:  the trap's status and marker show the call was handed over.
    let output: Output = program_command(Path::new(BIN), &[], &["list"], sandbox, &[])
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
    return output;
}

/// A Podman record's worktree prints beside the listed container it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the worktree a Podman record names beside its machine', () => { ... });
/// ```
#[test]
fn prints_the_worktree_a_podman_record_names_beside_its_machine() {
    // What: a process that lives while the two programs run, for required record fields.
    // Why:  the record has no owner, so only its shape and worktree are read.
    let node: PathBuf = node_on_path();
    let pid: u32 = std::process::id();
    let start: String = process_start_of(pid);
    let namespace: String = process_namespace_of(pid);
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-worktree-",
        vec![stand_in_container("mvm-yd-01", "running")],
        &[],
        node.as_path(),
    );
    write_test_record(
        &sandbox,
        &TestRecord {
            name: "yd-01",
            provider: "podman",
            owner: None,
            computer: None,
            worktree: Some("wt-0123456789ab"),
            pid,
            process_start: start.as_str(),
            process_namespace: Some(namespace.as_str()),
        },
    );
    check_both("Podman record worktree", &["list"], &sandbox, &[]);
}

/// A run-owned record of another provider starts no sweep and does not hand over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores a record of another provider', () => { ... });
/// ```
#[test]
fn ignores_a_podman_listing_record_of_another_provider() {
    // What: this computer's mark and a process that has ended.
    // Why:  only the provider filter keeps this dead owner from handing over.
    let node: PathBuf = node_on_path();
    let mark: String = computer_mark();
    let pid: u32 = std::process::id();
    let namespace: String = process_namespace_of(pid);
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-other-provider-",
        vec![stand_in_container("mvm-yd-01", "running")],
        &[],
        node.as_path(),
    );
    write_test_record(
        &sandbox,
        &TestRecord {
            name: "other-01",
            provider: "beam",
            owner: Some("run"),
            computer: Some(mark.as_str()),
            worktree: None,
            pid: ended_process_number(),
            process_start: "0",
            process_namespace: Some(namespace.as_str()),
        },
    );
    check_both("a record of another provider", &["list"], &sandbox, &[]);
}

/// A Podman run-owned record whose owner has ended hands over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before podman when a run-owned owner has ended', () => { ... });
/// ```
#[test]
fn hands_over_before_podman_when_a_podman_run_owned_owner_has_ended() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started before any Podman call.
    let node: PathBuf = node_on_path();
    let mark: String = computer_mark();
    let pid: u32 = std::process::id();
    let namespace: String = process_namespace_of(pid);
    // What: a sandbox whose own records folder holds one Podman record with an ended owner.
    // Why:  today's sweep starts a background worker for this record.
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-owner-ended-",
        Vec::new(),
        &[],
        node.as_path(),
    );
    write_test_record(
        &sandbox,
        &TestRecord {
            name: "run-01",
            provider: "podman",
            owner: Some("run"),
            computer: Some(mark.as_str()),
            worktree: None,
            pid: ended_process_number(),
            process_start: "0",
            process_namespace: Some(namespace.as_str()),
        },
    );
    expect_handover_before_podman("an ended Podman owner", &sandbox);
}

/// A waiting line of Podman hands over before anything is printed or Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before podman when a sweep line waits', () => { ... });
/// ```
#[test]
fn hands_over_before_podman_when_a_podman_sweep_line_waits() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started before any Podman call.
    let node: PathBuf = node_on_path();
    // What: a sandbox holding one pending line for provider `podman`.
    // Why:  today's program prints that line and this program must not print it first.
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-line-podman-",
        Vec::new(),
        &[],
        node.as_path(),
    );
    let messages: PathBuf = sandbox.records.join("run-sweep-messages");
    fs::create_dir_all(messages.as_path()).expect("the message folder must be creatable");
    fs::write(
        messages.join("podman.standin.txt").as_path(),
        "an earlier Podman sweep line\n",
    )
    .expect("the pending sweep line must be writable");
    let output: Output = expect_handover_before_podman("a waiting Podman sweep line", &sandbox);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !stdout.contains("an earlier Podman sweep line")
            && !stderr.contains("an earlier Podman sweep line"),
        "the Rust program must print no waiting line before handing over: stdout={stdout:?} stderr={stderr:?}"
    );
}

/// A waiting line of Beam is ignored by a Podman listing and it answers beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers beside a waiting beam line', () => { checkBoth('waiting beam line', ['list'], sandbox); });
/// ```
#[test]
fn answers_beside_a_waiting_sweep_line_of_another_provider() {
    // What: a sandbox holding one pending line for provider `beam`.
    // Why:  the provider word decides whether a waiting line belongs to this listing.
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-list-line-beam-",
        vec![stand_in_container("mvm-yd-01", "running")],
        &[],
        node.as_path(),
    );
    let messages: PathBuf = sandbox.records.join("run-sweep-messages");
    fs::create_dir_all(messages.as_path()).expect("the message folder must be creatable");
    fs::write(
        messages.join("beam.standin.txt").as_path(),
        "an earlier Beam sweep line\n",
    )
    .expect("the pending sweep line must be writable");
    check_both("a waiting Beam sweep line", &["list"], &sandbox, &[]);
}

/// Wait for one started program,
/// ending it when the test's own bound passes.
/// What:
///     `wait_bounded` waits for `child` until `bound_millis` passes,
///     kills it and panics if it is still running,
///     and answers its streams and status.
/// Why:
///     A program that ignores its limit must fail the deadline case red at the test's own bound
///     instead of hanging the suite.
fn wait_bounded(
    mut child: std::process::Child,
    bound_millis: u128,
) -> Output {
    let deadline = Instant::now() + std::time::Duration::from_millis(bound_millis as u64);
    while Instant::now() < deadline {
        if child
            .try_wait()
            .expect("the program state must be readable")
            .is_some()
        {
            return child
                .wait_with_output()
                .expect("the program answer must be readable");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("the program did not end within {bound_millis} ms");
}
