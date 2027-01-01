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

/// Shortest a listing that never answers may run before the Rust program ends it:
/// half of today's sixty-second deadline in `package/mvm/cli/src/backend/podman/lifecycle.ts:55`,
/// chosen to catch a deadline shortened to a second or so.
const LEAST_HANGING_MILLIS: u128 = 30_000;

/// Longest the Rust program may take to end a listing that never answers:
/// twice today's sixty-second deadline,
/// chosen to catch a deadline widened or missing while keeping the case bounded.
const MOST_HANGING_MILLIS: u128 = 120_000;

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
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command;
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
    // What: the variable the stand-in reads to wait before listing.
    // Why:  two minutes exceeds today's sixty-second deadline.
    let extra_env: &[(&str, &str)] = &[("MVM_STAND_IN_PAUSE_MS", "120000")];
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
    let rust_output: Output = rust_child
        .wait_with_output()
        .expect("the Rust program must finish");
    // What: how long the Rust program took to end its hanging listing.
    // Why:  a deadline shortened or widened must turn this case red.
    let rust_elapsed: u128 = rust_started.elapsed().as_millis();
    let ts_output: Output = ts_child
        .wait_with_output()
        .expect("the TypeScript program must finish");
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

/// Provider records make today's program read them before and beside the listing,
/// so the Rust program hands the call over before starting Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before starting podman when provider records exist', () => { expect(nodeStarted); expect(noPodmanCalls); });
/// ```
#[test]
fn hands_over_before_starting_podman_when_provider_records_exist() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started.
    let node: PathBuf = node_on_path();
    // What: a sandbox with an existing provider-records folder.
    // Why:  today's program reads that folder for the sweep and the worktree map.
    let sandbox: Sandbox =
        make_sandbox("mvm-podman-list-records-", Vec::new(), &[], node.as_path());
    fs::create_dir_all(
        sandbox
            .home
            .join(".local/share/mvm/provider-records")
            .as_path(),
    )
    .expect("the provider-records folder must be creatable");
    // What: run the Rust program with the trap Node on PATH.
    // Why:  a hand-over must reach Node without asking Podman first.
    let output: Output = program_command(Path::new(BIN), &[], &["list"], &sandbox, &[])
        .output()
        .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand over to Node"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node when provider records exist"
    );
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "the Rust program must not start Podman before handing over"
    );
}
