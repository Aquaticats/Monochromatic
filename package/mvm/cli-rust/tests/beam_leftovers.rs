//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam leftovers`,
//!     over the Beam stand-in the TypeScript tests use,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers Beam's leftovers without starting Node,
//!     keeps today's lines,
//!     failure words and status,
//!     asks Beam the same two questions and removes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-leftovers.test.ts: write the stand-in's world and host folders, run both programs with one environment.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value and map types that write the stand-in's world.
use serde_json::{
    Map,
    Value,
};
/// Import the filesystem calls that build the sandbox,
/// folders and world file.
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
///     `Instant` is a monotonic moment on this process's clock and `SystemTime` wall-clock time.
///     Its sibling `Duration` is a measured span.
/// Why:
///     The hanging case measures how long the Rust program waits,
/// and planted templates are aged from the wall clock.
use std::time::{
    Instant,
    SystemTime,
    UNIX_EPOCH,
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

/// One recipe digest planting template descriptions use.
const DIGEST: &str = "0123456789abcdef0123456789abcdef";

/// Milliseconds in one hour,
/// the step planted template ages move by.
const HOUR_MS: i64 = 3_600_000;

/// Shortest a listing that never answers may run before the Rust program ends it:
/// half of today's sixty-second deadline in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`,
/// chosen to catch a deadline shortened to a second or so.
const LEAST_HANGING_MILLIS: u128 = 30_000;

/// Longest the Rust program may take to end a listing that never answers:
/// twice today's sixty-second deadline,
/// chosen to catch a deadline widened or missing while keeping the case bounded.
const MOST_HANGING_MILLIS: u128 = 120_000;

/// How many templates the very long list case holds.
/// Why:
///     One run-commit line prints about a hundred bytes,
/// so this many lines exceed the 64 KiB a pipe holds on Linux.
const LONG_TEMPLATE_COUNT: usize = 800;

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
            return candidate;
        }
    }
    // What: `panic!` stops the test when no Node exists.
    // Why:  every case needs a real Node to run today's program.
    panic!("no executable node on PATH");
}

/// Read the current wall clock in milliseconds since 1970.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nowMs = Date.now();
/// ```
fn wall_clock_ms() -> i64 {
    let span = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("this clock must be after 1970");
    return i64::try_from(span.as_millis()).expect("the clock milliseconds must fit");
}

/// Build one machine record the stand-in's world holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInMachine = (name, status) => ({ name, status });
/// ```
fn stand_in_machine(
    name: &str,
    status: &str,
) -> Value {
    let mut record = Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("status".to_owned(), Value::from(status));
    return Value::Object(record);
}

/// Build one template record the stand-in's world holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const templateEntry = (createdAtMs, description) => ({ ...(createdAtMs === undefined ? {} : { createdAtMs }), ...(description === undefined ? {} : { description }) });
/// ```
fn template_entry(
    created_at_ms: Option<i64>,
    description: Option<&str>,
) -> Value {
    let mut record = Map::new();
    if let Some(millis) = created_at_ms {
        record.insert("createdAtMs".to_owned(), Value::from(millis));
    }
    if let Some(text) = description {
        record.insert("description".to_owned(), Value::from(text));
    }
    return Value::Object(record);
}

/// Build one stand-in world from machine and template records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (machines, templates) => ({ machines: Object.fromEntries(machines), ...(templates.length === 0 ? {} : { templates: Object.fromEntries(templates) }) });
/// ```
fn world(
    machines: Vec<(&str, Value)>,
    templates: Vec<(String, Value)>,
) -> Value {
    // What: the map from full machine name to record.
    // Why:  the stand-in keys its world machines by their names.
    let mut machine_map = Map::new();
    for (name, machine) in machines {
        machine_map.insert(name.to_owned(), machine);
    }
    // What: the world object holding the machines map.
    // Why:  the stand-in reads `world.json` with a top-level `machines` field.
    let mut root = Map::new();
    root.insert("machines".to_owned(), Value::Object(machine_map));
    if !templates.is_empty() {
        // What: the map from template name to record.
        // Why:  the stand-in prints one template row per key of this map.
        let mut template_map = Map::new();
        for (name, template) in templates {
            template_map.insert(name, template);
        }
        root.insert("templates".to_owned(), Value::Object(template_map));
    }
    return Value::Object(root);
}

/// Add one field to a built world object.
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
    let object = value
        .as_object_mut()
        .expect("a built world is always an object");
    object.insert(key.to_owned(), field);
    return value;
}

