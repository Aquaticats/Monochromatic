//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend libvirt destroy <name>` and `rm`,
//!     over the libvirt stand-in the TypeScript tests use,
//!     comparing both programs' streams,
//!     exit status,
//!     virsh calls,
//!     stand-in state,
//!     home files,
//!     provider records and backing links.
//! Why:
//!     The Rust program answers one named libvirt machine's destroy without Node,
//!     keeps every word and status today's program gives,
//!     leaves base images and templates alone,
//!     and hands over every other form before libvirt changes anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // libvirt-destroy.test.ts: write one stand-in world, run both programs, compare every result.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in, trap script and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the JSON value type that writes the stand-in's scenario and records.
use serde_json::Value;
/// Import the filesystem calls that build the world and read its results.
use std::fs;
/// Import `PermissionsExt` to make scripts executable and `symlink` to make a shared-folder loop.
use std::os::unix::fs::{
    PermissionsExt as _,
    symlink,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and stream handles that start each program.
use std::process::{
    Command,
    Output,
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

/// Version number `isProviderRecord` accepts,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
const PROVIDER_RECORD_VERSION: i64 = 1;

/// What a stand-in refusal says when libvirt will not undefine a defined machine,
/// the stand-in's own words as `destroy-says-which-step-stopped.unit.test.ts:37-40` uses them.
const UNDEFINE_REFUSED: &str = "error: Failed to undefine domain 'mvm-dev'\nerror: Requested operation is not valid: cannot undefine a domain that is running";

/// What a stand-in refusal says when libvirt drops the definition and cannot remove storage,
/// the stand-in's own words as the TypeScript test uses them.
const STORAGE_REFUSED: &str = "error: Failed to undefine domain 'mvm-clone-one'\nerror: Failed to remove volume 'device busy'";

/// What a stand-in refusal says when libvirt will not force-stop a running domain,
/// the stand-in's own words as the TypeScript test uses them.
const STOP_REFUSED: &str = "error: Failed to destroy domain 'mvm-busy'\nerror: internal error: Failed to terminate process 4242 with SIGKILL";

/// What a stand-in listing refusal says when libvirt refuses the listing,
/// the stand-in's own words as the TypeScript test uses them.
const LIST_REFUSED: &str = "error: Failed to get connection to the hypervisor";

/// The folder's mode restored before cleanup and rerun.
const USABLE_MODE: u32 = 0o700;

/// One case's disposable folder and stand-in world.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read and write.
    home: PathBuf,
    /// The only folder on the Rust program's `PATH`,
    /// holding the trap `node`.
    bin: PathBuf,
    /// The stand-in's state folder holding `scenario.json`,
    /// `state.json` and `calls.jsonl`.
    state: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_VIRSH_COMMAND` JSON array naming Node and the stand-in.
    virsh_command: String,
}

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
/// ```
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

/// Build the stand-in scenario with the given domains and default answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scenarioWithDomains = (domains) => ({ domains: domains.map(([name, state]) => ({ name, state })) });
/// ```
fn scenario_with_domains(domains: &[(&str, &str)]) -> Value {
    let mut entries: Vec<Value> = Vec::with_capacity(domains.len());
    for (name, state) in domains {
        let mut domain = serde_json::Map::new();
        domain.insert("name".to_owned(), Value::from(*name));
        domain.insert("state".to_owned(), Value::from(*state));
        entries.push(Value::Object(domain));
    }
    let mut root = serde_json::Map::new();
    root.insert("domains".to_owned(), Value::Array(entries));
    return Value::Object(root);
}

/// Add one field to a built scenario object.
/// What:
///     `fn with_field` puts a named JSON value into the root object.
///     Its sibling is `scenario_with_domains`,
/// which builds the domains list.
/// Why:
///     Each failure case adds only the stand-in key it needs.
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
    value
        .as_object_mut()
        .expect("a built scenario is an object")
        .insert(key.to_owned(), field);
    return value;
}

/// Build a sandbox with a trap `node` and the virsh stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix) => ({ root, home, bin, state, records, nodeMarker, nodeArgs, virshCommand });
/// ```
fn make_sandbox(prefix: &str) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("virsh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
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
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/fixture.fake-virsh.ts");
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
        node_marker,
        node_args,
        virsh_command: encoded,
    };
}

/// Build the command that runs one of the two programs with the shared environment.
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
    return command;
}

