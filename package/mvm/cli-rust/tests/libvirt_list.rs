//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend libvirt list`,
//!     over the libvirt stand-in the TypeScript tests use,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers libvirt's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before libvirt starts when today's program reads provider records it cannot answer beside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // libvirt-list.test.ts: write the stand-in's world and run both programs with one environment.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that writes the stand-in's scenario.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and its scenario file.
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
///     The hanging case measures how long the Rust program waits before ending virsh.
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
    /// The stand-in's state folder holding `scenario.json` and the call log.
    state: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_VIRSH_COMMAND` JSON array naming the stand-in command.
    virsh_command: String,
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

/// Build the stand-in's scenario with the given domains and default daemon answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scenario = (domains) => ({ domains: domains.map(([name, state]) => ({ name, state })) });
/// ```
fn scenario_with_domains(domains: &[(&str, &str)]) -> Value {
    // What: the domain entries the stand-in prints in its table.
    // Why:  each entry names one row virsh lists.
    let mut entries: Vec<Value> = Vec::with_capacity(domains.len());
    for (name, state) in domains {
        // What: one domain object with its name and state.
        // Why:  the stand-in prints both columns from this object.
        let mut domain = serde_json::Map::new();
        domain.insert("name".to_owned(), Value::from(*name));
        domain.insert("state".to_owned(), Value::from(*state));
        entries.push(Value::Object(domain));
    }
    // What: the root scenario object.
    // Why:  the stand-in reads its domains from this field.
    let mut root = serde_json::Map::new();
    root.insert("domains".to_owned(), Value::Array(entries));
    return Value::Object(root);
}

/// Build a sandbox with a trap `node`,
/// the chosen scenario and the virsh stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, scenario, node) => ({ root, home, bin, state, virshCommand });
/// ```
fn make_sandbox(
    prefix: &str,
    scenario: Value,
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
    // What: the state folder holding the stand-in's scenario.
    // Why:  `MVM_FAKE_VIRSH_DIR` names this folder to the stand-in.
    let state: PathBuf = root.path().join("virsh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    // What: the provider-record folder this case may fill or leave absent.
    // Why:  no test reads or writes the real account folder.
    let records: PathBuf = root.path().join("provider-records");
    fs::write(state.join("scenario.json").as_path(), scenario.to_string())
        .expect("the scenario file must be writable");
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
    // Why:  both programs start the same stand-in through `MVM_VIRSH_COMMAND`.
    let stand_in: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/fixture.fake-virsh.ts");
    // What: the fixture command words: Node and the stand-in script.
    // Why:  today's `libvirtTools` reads exactly this variable.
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
        node_marker,
        node_args,
        virsh_command: encoded,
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
/// const programCommand = (program, words, args, sandbox, extraEnv) => spawn(program, [...words, '--backend', 'libvirt', ...args], { env });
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
    command.args(["--backend", "libvirt"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.home.as_os_str());
    command.env("MVM_VIRSH_COMMAND", sandbox.virsh_command.as_str());
    command.env("MVM_FAKE_VIRSH_DIR", sandbox.state.as_os_str());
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

/// No machine prints today's empty-listing line and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints no VMs found for an empty listing', () => { checkBoth('no machine', ['list'], sandbox([])); });
/// ```
#[test]
fn answers_no_machine() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-empty-",
        scenario_with_domains(&[]),
        node.as_path(),
    );
    check_both("no machine", &["list"], &sandbox, &[]);
}

/// Several machines in different states print today's rows in the stand-in's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints several machines in different states', () => { checkBoth('several machines', ['list'], sandbox([['mvm-yd-01', 'running'], ['mvm-yd-02', 'shut off']])); });
/// ```
#[test]
fn answers_several_machines_in_different_states() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-several-",
        scenario_with_domains(&[("mvm-yd-01", "running"), ("mvm-yd-02", "shut off")]),
        node.as_path(),
    );
    check_both("several machines", &["list"], &sandbox, &[]);
}

/// A machine of somebody else is not listed at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops a foreign machine', () => { checkBoth('a machine of somebody else', ['list'], sandbox([['someone-elses-vm', 'running']])); });
/// ```
#[test]
fn answers_machine_of_somebody_else() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-foreign-",
        scenario_with_domains(&[("someone-elses-vm", "running")]),
        node.as_path(),
    );
    check_both("a machine of somebody else", &["list"], &sandbox, &[]);
}