/// Format a number in lower-case base 36 padded to eight characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packedTime = (value) => value.toString(36).padStart(8, '0');
/// ```
fn packed_time(value: i64) -> String {
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut text = String::new();
    let mut rest = value;
    for _ in 0..8 {
        let index = usize::try_from(rest % 36).expect("a base-36 digit fits");
        text.insert(0, digits[index] as char);
        rest /= 36;
    }
    return text;
}

/// Build one dev-tools template name and record made at a chosen moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const devToolsTemplate = (madeAtMs) => ({ name: `mvm-dt-${packedTime(madeAtMs)}-${DIGEST.slice(0, 8)}`, record: { createdAtMs: madeAtMs, description: `from recipe digest ${DIGEST}` } });
/// ```
fn dev_tools_template(made_at_ms: i64) -> (String, Value) {
    // What: the sealed name carrying the packed time and leading digest.
    // Why:  the leftovers line reads the time and digest from it.
    let name = format!("mvm-dt-{}-{}", packed_time(made_at_ms), &DIGEST[..8],);
    // What: the description text carrying the full recipe digest.
    // Why:  today's line prints the full digest from it.
    let description = format!("mvm dev-tools template from recipe digest {DIGEST}");
    return (
        name,
        template_entry(Some(made_at_ms), Some(description.as_str())),
    );
}