/// Make every folder and file under a path writable so cleanup can remove a locked folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function makeWritable(path) { await chmod(path, 0o700).catch(() => {}); for (const e of await readdir(path, { withFileTypes: true }).catch(() => [])) if (e.isDirectory()) await makeWritable(join(path, e.name)); }
/// ```
fn make_writable(path: &Path) {
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(USABLE_MODE));
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let child: PathBuf = entry.path();
            if entry
                .file_type()
                .map(|kind| return kind.is_dir())
                .unwrap_or(false)
            {
                make_writable(child.as_path());
            }
        }
    }
}

/// Write one machine's folder with its disk,
/// metadata and an optional shared file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeMachineFolder = (sandbox, name) => { mkdirSync(join(sandbox.home, '.local/share/mvm/vms', name, 'shared'), { recursive: true }); writeFileSync(..., 'disk\n'); writeFileSync(..., '{}'); writeFileSync(..., 'kept\n'); };
/// ```
fn write_machine_folder(
    sandbox: &Sandbox,
    name: &str,
) {
    let folder: PathBuf = sandbox.home.join(".local/share/mvm/vms").join(name);
    fs::create_dir_all(folder.join("shared").as_path())
        .expect("the machine folder must be creatable");
    fs::write(folder.join("disk.qcow2").as_path(), "disk\n")
        .expect("the disk file must be writable");
    fs::write(folder.join("meta.json").as_path(), "{}")
        .expect("the metadata file must be writable");
    fs::write(folder.join("shared/kept.txt").as_path(), "kept\n")
        .expect("the shared file must be writable");
}

/// Write one valid provider record into the sandbox's own record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeRecord = (sandbox, name, provider) => { mkdirSync(sandbox.records); writeFileSync(join(sandbox.records, `${name}.json`), JSON.stringify(record)); };
/// ```
fn write_record(
    sandbox: &Sandbox,
    name: &str,
    provider: &str,
) {
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the provider-record folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(PROVIDER_RECORD_VERSION));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("provider".to_owned(), Value::from(provider));
    object.insert("state".to_owned(), Value::from("ready"));
    object.insert("attempt".to_owned(), Value::from("attempt-1"));
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00+00:00"),
    );
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("processStart".to_owned(), Value::from("0"));
    fs::write(
        sandbox.records.join(format!("{name}.json")).as_path(),
        Value::Object(object).to_string(),
    )
    .expect("the record must be writable");
}

/// Write a kept template,
/// one backing link of this machine,
/// one of another,
/// and one base image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeTemplatesAndImage = (sandbox, machine) => { ... };
/// ```
fn write_templates_and_image(
    sandbox: &Sandbox,
    machine: &str,
) {
    let templates: PathBuf = sandbox.home.join(".local/share/mvm/run-commit");
    fs::create_dir_all(templates.as_path()).expect("the templates folder must be creatable");
    fs::write(templates.join("wt-keep.qcow2").as_path(), "template\n")
        .expect("the template must be writable");
    fs::write(
        templates
            .join(format!(".wt-keep.{machine}.backing.qcow2"))
            .as_path(),
        "backing\n",
    )
    .expect("the machine's backing link must be writable");
    fs::write(
        templates.join(".wt-keep.other.backing.qcow2").as_path(),
        "other\n",
    )
    .expect("the other backing link must be writable");
    let images: PathBuf = sandbox.home.join(".cache/mvm/images");
    fs::create_dir_all(images.as_path()).expect("the images folder must be creatable");
    fs::write(images.join("template-ubuntu.qcow2").as_path(), "image\n")
        .expect("the base image must be writable");
}

/// Remove and rewrite one sandbox's world before a program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepare = (sandbox, scenario, setup) => { clear...; writeScenario...; setup(sandbox); };
/// ```
fn prepare(
    sandbox: &Sandbox,
    scenario: &Value,
    setup: &dyn Fn(&Sandbox),
) {
    make_writable(sandbox.home.as_path());
    let _ = fs::remove_dir_all(sandbox.home.as_path());
    let _ = fs::remove_dir_all(sandbox.records.as_path());
    fs::create_dir_all(sandbox.home.as_path()).expect("the home folder must be creatable");
    let _ = fs::remove_file(sandbox.state.join("state.json").as_path());
    let _ = fs::remove_file(sandbox.state.join("calls.jsonl").as_path());
    let _ = fs::remove_dir_all(sandbox.state.join("defined").as_path());
    let _ = fs::remove_dir_all(sandbox.state.join("shut-down").as_path());
    let _ = fs::remove_file(sandbox.node_marker.as_path());
    let _ = fs::remove_file(sandbox.node_args.as_path());
    fs::write(
        sandbox.state.join("scenario.json").as_path(),
        scenario.to_string(),
    )
    .expect("the scenario must be writable");
    setup(sandbox);
}

