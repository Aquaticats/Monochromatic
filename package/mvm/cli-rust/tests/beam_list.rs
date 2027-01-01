//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam list`,
//!     over the Beam stand-in the TypeScript tests use,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers Beam's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before starting Beam when a sweep line waits,
//!     a run-owned record's owner has ended,
//!     or the provider-record folder or one record is not the plain case it knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-list.test.ts: write the stand-in's world and run both programs with one environment.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Import the filesystem calls that build the sandbox and its world file.
use std::fs;
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import `symlink` to build a record-folder path that cannot be read.
/// What:
///     `symlink` creates a symbolic link at a chosen path.
///     Its sibling `hard_link` creates another name for one existing file.
/// Why:
///     A loop through itself fails for root too,
/// so the unreadable-folder case runs on any account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;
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
///     The hanging case measures how long the Rust program waits before ending Beam.
use std::time::Instant;

/// Import the number of bytes each stream keeps from a started program.
/// What:
///     `STEP_OUTPUT_LIMIT` is the most bytes of one stream the shared runner keeps,
///     the last ones.
///     Its sibling is the whole-stream capture today's TypeScript program uses.
/// Why:
///     The long-answer case builds an answer just past this limit to check it is refused,
/// not shortened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STEP_OUTPUT_LIMIT } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT;
/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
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
/// half of today's sixty-second deadline in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`,
/// chosen to catch a deadline shortened to a second or so.
const LEAST_HANGING_MILLIS: u128 = 30_000;

/// Longest the Rust program may take to end a listing that never answers:
/// twice today's sixty-second deadline,
/// chosen to catch a deadline widened or missing while keeping the case bounded.
const MOST_HANGING_MILLIS: u128 = 120_000;

/// One case's disposable folder,
/// its world and the trap `node`.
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
///     `status` and a `spec` carrying `cpu` in millicores,
///     `memory` in MiB and `cpu_tier`.
///     Its sibling is the stand-in's own typed `StandInMachine` in TypeScript.
/// Why:
///     The stand-in prints these records back as `beam vm list --json` answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInMachine = (name, vcpus, memoryGiB, status) => ({ name, status, spec: { cpu: vcpus * 1000, memory: memoryGiB * 1024, cpu_tier: 'spot' } });
/// ```
fn stand_in_machine(
    name: &str,
    vcpus: i64,
    memory_gib: i64,
    status: &str,
) -> Value {
    // What: the spec block holding the numbers mvm reads.
    // Why:  the stand-in copies the record unchanged into its JSON list.
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(vcpus * 1_000));
    spec.insert("memory".to_owned(), Value::from(memory_gib * 1_024));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    // What: the machine record itself.
    // Why:  the stand-in's `vm list` prints every world record in order.
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("status".to_owned(), Value::from(status));
    record.insert("spec".to_owned(), Value::Object(spec));
    return Value::Object(record);
}

/// Build one stand-in world from machine records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (machines) => ({ machines });
/// ```
fn world(machines: Vec<(&str, Value)>) -> Value {
    // What: the map from full machine name to record.
    // Why:  the stand-in keys its world machines by their names.
    let mut machine_map = serde_json::Map::new();
    for (name, machine) in machines {
        machine_map.insert(name.to_owned(), machine);
    }
    // What: the world object holding the machines map.
    // Why:  the stand-in reads `world.json` with a top-level `machines` field.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machine_map));
    return Value::Object(root);
}

/// Add one field to a built world object.
/// What:
///     `fn with_field` puts a named JSON value beside `machines`.
///     Its sibling is building every possible field in `world` itself.
/// Why:
///     Each failure scenario adds only the one scenario field it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withField = (value, key, field) => ({ ...value, [key]: field });
/// ```
fn with_field(
    mut value: Value,
    key: &str,
    field: Value,
) -> Value {
    // What: the world's top-level object, borrowed mutably to add one field.
    // Why:  a built world always has a top-level object.
    let object = value
        .as_object_mut()
        .expect("a built world is always an object");
    object.insert(key.to_owned(), field);
    return value;
}