/// Create one folder under the sandbox home's `vms` directory,
/// optionally holding a record file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeFolder = (home, name, recordFile) => { const folder = join(home, '.local/share/mvm/vms', name); mkdirSync(folder, { recursive: true }); if (recordFile !== undefined) writeFileSync(join(folder, recordFile), '{}'); };
/// ```
fn make_folder(
    home: &Path,
    name: &str,
    record_file: Option<&str>,
) {
    let folder: PathBuf = home.join(".local/share/mvm/vms").join(name);
    fs::create_dir_all(folder.as_path()).expect("the machine folder must be creatable");
    if let Some(file) = record_file {
        fs::write(folder.join(file).as_path(), "{}").expect("the record file must be writable");
    }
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
    // What: the provider-record folder this case leaves empty.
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

/// Build the command that runs one of the two programs for `leftovers`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leftoversCommand = (program, words, sandbox, node) => spawn(program, [...words, '--backend', 'beam', 'leftovers'], { env });
/// ```
fn leftovers_command(
    program: &Path,
    words: &[&str],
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
    command.args(["--backend", "beam", "leftovers"]);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_BEAM_COMMAND", encoded);
    command.env("MVM_FAKE_BEAM_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    return file_sink_off::with_file_sink_off(command);
}

/// Leave a case's home folder as `make_sandbox` made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noPrepare = (_sandbox) => {};
/// ```
fn no_prepare(_sandbox: &Sandbox) {}

/// Create the machine folders the mixed leftovers case prints beside Beam's templates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldersBesideMachines = (sandbox) => { makeFolder(sandbox.home, 'yd-01', undefined); makeFolder(sandbox.home, 'left-over', undefined); };
/// ```
fn folders_beside_machines(sandbox: &Sandbox) {
    make_folder(sandbox.home.as_path(), "yd-01", None);
    make_folder(sandbox.home.as_path(), "left-over", None);
}

/// Create a folder of somebody else that holds a local machine's records beside a stray folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const somebodyElsesFolder = (sandbox) => { makeFolder(sandbox.home, 'somebody-else-machine', 'meta.json'); makeFolder(sandbox.home, 'stray', undefined); };
/// ```
fn somebody_elses_folder(sandbox: &Sandbox) {
    make_folder(
        sandbox.home.as_path(),
        "somebody-else-machine",
        Some("meta.json"),
    );
    make_folder(sandbox.home.as_path(), "stray", None);
}

/// Run both programs over one world and assert the Rust one prints the same bytes and status without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, worldValue, prepare) => { const rust = runRust(); expectNoNode(); const ts = runTs(); expect(rust).toEqual(ts); };
/// ```
fn check_both(
    name: &str,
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
    let sandbox: Sandbox = make_sandbox("mvm-beam-leftovers-", world_value);
    prepare(&sandbox);
    // What: the Rust program's answer.
    // Why:  it must print today's lines without starting Node.
    let rust_output: Output = leftovers_command(Path::new(BIN), &[], &sandbox, node.as_path())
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
    let ts_output: Output = leftovers_command(
        node.as_path(),
        &[cli_text.as_str()],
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

/// Nothing left prints today's empty sentence and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints no leftovers line for an empty world', () => { checkBoth('nothing left', world([], []), noPrepare); });
/// ```
#[test]
fn answers_nothing_left() {
    check_both("nothing left", world(Vec::new(), Vec::new()), &no_prepare);
}

/// Kept templates,
/// stored images,
/// machines and a leftover folder print together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names folders, fresh and expired dev-tools templates and run-commit templates', () => { checkBoth('mixed leftovers', worldWithTemplates, foldersBesideMachines); });
/// ```
#[test]
fn answers_folders_templates_and_machines_beside_each_other() {
    // What: the moment planted templates and their ages are measured from.
    // Why:  offsets of whole hours keep both programs' age words alike while they run.
    let now_ms: i64 = wall_clock_ms();
    let (fresh_name, fresh) = dev_tools_template(now_ms - (2 * HOUR_MS));
    let (expired_name, expired) = dev_tools_template(now_ms - (25 * HOUR_MS));
    let templates = vec![
        (fresh_name, fresh),
        (expired_name, expired),
        (
            String::from("wt-0123456789ab"),
            template_entry(Some(now_ms - HOUR_MS), None),
        ),
        (String::from("wt-unknown"), template_entry(None, None)),
    ];
    check_both(
        "folders and templates beside a machine",
        world(
            vec![("mvm-yd-01", stand_in_machine("mvm-yd-01", "running"))],
            templates,
        ),
        &folders_beside_machines,
    );
}

/// A folder holding a local machine's records is not named,
/// and a foreign machine is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves a folder of somebody else alone', () => { checkBoth('an entry of somebody else', world([['mvm-yd-01', machine], ['other-01', machine]], []), somebodyElsesFolder); });
/// ```
#[test]
fn answers_an_entry_of_somebody_else() {
    check_both(
        "an entry of somebody else",
        world(
            vec![
                ("mvm-yd-01", stand_in_machine("mvm-yd-01", "running")),
                ("other-01", stand_in_machine("other-01", "running")),
            ],
            Vec::new(),
        ),
        &somebody_elses_folder,
    );
}

/// Beam refusing the machine listing prints today's masked failure and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a refused machine listing masked', () => { checkBoth('refused machine listing', withField(worldWithTemplates, 'listFails', 'provider refused vm-0123456789abcdef at 203.0.113.7'), noPrepare); });
/// ```
#[test]
fn answers_when_beam_refuses_the_machine_listing() {
    let (fresh_name, fresh) = dev_tools_template(wall_clock_ms() - HOUR_MS);
    check_both(
        "a refused machine listing beside answering templates",
        with_field(
            world(Vec::new(), vec![(fresh_name, fresh)]),
            "listFails",
            Value::from("provider refused vm-0123456789abcdef at 203.0.113.7"),
        ),
        &no_prepare,
    );
}

/// Beam refusing the template listing prints today's masked failure and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a refused template listing masked', () => { checkBoth('refused template listing', withField(worldWithMachine, 'templateListFails', 'refused vm-0123456789abcdef at 203.0.113.7'), foldersBesideMachines); });
/// ```
#[test]
fn answers_when_beam_refuses_the_template_listing() {
    check_both(
        "a refused template listing beside an answered machine listing",
        with_field(
            world(
                vec![("mvm-yd-01", stand_in_machine("mvm-yd-01", "running"))],
                Vec::new(),
            ),
            "templateListFails",
            Value::from("refused vm-0123456789abcdef at 203.0.113.7"),
        ),
        &folders_beside_machines,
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
        "mvm-beam-leftovers-hang-",
        with_field(
            world(Vec::new(), Vec::new()),
            "listHangs",
            Value::from(true),
        ),
    );
    // What: start both programs before waiting on either, timing the Rust one.
    // Why:  their deadlines run at the same time, and the Rust program must keep today's sixty seconds.
    let rust_started: Instant = Instant::now();
    let rust_child = leftovers_command(Path::new(BIN), &[], &sandbox, node.as_path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the Rust program must start");
    let ts_child = leftovers_command(
        node.as_path(),
        &[cli_text.as_str()],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the TypeScript program must start");
    let rust_output: Output = rust_child
        .wait_with_output()
        .expect("the Rust program must finish");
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

/// A list too long for a pipe prints every line alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints a very long list whole', () => { checkBoth('a very long list', worldWithManyTemplates, foldersBesideMachines); });
/// ```
#[test]
fn answers_a_very_long_list() {
    // What: the moment the many planted templates are aged from.
    // Why:  a whole-hour age keeps both programs' words identical while they run.
    let now_ms: i64 = wall_clock_ms();
    // What: many run-commit templates with distinct names and ages.
    // Why:  their printed lines exceed one pipe's capacity.
    let mut templates: Vec<(String, Value)> = Vec::with_capacity(LONG_TEMPLATE_COUNT);
    for index in 0..LONG_TEMPLATE_COUNT {
        let age_hours: i64 = i64::try_from(index % 30).expect("the hour count fits") + 1;
        templates.push((
            format!("wt-long-{index:08}"),
            template_entry(Some(now_ms - (age_hours * HOUR_MS)), None),
        ));
    }
    check_both(
        "a very long list",
        world(
            vec![("mvm-yd-01", stand_in_machine("mvm-yd-01", "running"))],
            templates,
        ),
        &folders_beside_machines,
    );
}

/// Read one call log's argument lists written by the stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readCalls = (state) => readFileSync(join(state, 'calls.jsonl'), 'utf8').trim().split('\n').map((line) => JSON.parse(line).args);
/// ```
fn read_calls(state: &Path) -> Vec<Vec<String>> {
    // What: the call log text, empty when no call was recorded yet.
    // Why:  each line is one JSON object naming the arguments.
    let text: String = fs::read_to_string(state.join("calls.jsonl").as_path()).unwrap_or_default();
    // What: the argument lists collected from each line.
    // Why:  the test compares which questions each program asked.
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        // What: the parsed call record.
        // Why:  only its `args` field is read.
        let value: Value = serde_json::from_str(line).expect("a call log line must be JSON");
        // What: the argument strings of that call.
        // Why:  the test checks for `vm list` and `vm template list`.
        let mut args: Vec<String> = Vec::new();
        if let Some(items) = value.get("args").and_then(Value::as_array) {
            for item in items {
                if let Some(word) = item.as_str() {
                    args.push(word.to_owned());
                }
            }
        }
        calls.push(args);
    }
    return calls;
}

/// Both questions go out once each,
/// the same for both programs,
/// and nothing is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks vm list and vm template list and changes nothing', () => { run both, compare calls and world bytes; });
/// ```
#[test]
fn asks_both_questions_and_removes_nothing() {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let (fresh_name, fresh) = dev_tools_template(wall_clock_ms() - HOUR_MS);
    let sandbox: Sandbox = make_sandbox(
        "mvm-beam-leftovers-calls-",
        world(
            vec![("mvm-yd-01", stand_in_machine("mvm-yd-01", "running"))],
            vec![(fresh_name, fresh)],
        ),
    );
    folders_beside_machines(&sandbox);
    // What: the world bytes before either program runs.
    // Why:  neither program may change Beam's world.
    let world_path: PathBuf = sandbox.state.join("world.json");
    let world_before: Vec<u8> =
        fs::read(world_path.as_path()).expect("the world file must be readable");
    let rust_output: Output = leftovers_command(Path::new(BIN), &[], &sandbox, node.as_path())
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer leftovers without starting Node"
    );
    // What: the calls the Rust program made, in order.
    // Why:  the two questions must each go out once.
    let rust_calls: Vec<Vec<String>> = read_calls(sandbox.state.as_path());
    assert_eq!(
        rust_calls.len(),
        2,
        "the Rust program must ask Beam twice, got {rust_calls:?}"
    );
    assert!(
        rust_calls[0].ends_with(&[String::from("vm"), String::from("list")]),
        "the first question must be vm list, got {:?}",
        rust_calls[0]
    );
    assert!(
        rust_calls[1].ends_with(&[
            String::from("vm"),
            String::from("template"),
            String::from("list")
        ]),
        "the second question must be vm template list, got {:?}",
        rust_calls[1]
    );
    assert_eq!(
        fs::read(world_path.as_path()).expect("the world file must stay readable"),
        world_before,
        "the Rust leftovers listing must remove nothing"
    );
    // What: today's program's answer over the same world.
    // Why:  both programs' streams and calls must agree.
    let ts_output: Output = leftovers_command(
        node.as_path(),
        &[cli_text.as_str()],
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
        "the two programs must answer alike"
    );
    // What: the calls both programs made together.
    // Why:  today's program must have asked the same two questions once each.
    let all_calls: Vec<Vec<String>> = read_calls(sandbox.state.as_path());
    assert_eq!(
        all_calls.len(),
        4,
        "both programs must ask Beam twice each, got {all_calls:?}"
    );
    assert_eq!(
        all_calls[..2].to_vec(),
        all_calls[2..].to_vec(),
        "both programs must ask the same questions in the same order"
    );
    assert_eq!(
        fs::read(world_path.as_path()).expect("the world file must stay readable"),
        world_before,
        "the leftovers listing must remove nothing"
    );
}