/// Replace the timestamp of every info line with `TIME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalize = (text) => text.replace(/^\[info\] \[[^\]]+\] /gm, '[info] [TIME] ');
/// ```
fn normalized_info_times(text: &str) -> String {
    let mut out = String::new();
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

/// Read every path and file under the home folder,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap(...);
/// ```
fn walk_entries(
    root: &Path,
    current: &Path,
    entries: &mut Vec<(String, bool, Vec<u8>)>,
) {
    let mut names: Vec<PathBuf> = match fs::read_dir(current) {
        Ok(found) => found.flatten().map(|entry| return entry.path()).collect(),
        Err(_) => return,
    };
    names.sort();
    for path in names {
        let relative: String = path
            .strip_prefix(root)
            .expect("a walked path stands under the root")
            .to_string_lossy()
            .into_owned();
        let metadata =
            fs::symlink_metadata(path.as_path()).expect("a walked entry must be readable");
        if metadata.is_dir() {
            entries.push((relative, true, Vec::new()));
            walk_entries(root, path.as_path(), entries);
        } else if metadata.is_symlink() {
            let target: PathBuf =
                fs::read_link(path.as_path()).expect("a walked symbolic link must be readable");
            entries.push((
                relative,
                false,
                target.to_string_lossy().into_owned().into_bytes(),
            ));
        } else {
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("a walked file must be readable");
            entries.push((relative, false, bytes));
        }
    }
}

/// The files and paths under one home folder.
fn home_snapshot(home: &Path) -> Vec<(String, bool, Vec<u8>)> {
    let mut entries: Vec<(String, bool, Vec<u8>)> = Vec::new();
    walk_entries(home, home, &mut entries);
    return entries;
}

/// The sorted file names and bytes in one provider-record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const snapshot = (dir) => { try { return readdirSync(dir).sort().map(n => [n, readFileSync(join(dir, n))]); } catch (e) { if (e.code === 'ENOENT') return []; throw e; } };
/// ```
fn record_snapshot(records: &Path) -> Vec<(String, Vec<u8>)> {
    let entries = match fs::read_dir(records) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => panic!("the record folder must be readable: {error}"),
    };
    let mut snapshot: Vec<(String, Vec<u8>)> = Vec::new();
    for item in entries.flatten() {
        let path: PathBuf = item.path();
        if path.is_file() {
            let name: String = item.file_name().to_string_lossy().into_owned();
            let bytes: Vec<u8> =
                fs::read(path.as_path()).expect("a file in the record folder must be readable");
            snapshot.push((name, bytes));
        }
    }
    snapshot.sort();
    return snapshot;
}

/// Remove logger notices a loaded host can add to a program's standard error.
/// What:
///     `fn without_logger_notices` drops every line starting `logger notice:`.
///     Its sibling is `normalized_info_times`,
/// which removes the clock reading from stdout.
/// Why:
///     Today's logger prints that notice when its own file probe misses its five-second bound on a busy disk,
///     which is not a word of the destroy's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutLoggerNotices = (text) => text.split('\n').filter((line) => !line.startsWith('logger notice:')).join('\n');
/// ```
fn without_logger_notices(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("logger notice:") {
            continue;
        }
        out.push_str(line);
    }
    return out;
}

/// One program's complete result and world after its destroy ran.
struct Snapshot {
    /// Exit status the program reported.
    status: Option<i32>,
    /// Standard output with info timestamps replaced.
    stdout: String,
    /// Standard error.
    stderr: String,
    /// The stand-in's call log.
    calls: String,
    /// The stand-in's state file after the run.
    state: String,
    /// Every path and file left under the home folder.
    home: Vec<(String, bool, Vec<u8>)>,
    /// Every file left in the provider-record folder.
    records: Vec<(String, Vec<u8>)>,
}