/// A foreign machine beside an owned one is dropped and the owned row shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops a foreign machine beside an owned one', () => { checkBoth('foreign beside owned', ['list'], sandbox([...])); });
/// ```
#[test]
fn answers_owned_machine_beside_a_foreign_one() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-mixed-",
        scenario_with_domains(&[("mvm-yd-01", "running"), ("someone-elses-vm", "shut off")]),
        node.as_path(),
    );
    check_both(
        "a foreign machine beside an owned one",
        &["list"],
        &sandbox,
        &[],
    );
}

/// `--prefix` shows one round's machines and counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('filters by prefix and counts the others', () => { checkBoth('prefix', ['list', '--prefix', 'yd-'], sandbox([...])); });
/// ```
#[test]
fn answers_only_the_prefix_machines_and_counts_the_rest() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-prefix-",
        scenario_with_domains(&[("mvm-yd-01", "running"), ("mvm-ze-02", "running")]),
        node.as_path(),
    );
    check_both("prefix filter", &["list", "--prefix", "yd-"], &sandbox, &[]);
}

/// The hidden `ls` alias prints the same listing as `list`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers ls like list', () => { checkBoth('ls alias', ['ls'], sandbox([['mvm-yd-01', 'running']])); });
/// ```
#[test]
fn answers_the_ls_alias_like_list() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-ls-",
        scenario_with_domains(&[("mvm-yd-01", "running")]),
        node.as_path(),
    );
    check_both("ls alias", &["ls"], &sandbox, &[]);
}

/// Write one machine's metadata record into the sandbox's own vms folder.
/// What:
///     The record carries every required field and the chosen optional size fields.
///     Its sibling is `writeVmMeta` in `package/mvm/cli/src/meta.ts`.
/// Why:
///     libvirt's listing reads a machine's recorded sizes from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeMeta = (sandbox, name, vcpus, memoryGiB) => writeFileSync(join(sandbox.vms, name, 'meta.json'), JSON.stringify({ ... }));
/// ```
fn write_meta(
    sandbox: &Sandbox,
    name: &str,
    vcpus: Option<f64>,
    memory_gib: Option<f64>,
) {
    let folder: PathBuf = sandbox.home.join(".local/share/mvm/vms").join(name);
    fs::create_dir_all(folder.as_path()).expect("the machine folder must be creatable");
    // What: the metadata object with every required field.
    // Why:  today's `vmMetaRecord` refuses a record missing any required field.
    let mut object = serde_json::Map::new();
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00+00:00"),
    );
    object.insert("defaultUser".to_owned(), Value::from("ubuntu"));
    object.insert("image".to_owned(), Value::from("ubuntu"));
    object.insert("osFamily".to_owned(), Value::from("linux"));
    object.insert("shell".to_owned(), Value::from("/bin/bash"));
    if let Some(number) = vcpus {
        object.insert("vcpus".to_owned(), Value::from(number));
    }
    if let Some(number) = memory_gib {
        object.insert("memoryGiB".to_owned(), Value::from(number));
    }
    fs::write(
        folder.join("meta.json").as_path(),
        Value::Object(object).to_string(),
    )
    .expect("the metadata file must be writable");
}

/// A machine's recorded vCPUs and memory print in its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints recorded sizes', () => { const s = sandbox([['mvm-yd-01', 'running']]); writeMeta(s, 'yd-01', 4, 8); checkBoth('recorded sizes', ['list'], s); });
/// ```
#[test]
fn answers_with_the_sizes_a_machine_record_carries() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-sizes-",
        scenario_with_domains(&[("mvm-yd-01", "running"), ("mvm-yd-02", "shut off")]),
        node.as_path(),
    );
    write_meta(&sandbox, "yd-01", Some(4.0), Some(8.0));
    write_meta(&sandbox, "yd-02", Some(2.0), None);
    check_both("recorded sizes", &["list"], &sandbox, &[]);
}

/// A broken metadata record reports no size and still lists the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores a broken record', () => { ... write invalid meta ... checkBoth('broken record', ['list'], s); });
/// ```
#[test]
fn answers_beside_a_broken_metadata_record() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-broken-meta-",
        scenario_with_domains(&[("mvm-yd-01", "running")]),
        node.as_path(),
    );
    let folder: PathBuf = sandbox.home.join(".local/share/mvm/vms/yd-01");
    fs::create_dir_all(folder.as_path()).expect("the machine folder must be creatable");
    fs::write(folder.join("meta.json").as_path(), "{\"vcpus\":2.5}")
        .expect("the broken metadata file must be writable");
    check_both("broken record", &["list"], &sandbox, &[]);
}