/// Build a sandbox with a trap `node` and the chosen world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, worldValue) => ({ root, home, bin, state });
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
    // What: the provider-record folder this case may fill or leave absent.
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
/// What:
///     `fn program_command` gives `program` and its leading `words` the call's
///     arguments and the environment both programs read.
///     Its sibling is the TypeScript `runCli` test helper.
/// Why:
///     Both programs must see the same HOME,
///     PATH,
///     stand-in command and world folder.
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
    return command;
}

/// Run both programs over one world and assert the Rust one prints the same bytes and status without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, worldValue) => { const rust = runRust(); expectNoNode(); const ts = runTs(); expect(rust).toEqual(ts); };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    world_value: Value,
) {
    // What: `leave_as_it_is` is the preparation of a case whose records folder needs no change.
    // Why:  every other case shares this comparison through one preparation step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkBothPrepared(name, args, worldValue, () => {});
    // ```
    check_both_prepared(name, args, world_value, &leave_as_it_is);
}

/// Leave a case's provider-record folder as `make_sandbox` made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaveAsItIs = (_sandbox: Sandbox) => {};
/// ```
fn leave_as_it_is(_sandbox: &Sandbox) {}

/// Run both programs over one world after one case prepares its provider-record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBothPrepared = (name, args, worldValue, prepare) => { ... };
/// ```
fn check_both_prepared(
    name: &str,
    args: &[&str],
    world_value: Value,
    prepare: &dyn Fn(&Sandbox),
) {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  the direct run and the stand-in need their absolute paths.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    // What: the sandbox holding this case's world and trap Node.
    // Why:  every case gets its own home and state folder.
    let sandbox: Sandbox = make_sandbox("mvm-beam-list-", world_value);
    prepare(&sandbox);
    // What: the Rust program's answer.
    // Why:  it must print today's lines without starting Node.
    let rust_output: Output = program_command(Path::new(BIN), &[], args, &sandbox, node.as_path())
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    // What: today's TypeScript program's answer over the same world.
    // Why:  the two answers must match byte for byte.
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &sandbox,
        node.as_path(),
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

/// No machine prints today's empty-listing line and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints no VMs found for an empty world', () => { checkBoth('no machine', ['list'], world([])); });
/// ```
#[test]
fn answers_no_machine() {
    check_both("no machine", &["list"], world(Vec::new()));
}

/// Several machines print today's rows in the stand-in's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints several machines', () => { checkBoth('several machines', ['list'], world([...])); });
/// ```
#[test]
fn answers_several_machines() {
    check_both(
        "several machines",
        &["list"],
        world(vec![
            ("mvm-yd-01", stand_in_machine("mvm-yd-01", 4, 8, "running")),
            ("mvm-yd-02", stand_in_machine("mvm-yd-02", 2, 4, "stopped")),
        ]),
    );
}

/// A machine of somebody else is not listed at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops a foreign machine', () => { checkBoth('a machine of somebody else', ['list'], world([['other-01', machine]])); });
/// ```
#[test]
fn answers_machine_of_somebody_else() {
    check_both(
        "a machine of somebody else",
        &["list"],
        world(vec![(
            "other-01",
            stand_in_machine("other-01", 2, 4, "running"),
        )]),
    );
}

/// A foreign machine beside an owned one is dropped and the owned rows show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops a foreign machine beside an owned one', () => { checkBoth('foreign beside owned', ['list'], world([...])); });
/// ```
#[test]
fn answers_owned_machines_beside_a_foreign_one() {
    check_both(
        "a foreign machine beside an owned one",
        &["list"],
        world(vec![
            ("mvm-yd-01", stand_in_machine("mvm-yd-01", 4, 8, "running")),
            ("other-01", stand_in_machine("other-01", 2, 4, "running")),
            ("mvm-yd-02", stand_in_machine("mvm-yd-02", 1, 2, "stopped")),
        ]),
    );
}

/// `--prefix` shows one round's machines and counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('filters by prefix and counts the others', () => { checkBoth('prefix', ['list', '--prefix', 'yd-'], world([...])); });
/// ```
#[test]
fn answers_only_the_prefix_machines_and_counts_the_rest() {
    check_both(
        "prefix filter",
        &["list", "--prefix", "yd-"],
        world(vec![
            ("mvm-yd-01", stand_in_machine("mvm-yd-01", 4, 8, "running")),
            ("mvm-ze-02", stand_in_machine("mvm-ze-02", 2, 4, "running")),
        ]),
    );
}

/// `--prefix` matching no machine says so in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints no VM begins the prefix', () => { checkBoth('no prefix match', ['list', '--prefix', 'yd-'], world([...])); });
/// ```
#[test]
fn answers_no_machine_begins_the_prefix() {
    check_both(
        "prefix with no match",
        &["list", "--prefix", "yd-"],
        world(vec![(
            "mvm-ze-02",
            stand_in_machine("mvm-ze-02", 2, 4, "running"),
        )]),
    );
}

/// An empty `--prefix` is refused after Beam answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an empty prefix', () => { checkBoth('empty prefix', ['list', '--prefix', ''], world([])); });
/// ```
#[test]
fn refuses_an_empty_prefix() {
    check_both("empty prefix", &["list", "--prefix", ""], world(Vec::new()));
}

/// The hidden `ls` alias prints the same listing as `list`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers ls like list', () => { checkBoth('ls alias', ['ls'], world([...])); });
/// ```
#[test]
fn answers_the_ls_alias_like_list() {
    check_both(
        "ls alias",
        &["ls"],
        world(vec![(
            "mvm-yd-01",
            stand_in_machine("mvm-yd-01", 4, 8, "running"),
        )]),
    );
}

/// An incomplete listing prints its readable rows and exits one with today's summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('shows readable rows and fails on a broken row', () => { checkBoth('incomplete listing', ['list'], worldWithBrokenRow); });
/// ```
#[test]
fn reports_an_incomplete_listing() {
    // What: a broken row without a name, beside one readable owned machine.
    // Why:  today's program prints the owned machine and then fails with the summary.
    let mut broken = serde_json::Map::new();
    broken.insert("id".to_owned(), Value::from("vm-secret-0123456789abcdef"));
    broken.insert("status".to_owned(), Value::from("running"));
    let extra = Value::Array(vec![Value::Object(broken)]);
    let world_value: Value = with_field(
        world(vec![(
            "mvm-yd-71",
            stand_in_machine("mvm-yd-71", 2, 4, "running"),
        )]),
        "extraListRows",
        extra,
    );
    check_both("incomplete listing", &["list"], world_value);
}

/// An answer that is not JSON keeps today's error words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports no JSON', () => { checkBoth('no JSON', ['list'], withField(world([]), 'listAnswer', 'not json\n')); });
/// ```
#[test]
fn answers_an_answer_that_is_no_json() {
    check_both(
        "an answer that is no JSON",
        &["list"],
        with_field(world(Vec::new()), "listAnswer", Value::from("not json\n")),
    );
}

/// Failure words are trimmed as JavaScript trims them,
/// removing a leading byte-order mark and keeping U+0085.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('trims failure words as JavaScript does', () => { checkBoth('JavaScript trim', ['list'], withField(world([]), 'listAnswer', '\u0085not json\uFEFF')); });
/// ```
#[test]
fn trims_failure_words_as_javascript_does() {
    check_both(
        "an answer whose failure words carry JavaScript whitespace",
        &["list"],
        with_field(
            world(Vec::new()),
            "listAnswer",
            Value::from("\u{0085}not json\u{FEFF}"),
        ),
    );
}

/// An answer longer than the shared runner keeps ends in a plain refusal,
/// never in the shorter list its kept tail could still parse to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an answer longer than the kept limit', () => { ... });
/// ```
#[test]
fn refuses_an_answer_longer_than_the_kept_limit() {
    // What: a valid machine list preceded by more spaces than the shared runner keeps.
    // Why:  the kept tail of that answer is itself valid JSON, so only a refusal keeps it from printing a shorter list.
    let list = Value::Array(vec![stand_in_machine("mvm-yd-99", 2, 4, "running")]).to_string();
    let answer: String = format!("{}{list}", " ".repeat(STEP_OUTPUT_LIMIT));
    // What: a world whose stand-in writes that long answer as its listing.
    // Why:  the Rust program must refuse it without starting Node.
    let sandbox: Sandbox = make_sandbox(
        "mvm-beam-list-long-answer-",
        with_field(world(Vec::new()), "listAnswer", Value::from(answer)),
    );
    let node: PathBuf = node_on_path();
    let output: Output = program_command(Path::new(BIN), &[], &["list"], &sandbox, node.as_path())
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer a long listing without starting Node"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "a cut-off listing must be refused: stdout={stdout:?} stderr={stderr:?}"
    );
    assert!(
        stdout.is_empty(),
        "a cut-off listing must print no rows: {stdout:?}"
    );
    assert!(
        stderr.starts_with("mvm: the beam command for vm list"),
        "a cut-off listing must end in a plain refusal: {stderr:?}"
    );
}