/// Run one program over a freshly prepared world and snapshot its answer and world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runOne = (program, words, args, sandbox, scenario, setup, extraEnv) => { prepare(...); const out = spawn(...); return snapshot; };
/// ```
fn run_one(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    scenario: &Value,
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
) -> Snapshot {
    prepare(sandbox, scenario, setup);
    let output: Output = program_command(program, words, args, sandbox, extra_env)
        .output()
        .expect("the program must start");
    let calls: String =
        fs::read_to_string(sandbox.state.join("calls.jsonl").as_path()).unwrap_or_default();
    let state: String =
        fs::read_to_string(sandbox.state.join("state.json").as_path()).unwrap_or_default();
    return Snapshot {
        status: output.status.code(),
        stdout: normalized_info_times(String::from_utf8_lossy(output.stdout.as_slice()).as_ref()),
        stderr: without_logger_notices(String::from_utf8_lossy(output.stderr.as_slice()).as_ref()),
        calls,
        state,
        home: home_snapshot(sandbox.home.as_path()),
        records: record_snapshot(sandbox.records.as_path()),
    };
}

/// Compare both programs over the same prepared world and answer the Rust world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, scenario, setup, extraEnv) => { const rust = runRust; expectNoNode; const ts = runTs; compare; return rust; };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    scenario: &Value,
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
) -> Snapshot {
    return check_both_to(name, args, scenario, setup, extra_env, true);
}

/// Run both programs over one world and compare the chosen fields.
/// What:
///     `fn check_both_to` runs the Rust program first,
///     requires no Node trap,
///     resets the world and runs today's program,
///     then compares the answers,
///     calls,
///     stand-in state,
///     provider records and,
///     when asked,
///     the home files.
///     Its sibling `check_both` always compares the home files.
/// Why:
///     One helper keeps the world reset identical for both programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBothTo = (name, args, scenario, setup, extraEnv, compareHome) => { ... };
/// ```
fn check_both_to(
    name: &str,
    args: &[&str],
    scenario: &Value,
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
    compare_home: bool,
) -> Snapshot {
    let sandbox: Sandbox = make_sandbox("mvm-libvirt-destroy-");
    let rust_snapshot: Snapshot = run_one(
        Path::new(BIN),
        &[],
        args,
        &sandbox,
        scenario,
        setup,
        extra_env,
    );
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_snapshot: Snapshot = run_one(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &sandbox,
        scenario,
        setup,
        extra_env,
    );
    assert_eq!(
        (
            rust_snapshot.status,
            rust_snapshot.stdout.as_str(),
            rust_snapshot.stderr.as_str()
        ),
        (
            ts_snapshot.status,
            ts_snapshot.stdout.as_str(),
            ts_snapshot.stderr.as_str()
        ),
        "the two programs must answer {name} alike"
    );
    assert_eq!(
        rust_snapshot.calls, ts_snapshot.calls,
        "both programs must make the same virsh calls for {name}"
    );
    assert_eq!(
        rust_snapshot.state, ts_snapshot.state,
        "both programs must leave the same stand-in state for {name}"
    );
    if compare_home {
        assert_eq!(
            rust_snapshot.home, ts_snapshot.home,
            "both programs must leave the same home files for {name}"
        );
    }
    assert_eq!(
        rust_snapshot.records, ts_snapshot.records,
        "both programs must leave the same provider records for {name}"
    );
    return rust_snapshot;
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over with no virsh call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectHandover = (name, args, extraEnv) => { const out = spawn(rust); expect(out.status).toBe(23); expect(nodeMarker).toBe(true); expect(calls).toBeUndefined(); };
/// ```
fn expect_handover(
    name: &str,
    args: &[&str],
    extra_env: &[(&str, &str)],
) {
    let sandbox: Sandbox = make_sandbox("mvm-libvirt-destroy-handover-");
    prepare(
        &sandbox,
        &scenario_with_domains(&[("mvm-dev", "running")]),
        &|inner: &Sandbox| {
            write_machine_folder(inner, "dev");
        },
    );
    let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, extra_env)
        .output()
        .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand over for {name}"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node for {name}"
    );
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "the Rust program must not start virsh before handing over for {name}"
    );
}