/// A failing listing command keeps today's error words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a failing command', () => { ... set MVM_VIRSH_COMMAND to a script exiting one ... checkBoth('a failing command', ['list'], s); });
/// ```
#[test]
fn answers_a_failing_command() {
    let node: PathBuf = node_on_path();
    // What: a sandbox whose virsh stand-in always fails on standard error.
    // Why:  the daemon question asks libvirt once and reports the same failure today's program reports.
    let mut sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-failing-",
        scenario_with_domains(&[]),
        node.as_path(),
    );
    let script: PathBuf = sandbox.bin.join("virsh-fails");
    fs::write(
        script.as_path(),
        "#!/bin/sh\nprintf 'boom\\n' >&2\nexit 1\n",
    )
    .expect("the failing stand-in must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the failing stand-in must be executable");
    sandbox.virsh_command =
        serde_json::to_string(&[script.to_str().expect("the script path must be UTF-8")])
            .expect("the failing command must encode as JSON");
    check_both("a failing command", &["list"], &sandbox, &[]);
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
    // What: a sandbox whose stand-in answers the daemon question and then hangs on the listing.
    // Why:  each program's 120-second deadline ends it with the same timeout sentence.
    let mut sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-hang-",
        scenario_with_domains(&[]),
        node.as_path(),
    );
    let counts: PathBuf = sandbox._root.path().join("counts");
    fs::create_dir_all(counts.as_path()).expect("the count folder must be creatable");
    // What: the hanging stand-in script's path with a `.cjs` name.
    // Why:  Node reads an extensionless script under this checkout's `type: module` package as ESM, where `require` fails.
    let script: PathBuf = sandbox.bin.join("virsh-hangs.cjs");
    fs::write(
        script.as_path(),
        [
            "const fs = require('node:fs');",
            "const path = require('node:path');",
            "const folder = process.env.MVM_STAND_IN_COUNT_DIR;",
            "const file = path.join(folder, String(process.ppid));",
            "let count = 0;",
            "try { count = Number(fs.readFileSync(file, 'utf8')); } catch {}",
            "fs.writeFileSync(file, String(count + 1));",
            "if (count === 0) {",
            "  process.stdout.write(' Id   Name       State\\n--------------------------\\n 1    mvm-dev    running\\n\\n');",
            "} else {",
            "  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 200000);",
            "  process.stdout.write('late\\n');",
            "}",
        ]
        .join("\n"),
    )
    .expect("the hanging stand-in must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the hanging stand-in must be executable");
    sandbox.virsh_command = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        script.to_str().expect("the script path must be UTF-8"),
    ])
    .expect("the hanging command must encode as JSON");
    // What: the count folder and the listing deadline both programs read.
    // Why:  both programs run at once and each needs its own question and listing count.
    let extra_env: &[(&str, &str)] = &[
        (
            "MVM_STAND_IN_COUNT_DIR",
            counts
                .to_str()
                .expect("the count folder path must be UTF-8"),
        ),
        ("MVM_VIRSH_TIMEOUT_MS", HANGING_DEADLINE_MS),
    ];
    // What: start both programs before waiting on either, timing the Rust one.
    // Why:  their deadlines run at the same time, and the Rust program must keep today's 120 seconds.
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
    // Why:  both children end their hanging listings before either wait returns.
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
        "the Rust program must end a hanging listing at today's deadline, but took {rust_elapsed} ms; rust status={:?} stdout={:?} stderr={:?} ts status={:?} stdout={:?} stderr={:?}",
        rust_output.status.code(),
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        ts_output.status.code(),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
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

/// Run the Rust program over a prepared sandbox and require a hand-over before libvirt.
/// What:
///     `fn expect_handover_before_libvirt` starts the Rust program with the trap `node` on `PATH`
///     and asserts the trap ran and no virsh call was recorded.
///     Its sibling is `check_both`,
/// which requires an answer without Node.
/// Why:
///     The hand-over cases must reach Node without asking libvirt first.
fn expect_handover_before_libvirt(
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
        "the Rust program must not start libvirt before handing over for {name}"
    );
    return output;
}