/// A failing listing command keeps today's error words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a failing command', () => { checkBoth('failing command', ['list'], withField(world([]), 'listFails', 'provider refused')); });
/// ```
#[test]
fn answers_a_failing_command() {
    check_both(
        "a failing command",
        &["list"],
        with_field(
            world(Vec::new()),
            "listFails",
            Value::from("provider refused"),
        ),
    );
}

/// A failing listing whose words hold a provider identifier and an address masks them as today does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('masks identifiers and addresses in a failing listing words', () => { checkBoth('masked failure words', ['list'], withField(world([]), 'listFails', 'refused vm-0123456789abcdef at 203.0.113.7')); });
/// ```
#[test]
fn masks_identifiers_and_addresses_in_a_failing_listings_words() {
    check_both(
        "a failing command whose words hold an identifier and an address",
        &["list"],
        with_field(
            world(Vec::new()),
            "listFails",
            Value::from("refused vm-0123456789abcdef at 203.0.113.7"),
        ),
    );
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
    // What: a world whose `vm list` never answers.
    // Why:  each program's sixty-second deadline must end it with the same timeout sentence.
    let sandbox: Sandbox = make_sandbox(
        "mvm-beam-list-hang-",
        with_field(world(Vec::new()), "listHangs", Value::from(true)),
    );
    // What: start both programs before waiting on either, timing the Rust one.
    // Why:  their deadlines run at the same time, and the Rust program must keep today's sixty seconds.
    let rust_started: Instant = Instant::now();
    let rust_child = program_command(Path::new(BIN), &[], &["list"], &sandbox, node.as_path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the Rust program must start");
    let ts_child = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["list"],
        &sandbox,
        node.as_path(),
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

/// Run the Rust program over a prepared sandbox and require a hand-over before Beam.
/// What:
///     `fn expect_handover_before_beam` starts the Rust program with the trap `node` on `PATH`
///     and asserts the trap ran and no Beam call was recorded.
///     Its sibling is `check_both_prepared`,
/// which requires an answer without Node.
/// Why:
///     The hand-over cases must reach Node without asking Beam first.
fn expect_handover_before_beam(
    name: &str,
    sandbox: &Sandbox,
    node: &Path,
) -> Output {
    // What: the Rust program's whole run with the trap Node on PATH.
    // Why:  the trap's status and marker show the call was handed over.
    let output: Output = program_command(Path::new(BIN), &[], &["list"], sandbox, node)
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
        "the Rust program must not start Beam before handing over for {name}"
    );
    return output;
}

/// An empty provider-record folder still lets the Rust program print today's listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers when the records folder holds no record', () => { checkBothPrepared('no record', ['list'], world, s => mkdirSync(s.records)); });
/// ```
#[test]
fn answers_when_the_records_folder_holds_no_record() {
    check_both_prepared(
        "no record",
        &["list"],
        world(vec![(
            "mvm-yd-01",
            stand_in_machine("mvm-yd-01", 4, 8, "running"),
        )]),
        &|sandbox: &Sandbox| {
            fs::create_dir_all(sandbox.records.as_path())
                .expect("the empty record folder must be creatable");
        },
    );
}

/// A record's worktree prints beside the listed machine it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the worktree a record names beside its listed machine', () => { checkBothPrepared('worktree', ['list'], world, s => writeTestRecord(s, record)); });
/// ```
#[test]
fn prints_the_worktree_a_record_names_beside_its_machine() {
    // What: a process that lives while the two programs run, for required record fields.
    // Why:  the record has no owner, so only its shape and worktree are read.
    let pid: u32 = std::process::id();
    let start: String = process_start_of(pid);
    let namespace: String = process_namespace_of(pid);
    check_both_prepared(
        "record worktree",
        &["list"],
        world(vec![(
            "mvm-yd-01",
            stand_in_machine("mvm-yd-01", 4, 8, "running"),
        )]),
        &|sandbox: &Sandbox| {
            write_test_record(
                sandbox,
                &TestRecord {
                    name: "yd-01",
                    provider: "beam",
                    owner: None,
                    computer: None,
                    worktree: Some("wt-0123456789ab"),
                    pid,
                    process_start: start.as_str(),
                    process_namespace: Some(namespace.as_str()),
                },
            );
        },
    );
}

/// A run-owned record of another provider starts no sweep and does not hand over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores a record of another provider', () => { checkBothPrepared('other provider', ['list'], world, s => writeTestRecord(s, libvirtRecord)); });
/// ```
#[test]
fn ignores_a_run_owned_record_of_another_provider() {
    // What: this computer's mark and a process that has ended.
    // Why:  only the provider filter keeps this dead owner from handing over.
    let mark: String = computer_mark();
    let pid: u32 = std::process::id();
    let namespace: String = process_namespace_of(pid);
    check_both_prepared(
        "a record of another provider",
        &["list"],
        world(vec![(
            "mvm-yd-01",
            stand_in_machine("mvm-yd-01", 4, 8, "running"),
        )]),
        &|sandbox: &Sandbox| {
            write_test_record(
                sandbox,
                &TestRecord {
                    name: "other-01",
                    provider: "libvirt",
                    owner: Some("run"),
                    computer: Some(mark.as_str()),
                    worktree: None,
                    pid: ended_process_number(),
                    process_start: "0",
                    process_namespace: Some(namespace.as_str()),
                },
            );
        },
    );
}

/// A run-owned record of another computer starts no sweep here and does not hand over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores a record of another computer', () => { checkBothPrepared('other computer', ['list'], world, s => writeTestRecord(s, otherRecord)); });
/// ```
#[test]
fn ignores_a_run_owned_record_of_another_computer() {
    // What: a living process number for a record whose computer mark is another one.
    // Why:  the computer filter must skip it before the ended owner is checked.
    let pid: u32 = std::process::id();
    let start: String = process_start_of(pid);
    let namespace: String = process_namespace_of(pid);
    check_both_prepared(
        "a record of another computer",
        &["list"],
        world(vec![(
            "mvm-yd-01",
            stand_in_machine("mvm-yd-01", 4, 8, "running"),
        )]),
        &|sandbox: &Sandbox| {
            write_test_record(
                sandbox,
                &TestRecord {
                    name: "other-01",
                    provider: "beam",
                    owner: Some("run"),
                    computer: Some("stand-in-other-computer"),
                    worktree: None,
                    pid,
                    process_start: start.as_str(),
                    process_namespace: Some(namespace.as_str()),
                },
            );
        },
    );
}

/// A run-owned record whose owner still lives lets the Rust program answer the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers while a run-owned record names a living owner', () => { checkBothPrepared('living owner', ['list'], world, s => writeTestRecord(s, liveRecord)); });
/// ```
#[test]
fn answers_while_a_run_owned_record_names_a_living_owner() {
    // What: this computer's mark, this test process's number, start field and namespace.
    // Why:  the record names this still-running test process as its owner.
    let mark: String = computer_mark();
    let pid: u32 = std::process::id();
    let start: String = process_start_of(pid);
    let namespace: String = process_namespace_of(pid);
    check_both_prepared(
        "a record with a living owner",
        &["list"],
        world(vec![(
            "mvm-yd-01",
            stand_in_machine("mvm-yd-01", 4, 8, "running"),
        )]),
        &|sandbox: &Sandbox| {
            write_test_record(
                sandbox,
                &TestRecord {
                    name: "run-01",
                    provider: "beam",
                    owner: Some("run"),
                    computer: Some(mark.as_str()),
                    worktree: None,
                    pid,
                    process_start: start.as_str(),
                    process_namespace: Some(namespace.as_str()),
                },
            );
        },
    );
}

/// A run-owned record whose owner has ended hands over before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before beam when a run-owned owner has ended', () => { expect(nodeStarted); expect(noBeamCalls); });
/// ```
#[test]
fn hands_over_before_beam_when_a_run_owned_owner_has_ended() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started before any Beam call.
    let node: PathBuf = node_on_path();
    let mark: String = computer_mark();
    let pid: u32 = std::process::id();
    let namespace: String = process_namespace_of(pid);
    // What: a sandbox whose own records folder holds one record with an ended owner.
    // Why:  today's sweep starts a background worker for this record.
    let sandbox: Sandbox = make_sandbox("mvm-beam-list-records-owner-", world(Vec::new()));
    write_test_record(
        &sandbox,
        &TestRecord {
            name: "run-01",
            provider: "beam",
            owner: Some("run"),
            computer: Some(mark.as_str()),
            worktree: None,
            pid: ended_process_number(),
            process_start: "0",
            process_namespace: Some(namespace.as_str()),
        },
    );
    expect_handover_before_beam("an ended owner", &sandbox, node.as_path());
}