/// A machine with a folder,
/// shared file,
/// backing link and record is destroyed like today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('destroys one machine and leaves templates and base images', () => { ... });
/// ```
#[test]
fn destroys_one_machine_and_leaves_templates_and_base_images() {
    let snapshot: Snapshot = check_both(
        "a machine with all its files",
        &["destroy", "dev"],
        &scenario_with_domains(&[("mvm-dev", "running")]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "dev");
            write_templates_and_image(sandbox, "dev");
            write_record(sandbox, "dev", "libvirt");
            fs::write(
                sandbox.records.join(".dev.attempt-1.tmp").as_path(),
                "temporary\n",
            )
            .expect("the temporary record must be writable");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(snapshot.stdout.contains("destroying VM dev"));
    assert!(snapshot.stdout.contains("held 1 file"));
    assert!(snapshot.stdout.contains("VM dev destroyed"));
    assert!(snapshot.records.is_empty(), "the record must be gone");
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, is_dir, _)| return *is_dir && path == ".local/share/mvm/vms"),
        "the vms folder itself remains"
    );
    assert!(
        !snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path.starts_with(".local/share/mvm/vms/dev")),
        "the machine's folder must be gone"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/run-commit/wt-keep.qcow2"),
        "the kept template must remain"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".cache/mvm/images/template-ubuntu.qcow2"),
        "the base image must remain"
    );
    assert!(
        !snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path
                == ".local/share/mvm/run-commit/.wt-keep.dev.backing.qcow2"),
        "this machine's backing link must be gone"
    );
    assert!(
        snapshot.home.iter().any(|(path, _, _)| return path
            == ".local/share/mvm/run-commit/.wt-keep.other.backing.qcow2"),
        "another machine's backing link must remain"
    );
}