/// A libvirt record's worktree prints beside the listed machine it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the worktree a libvirt record names beside its machine', () => { ... });
/// ```
#[test]
fn prints_the_worktree_a_libvirt_record_names_beside_its_machine() {
    // What: a process that lives while the two programs run, for required record fields.
    // Why:  the record has no owner, so only its shape and worktree are read.
    let node: PathBuf = node_on_path();
    let pid: u32 = std::process::id();
    let start: String = process_start_of(pid);
    let namespace: String = process_namespace_of(pid);
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-worktree-",
        scenario_with_domains(&[("mvm-yd-01", "running")]),
        node.as_path(),
    );
    write_test_record(
        &sandbox,
        &TestRecord {
            name: "yd-01",
            provider: "libvirt",
            owner: None,
            computer: None,
            worktree: Some("wt-0123456789ab"),
            pid,
            process_start: start.as_str(),
            process_namespace: Some(namespace.as_str()),
        },
    );
    check_both("libvirt record worktree", &["list"], &sandbox, &[]);
}

/// A run-owned record of another provider starts no sweep and does not hand over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores a record of another provider', () => { ... });
/// ```
#[test]
fn ignores_a_libvirt_listing_record_of_another_provider() {
    // What: this computer's mark and a process that has ended.
    // Why:  only the provider filter keeps this dead owner from handing over.
    let node: PathBuf = node_on_path();
    let mark: String = computer_mark();
    let pid: u32 = std::process::id();
    let namespace: String = process_namespace_of(pid);
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-other-provider-",
        scenario_with_domains(&[("mvm-yd-01", "running")]),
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

/// A libvirt run-owned record whose owner has ended hands over before libvirt is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before libvirt when a run-owned owner has ended', () => { ... });
/// ```
#[test]
fn hands_over_before_libvirt_when_a_libvirt_run_owned_owner_has_ended() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started before any libvirt call.
    let node: PathBuf = node_on_path();
    let mark: String = computer_mark();
    let pid: u32 = std::process::id();
    let namespace: String = process_namespace_of(pid);
    // What: a sandbox whose own records folder holds one libvirt record with an ended owner.
    // Why:  today's sweep starts a background worker for this record.
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-owner-ended-",
        scenario_with_domains(&[]),
        node.as_path(),
    );
    write_test_record(
        &sandbox,
        &TestRecord {
            name: "run-01",
            provider: "libvirt",
            owner: Some("run"),
            computer: Some(mark.as_str()),
            worktree: None,
            pid: ended_process_number(),
            process_start: "0",
            process_namespace: Some(namespace.as_str()),
        },
    );
    expect_handover_before_libvirt("an ended libvirt owner", &sandbox);
}

/// A waiting line of libvirt hands over before anything is printed or libvirt is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over before libvirt when a sweep line waits', () => { ... });
/// ```
#[test]
fn hands_over_before_libvirt_when_a_libvirt_sweep_line_waits() {
    // What: locate Node so the hand-over's trap can start.
    // Why:  the trap proves Node was started before any libvirt call.
    let node: PathBuf = node_on_path();
    // What: a sandbox holding one pending line for provider `libvirt`.
    // Why:  today's program prints that line and this program must not print it first.
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-line-libvirt-",
        scenario_with_domains(&[]),
        node.as_path(),
    );
    let messages: PathBuf = sandbox.records.join("run-sweep-messages");
    fs::create_dir_all(messages.as_path()).expect("the message folder must be creatable");
    fs::write(
        messages.join("libvirt.standin.txt").as_path(),
        "an earlier libvirt sweep line\n",
    )
    .expect("the pending sweep line must be writable");
    let output: Output = expect_handover_before_libvirt("a waiting libvirt sweep line", &sandbox);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !stdout.contains("an earlier libvirt sweep line")
            && !stderr.contains("an earlier libvirt sweep line"),
        "the Rust program must print no waiting line before handing over: stdout={stdout:?} stderr={stderr:?}"
    );
}

/// A waiting line of Beam is ignored by a libvirt listing and it answers beside it.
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
        "mvm-libvirt-list-line-beam-",
        scenario_with_domains(&[("mvm-yd-01", "running")]),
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

/// A malformed virsh command variable hands over before any program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over for a malformed command variable', () => { ... MVM_VIRSH_COMMAND: 'virsh list' ... expect(nodeStarted); expect(noCalls); });
/// ```
#[test]
fn hands_over_before_libvirt_when_the_command_variable_is_malformed() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-libvirt-list-malformed-",
        scenario_with_domains(&[("mvm-yd-01", "running")]),
        node.as_path(),
    );
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["list"],
        &sandbox,
        &[("MVM_VIRSH_COMMAND", "virsh list")],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand over to Node for a malformed command variable"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node for a malformed command variable"
    );
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "the Rust program must not start libvirt before handing over for a malformed command variable"
    );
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