/// A line waiting for this provider hands over before anything is printed or Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before beam when a sweep line waits', () => { expect(nodeStarted); expect(noBeamCalls); });
/// ```
#[test]
fn hands_over_before_beam_when_a_sweep_line_waits() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started before any Beam call.
    let node: PathBuf = node_on_path();
    // What: a sandbox holding one pending line for provider `beam`.
    // Why:  today's program prints that line and this program must not print it first.
    let sandbox: Sandbox = make_sandbox("mvm-beam-list-records-line-", world(Vec::new()));
    let messages: PathBuf = sandbox.records.join("run-sweep-messages");
    fs::create_dir_all(messages.as_path()).expect("the message folder must be creatable");
    fs::write(
        messages.join("beam.standin.txt").as_path(),
        "an earlier sweep line\n",
    )
    .expect("the pending sweep line must be writable");
    let output: Output =
        expect_handover_before_beam("a waiting sweep line", &sandbox, node.as_path());
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !stdout.contains("an earlier sweep line") && !stderr.contains("an earlier sweep line"),
        "the Rust program must print no waiting line before handing over: stdout={stdout:?} stderr={stderr:?}"
    );
}

/// A `.json` file that is no provider record is skipped and the listing still prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('skips a file that is no record', () => { checkBothPrepared('not a record', ['list'], world, s => writeFileSync(join(s.records, 'broken.json'), 'not json')); });
/// ```
#[test]
fn skips_a_file_that_is_no_record() {
    check_both_prepared(
        "a file that is no record",
        &["list"],
        world(vec![(
            "mvm-yd-01",
            stand_in_machine("mvm-yd-01", 4, 8, "running"),
        )]),
        &|sandbox: &Sandbox| {
            fs::create_dir_all(sandbox.records.as_path())
                .expect("the record folder must be creatable");
            fs::write(
                sandbox.records.join("broken-json.json").as_path(),
                "not json",
            )
            .expect("the broken JSON record must be writable");
            fs::write(
                sandbox.records.join("wrong-shape.json").as_path(),
                "{\"version\":1}",
            )
            .expect("the wrong-shape record must be writable");
        },
    );
}

/// A provider-record path that cannot be read hands over before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before beam when the records folder cannot be read', () => { expect(nodeStarted); expect(noBeamCalls); });
/// ```
#[test]
fn hands_over_before_beam_when_the_records_folder_cannot_be_read() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started before any Beam call.
    let node: PathBuf = node_on_path();
    // What: a sandbox whose record-folder path is a symbolic link to itself.
    // Why:  opening it fails with a loop error for root too, so the folder cannot be read on any account.
    let sandbox: Sandbox = make_sandbox("mvm-beam-list-records-unread-", world(Vec::new()));
    symlink("provider-records", sandbox.records.as_path())
        .expect("the looping record-folder link must be creatable");
    expect_handover_before_beam("an unreadable record folder", &sandbox, node.as_path());
}