/// The hidden `rm` alias ends the machine exactly as `destroy` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers rm like destroy', () => { checkBoth('rm alias', ['rm', 'dev'], ...); });
/// ```
#[test]
fn answers_the_rm_alias_like_destroy() {
    let snapshot: Snapshot = check_both(
        "the rm alias",
        &["rm", "dev"],
        &scenario_with_domains(&[("mvm-dev", "running")]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "dev");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(snapshot.stdout.contains("VM dev destroyed"));
}

/// The `--by name` reading ends the named machine exactly as no reading does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('accepts the name reading', () => { checkBoth('name reading', ['destroy', '--by', 'name', 'dev'], ...); });
/// ```
#[test]
fn accepts_the_name_reading() {
    let snapshot: Snapshot = check_both(
        "the name reading",
        &["destroy", "--by", "name", "dev"],
        &scenario_with_domains(&[("mvm-dev", "running")]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "dev");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(0));
}

/// The identifier reading is refused before libvirt is asked,
/// in today's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses the id reading before libvirt', () => { checkBoth('id reading', ['destroy', '--by', 'id', 'dev'], ...); });
/// ```
#[test]
fn refuses_the_identifier_reading_before_libvirt() {
    let snapshot: Snapshot = check_both(
        "the id reading",
        &["destroy", "--by", "id", "dev"],
        &scenario_with_domains(&[("mvm-dev", "running")]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "dev");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(snapshot.calls.is_empty(), "libvirt must not be called");
    assert!(snapshot.stderr.contains("no provider identifier"));
}

/// An invalid name is refused before libvirt is asked,
/// in today's words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an invalid name before libvirt', () => { checkBoth('invalid name', ['destroy', '..'], ...); });
/// ```
#[test]
fn refuses_an_invalid_name_before_libvirt() {
    let snapshot: Snapshot = check_both(
        "an invalid name",
        &["destroy", ".."],
        &scenario_with_domains(&[("mvm-dev", "running")]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "dev");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(snapshot.calls.is_empty(), "libvirt must not be called");
    assert!(snapshot.stderr.contains("invalid VM name: .."));
}

/// A kept template name is refused as a template and names `remove-template`,
/// without removing the template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a template name', () => { checkBoth('template name', ['destroy', 'wt-keep'], ...); });
/// ```
#[test]
fn refuses_a_kept_template_name() {
    let snapshot: Snapshot = check_both(
        "a kept template name",
        &["destroy", "wt-keep"],
        &scenario_with_domains(&[]),
        &|sandbox: &Sandbox| {
            let templates: PathBuf = sandbox.home.join(".local/share/mvm/run-commit");
            fs::create_dir_all(templates.as_path())
                .expect("the templates folder must be creatable");
            fs::write(templates.join("wt-keep.qcow2").as_path(), "template\n")
                .expect("the template must be writable");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(snapshot.stderr.contains("kept local run-commit template"));
    assert!(
        snapshot
            .stderr
            .contains("mvm --backend libvirt remove-template wt-keep")
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/run-commit/wt-keep.qcow2"),
        "the template must remain"
    );
}

/// A template name with a folder standing under it is destroyed as a machine's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('removes a folder whose name matches a template', () => { checkBoth(...); });
/// ```
#[test]
fn destroys_a_folder_sharing_a_template_name() {
    let snapshot: Snapshot = check_both(
        "a folder sharing a template name",
        &["destroy", "wt-keep"],
        &scenario_with_domains(&[]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "wt-keep");
            let templates: PathBuf = sandbox.home.join(".local/share/mvm/run-commit");
            fs::create_dir_all(templates.as_path())
                .expect("the templates folder must be creatable");
            fs::write(templates.join("wt-keep.qcow2").as_path(), "template\n")
                .expect("the template must be writable");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(
        snapshot
            .stdout
            .contains("libvirt defines no machine named wt-keep")
    );
    assert!(snapshot.stdout.contains("VM wt-keep destroyed"));
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/run-commit/wt-keep.qcow2"),
        "the template must remain"
    );
}

/// A name neither libvirt defines nor the disk holds is refused with the folder named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a name neither defined nor on disk', () => { checkBoth(...); });
/// ```
#[test]
fn refuses_a_name_neither_defined_nor_on_disk() {
    let snapshot: Snapshot = check_both(
        "a missing machine",
        &["destroy", "nothing"],
        &scenario_with_domains(&[]),
        &|_sandbox: &Sandbox| {},
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(snapshot.stderr.contains("no VM named nothing"));
    assert!(snapshot.stderr.contains("does not exist"));
    assert!(
        snapshot
            .stdout
            .contains("libvirt defines no machine named nothing")
    );
}

/// A first question virsh refuses for a reason of its own stops the destroy with that reason,
/// and nothing of the machine is touched.
/// The stand-in is a shell script,
/// because the shared virsh stand-in always answers this question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('says why the first question failed', () => { checkBoth('a refused question', ['destroy', 'kept'], ...); });
/// ```
#[test]
fn says_why_the_first_question_was_refused() {
    let snapshot: Snapshot = check_both(
        "a refused first question",
        &["destroy", "kept"],
        &scenario_with_domains(&[("mvm-kept", "running")]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "kept");
        },
        &[(
            "MVM_VIRSH_COMMAND",
            "[\"/bin/sh\",\"-c\",\"echo the-question-was-refused >&2; exit 3\",\"virsh\"]",
        )],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot.stderr.contains("the-question-was-refused"),
        "{}",
        snapshot.stderr
    );
    assert_eq!(
        snapshot.stderr.matches("--connect").count(),
        1,
        "the command line names the connection once: {}",
        snapshot.stderr
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/vms/kept/disk.qcow2"),
        "the disk must remain"
    );
}

/// A failed force-stop while libvirt still reports the domain running stops the destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the running state on a failed stop', () => { ... });
/// ```
#[test]
fn stops_when_the_force_stop_fails_while_running() {
    let scenario: Value = with_field(
        scenario_with_domains(&[("mvm-busy", "running")]),
        "stopFailure",
        Value::from(STOP_REFUSED),
    );
    let snapshot: Snapshot = check_both(
        "a running domain whose stop failed",
        &["destroy", "busy"],
        &scenario,
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "busy");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(snapshot.stderr.contains("stopping VM busy did not finish"));
    assert!(
        snapshot
            .stderr
            .contains("still reports mvm-busy as running")
    );
    assert!(
        !snapshot.calls.contains("\"undefine\""),
        "the undefine must not be sent"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/vms/busy/disk.qcow2"),
        "the disk must remain"
    );
}

/// A failed force-stop on a domain libvirt reports shut off carries on to the undefine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('carries on when the stopped domain reports shut off', () => { ... });
/// ```
#[test]
fn carries_on_when_the_force_stop_fails_on_a_stopped_domain() {
    let scenario: Value = with_field(
        scenario_with_domains(&[("mvm-off", "shut off")]),
        "stopFailure",
        Value::from(STOP_REFUSED),
    );
    let snapshot: Snapshot = check_both(
        "a shut-off domain whose stop failed",
        &["destroy", "off"],
        &scenario,
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "off");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(snapshot.stdout.contains("VM off destroyed"));
}

/// A failed undefine that leaves the definition standing removes nothing from disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the definition still standing on a failed undefine', () => { ... });
/// ```
#[test]
fn stops_when_the_undefine_fails_and_the_definition_stands() {
    let scenario: Value = with_field(
        scenario_with_domains(&[("mvm-dev", "running")]),
        "undefineFailure",
        Value::from(UNDEFINE_REFUSED),
    );
    let snapshot: Snapshot = check_both(
        "a definition still standing",
        &["destroy", "dev"],
        &scenario,
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "dev");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(snapshot.stderr.contains("removing VM dev did not finish"));
    assert!(snapshot.stderr.contains("libvirt still defines mvm-dev"));
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/vms/dev/disk.qcow2"),
        "the disk must remain"
    );
}

/// A failed undefine that dropped the definition removes the folder and reports the storage left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the storage left after the definition went', () => { ... });
/// ```
#[test]
fn reports_storage_left_when_the_definition_went_and_storage_failed() {
    let scenario: Value = with_field(
        with_field(
            scenario_with_domains(&[("mvm-clone-one", "running")]),
            "undefineFailure",
            Value::from(STORAGE_REFUSED),
        ),
        "undefineDropsDefinition",
        Value::from(true),
    );
    let snapshot: Snapshot = check_both(
        "a definition that went with storage refused",
        &["destroy", "clone-one"],
        &scenario,
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "clone-one");
            write_templates_and_image(sandbox, "clone-one");
            write_record(sandbox, "clone-one", "libvirt");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot
            .stderr
            .contains("VM clone-one's definition is gone")
    );
    assert!(
        snapshot
            .stderr
            .contains("could not remove the machine's storage")
    );
    assert!(
        !snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path.starts_with(".local/share/mvm/vms/clone-one")),
        "the folder must be gone"
    );
    assert!(
        snapshot
            .records
            .iter()
            .any(|(name, _)| return name == "clone-one.json"),
        "a failed destroy must keep the record"
    );
}

/// A failed undefine followed by a failed listing reports the unknown state with both answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names both failures when the listing also failed', () => { ... });
/// ```
#[test]
fn reports_an_unknown_state_when_the_listing_also_fails() {
    let scenario: Value = with_field(
        with_field(
            scenario_with_domains(&[("mvm-dev", "running")]),
            "undefineFailure",
            Value::from(UNDEFINE_REFUSED),
        ),
        "listFailure",
        Value::from(LIST_REFUSED),
    );
    let snapshot: Snapshot = check_both(
        "a failed undefine and a failed listing",
        &["destroy", "dev"],
        &scenario,
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "dev");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(snapshot.stderr.contains("VM dev is in an unknown state"));
    assert!(snapshot.stderr.contains("the listing's answer"));
    assert!(snapshot.stderr.contains(LIST_REFUSED));
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/vms/dev/disk.qcow2"),
        "the disk must remain"
    );
}

/// A folder whose shared file cannot be removed reports the operating system's refusal and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the folder left when its removal failed', () => { ... });
/// ```
#[test]
fn reports_the_folder_left_when_removal_fails() {
    let snapshot: Snapshot = check_both(
        "a shared folder that loops on itself",
        &["destroy", "held"],
        &scenario_with_domains(&[("mvm-held", "running")]),
        &|sandbox: &Sandbox| {
            write_machine_folder(sandbox, "held");
            let shared: PathBuf = sandbox.home.join(".local/share/mvm/vms/held/shared");
            fs::remove_dir_all(shared.as_path()).expect("the shared folder must be removable");
            symlink("shared", shared.as_path()).expect("the looping shared link must be creatable");
        },
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot
            .stderr
            .contains("removing the folder of VM held did not finish")
    );
    assert!(snapshot.stderr.contains("the operating system's answer"));
    assert!(snapshot.stderr.contains("too many symbolic links"));
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/vms/held/disk.qcow2"),
        "the machine's disk must remain"
    );
}

/// A destroy that stopped after the force-stop succeeds when typed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('finishes on a second run after the stop step failed', () => { ... });
/// ```
#[test]
fn a_destroy_stopped_after_the_force_stop_ends_on_a_rerun() {
    let sandbox: Sandbox = make_sandbox("mvm-libvirt-destroy-rerun-stop-");
    let first_scenario: Value = with_field(
        scenario_with_domains(&[("mvm-dev", "running")]),
        "undefineFailure",
        Value::from(UNDEFINE_REFUSED),
    );
    let setup = |inner: &Sandbox| {
        write_machine_folder(inner, "dev");
    };
    let first: Snapshot = run_one(
        Path::new(BIN),
        &[],
        &["destroy", "dev"],
        &sandbox,
        &first_scenario,
        &setup,
        &[],
    );
    assert_eq!(
        first.status,
        Some(1),
        "the first run must stop at the undefine"
    );
    let second_scenario: Value = scenario_with_domains(&[("mvm-dev", "shut off")]);
    fs::write(
        sandbox.state.join("scenario.json").as_path(),
        second_scenario.to_string(),
    )
    .expect("the second scenario must be writable");
    let second: Output = program_command(Path::new(BIN), &[], &["destroy", "dev"], &sandbox, &[])
        .output()
        .expect("the second run must start");
    assert_eq!(second.status.code(), Some(0));
    let stdout: String = String::from_utf8_lossy(second.stdout.as_slice()).into_owned();
    assert!(stdout.contains("VM dev destroyed"));
    assert!(
        !sandbox.home.join(".local/share/mvm/vms/dev").exists(),
        "the second run must remove the folder"
    );
}

/// A destroy that stopped after the undefine removed the definition finishes when typed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('finishes on a second run after the folder removal failed', () => { ... });
/// ```
#[test]
fn a_destroy_stopped_after_the_undefine_ends_on_a_rerun() {
    let sandbox: Sandbox = make_sandbox("mvm-libvirt-destroy-rerun-undefine-");
    let scenario: Value = scenario_with_domains(&[("mvm-held", "running")]);
    prepare(&sandbox, &scenario, &|inner: &Sandbox| {
        write_machine_folder(inner, "held");
        let shared: PathBuf = inner.home.join(".local/share/mvm/vms/held/shared");
        fs::remove_dir_all(shared.as_path()).expect("the shared folder must be removable");
        symlink("shared", shared.as_path()).expect("the looping shared link must be creatable");
    });
    let first: Output = program_command(Path::new(BIN), &[], &["destroy", "held"], &sandbox, &[])
        .output()
        .expect("the first run must start");
    assert_eq!(first.status.code(), Some(1));
    let shared: PathBuf = sandbox.home.join(".local/share/mvm/vms/held/shared");
    fs::remove_file(shared.as_path()).expect("the looping shared link must be removable");
    let second: Output = program_command(Path::new(BIN), &[], &["destroy", "held"], &sandbox, &[])
        .output()
        .expect("the second run must start");
    assert_eq!(second.status.code(), Some(0));
    assert!(
        !sandbox.home.join(".local/share/mvm/vms/held").exists(),
        "the second run must remove the folder"
    );
}

/// `--all` is handed over before any virsh call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands --all over before libvirt', () => { expectHandover('--all', ['destroy', '--all'], []); });
/// ```
#[test]
fn hands_over_all_before_libvirt() {
    expect_handover("--all", &["destroy", "--all"], &[]);
}

/// `--prefix` is handed over before clap refuses it and before any virsh call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands --prefix over before libvirt', () => { expectHandover('--prefix', ['destroy', '--prefix', 'yd-', 'dev'], []); });
/// ```
#[test]
fn hands_over_prefix_before_libvirt() {
    expect_handover("--prefix", &["destroy", "--prefix", "yd-", "dev"], &[]);
}

/// A host alias is handed over before any virsh call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands a host alias over before libvirt', () => { expectHandover('--host', ['--host', 'some-host', 'destroy', 'dev'], []); });
/// ```
#[test]
fn hands_over_a_host_alias_before_libvirt() {
    expect_handover("--host", &["--host", "some-host", "destroy", "dev"], &[]);
}

/// `--verbose`,
/// another logger destination and a malformed command variable are handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands verbose, logger and malformed command over', () => { ... });
/// ```
#[test]
fn hands_over_verbose_logger_and_malformed_command() {
    expect_handover("--verbose", &["destroy", "--verbose", "dev"], &[]);
    expect_handover(
        "another logger destination",
        &["destroy", "dev"],
        &[("MONOCHROMATIC_LOG_CONSOLE", "stderr")],
    );
    expect_handover(
        "a malformed command variable",
        &["destroy", "dev"],
        &[("MVM_VIRSH_COMMAND", "not json")],
    );
}
