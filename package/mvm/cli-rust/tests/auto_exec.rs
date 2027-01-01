//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend auto exec <name> -- <command…>`,
//!     over a ready provider record of this computer and one provider's stand-in,
//!     comparing both programs' streams,
//!     exit status and provider calls.
//! Why:
//!     The Rust program answers a ready record whose provider's exec it answers itself,
//!     calls that provider's answer without copying it,
//!     and hands every other record whole to today's program before any provider is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // auto-exec.test.ts: write two identical stand-in worlds, run both programs, compare answers.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script and the stand-in's execute bit are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;
/// Declare the shared Google Cloud exec sandbox and stand-ins;
/// this binary uses only the subset the auto exec cases need.
#[allow(dead_code)]
mod gcloud_exec_support;

/// Import the Google Cloud support helpers this file uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeSandbox, openKeptConnection, startServer } from './gcloud-exec-support.ts';
/// ```
use gcloud_exec_support::{
    NAME as GCLOUD_NAME,
    PROJECT as GCLOUD_PROJECT,
    Sandbox as GcloudSandbox,
    TestServer,
    ZONE as GCLOUD_ZONE,
    make_sandbox as make_gcloud_sandbox,
    open_kept_connection,
    ordinary_instance,
    start_server,
};

/// Import the JSON value type that writes records and worlds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse and JSON.stringify.
/// ```
use serde_json::Value;
/// Import the filesystem calls that build each sandbox and read its records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import `PermissionsExt` to make the trap `node` and stand-ins executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, 0o700).
/// ```
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and its finished output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// Import the disposable folder builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
const TRAP_NODE_STATUS: i32 = 23;

/// The machine name every case routes.
const MACHINE: &str = "dev";

/// Full name of the machine the Beam world holds.
const BEAM_FULL_NAME: &str = "mvm-dev";

/// The made-up host alias every host-backend sandbox uses.
const HOST_ALIAS: &str = "made-up-host";

/// The made-up Mac alias the UTM sandbox uses.
const UTM_ALIAS: &str = "made-up-mac";

/// The Hyper-V machine name the note carries.
const HYPER_V_MACHINE: &str = "linux-1";

/// The UTM machine name the note carries.
const UTM_MACHINE: &str = "yd-01";

/// The UTM identifier the note carries.
const UTM_UUID: &str = "uuid-1";

/// The guest address the UTM stand-in reports.
const UTM_ADDRESS: &str = "192.0.2.10";

/// The guest address the Hyper-V stand-in reports.
const HYPER_V_GUEST_ADDRESS: &str = "172.25.208.61";

/// The Linux metadata record's shell.
const SHELL: &str = "/bin/bash";

/// The stand-in `virsh` script both programs start.
/// What:
///     It logs its words,
///     answers the daemon question,
///     and plays one guest agent command.
///     Its behaviour is copied from `package/mvm/cli-rust/tests/libvirt_exec.rs`
///     and `package/mvm/cli/src/fixture.fake-virsh.ts`.
/// Why:
///     The ready libvirt record routes to the libvirt exec answer without a real machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = `...answers list and guest agent calls...`;
/// ```
const VIRSH_STAND_IN: &str = r#"
const fs = require('node:fs');
const path = require('node:path');
const directory = process.env.MVM_FAKE_VIRSH_DIR;
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'calls.jsonl'), JSON.stringify(args) + '\n');
const scenario = JSON.parse(fs.readFileSync(path.join(directory, 'scenario.json'), 'utf8'));
function fail(text) {
  process.stderr.write(text + '\n');
  process.exit(1);
}
const subcommand = args[2];
if (subcommand === 'list') {
  process.exit(0);
}
if (subcommand === 'qemu-agent-command') {
  const message = JSON.parse(args[args.length - 1]);
  if (message.execute === 'guest-exec') {
    const command = message.arguments.arg[1];
    const found = /'(mvm-exec-marker-[0-9a-f]{32})'/.exec(command);
    if (found === null) fail('error: fake virsh: launch command carries no marker');
    const pid = 1000;
    fs.writeFileSync(
      path.join(directory, 'guest-state.json'),
      JSON.stringify({ pid, marker: found[1], polls: 0 }),
    );
    process.stdout.write(JSON.stringify({ return: { pid } }) + '\n');
    process.exit(0);
  }
  const statePath = path.join(directory, 'guest-state.json');
  const guest = JSON.parse(fs.readFileSync(statePath, 'utf8'));
  fs.unlinkSync(statePath);
  const output = guest.marker + '\n' + (scenario.stdout ?? '');
  process.stdout.write(JSON.stringify({
    return: {
      exited: true,
      exitcode: scenario.exitCode ?? 0,
      'out-data': Buffer.from(output, 'utf8').toString('base64'),
      'err-data': Buffer.from(scenario.stderr ?? '', 'utf8').toString('base64'),
    },
  }) + '\n');
  process.exit(0);
}
fail('error: fake virsh: unexpected subcommand ' + subcommand);
"#;

/// The guest SSH stand-in the Hyper-V world starts.
/// What:
///     It logs its words and plays one scenario's streams and status.
///     It is a stand-in of this test's own.
/// Why:
///     The Hyper-V Linux exec reaches the guest through this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guestSsh = `...writes stdout, stderr and exit code from a JSON file...`;
/// ```
const GUEST_SSH_STAND_IN: &str = r#"
const fs = require('node:fs');
const path = require('node:path');
const state = process.env.MVM_FAKE_SSH_DIR;
fs.appendFileSync(path.join(state, 'guest-ssh-calls.jsonl'), JSON.stringify(process.argv.slice(2)) + '\n');
let world = {};
try { world = JSON.parse(fs.readFileSync(path.join(state, 'guest-ssh-world.json'), 'utf8')); } catch {}
function bytesOf(chunk) {
  return chunk.textBase64 === undefined ? Buffer.from(chunk.text ?? '', 'utf8') : Buffer.from(chunk.textBase64, 'base64');
}
for (const chunk of world.stdout ?? []) process.stdout.write(bytesOf(chunk));
for (const chunk of world.stderr ?? []) process.stderr.write(bytesOf(chunk));
process.exitCode = world.exitCode ?? 0;
"#;

/// One case's disposable world.
struct World {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The short runtime folder kept alive for a host backend that needs one.
    _runtime: Option<TempDir>,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`.
    bin: PathBuf,
    /// The stand-in's state folder.
    state: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The hosts file naming a made-up host.
    hosts: PathBuf,
    /// The made-up host's root folder on this disk.
    host_root: PathBuf,
    /// The host backend's local data folder.
    data: PathBuf,
    /// The runtime folder host sockets stand in.
    runtime: PathBuf,
    /// This computer's UTM data folder.
    utm_data: PathBuf,
    /// The file the stand-in `utmctl` appends its words to.
    utm_calls: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The copy of the provider's call log the passthrough `node` takes before it starts today's program.
    calls_at_hand_over: PathBuf,
    /// Provider settings both programs read.
    env: Vec<(String, String)>,
    /// The provider's call log,
    /// when its text compares alike between two sandboxes.
    provider_log: Option<PathBuf>,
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

/// The checkout's TypeScript program path as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cliPath = () => realpathSync(join(import.meta.dirname, '../cli/src/cli.ts'));
/// ```
fn cli_path_text() -> String {
    return fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
        .expect("the checkout's TypeScript program must resolve")
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
}

/// Build one empty world with a trap `node` on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newWorld = (prefix) => ({ home, bin, state, records, ... });
/// ```
fn new_world(prefix: &str) -> World {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let data: PathBuf = root.path().join("provider-data");
    fs::create_dir_all(data.as_path()).expect("the data folder must be creatable");
    let runtime: PathBuf = root.path().join("runtime");
    fs::create_dir_all(runtime.as_path()).expect("the runtime folder must be creatable");
    let utm_data: PathBuf = root.path().join("utm-data");
    fs::create_dir_all(utm_data.as_path()).expect("the utm data folder must be creatable");
    let utm_calls: PathBuf = root.path().join("utm-calls.txt");
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
    let calls_at_hand_over: PathBuf = root.path().join("calls-at-hand-over");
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
    let env: Vec<(String, String)> = vec![(
        String::from("MVM_PROVIDER_RECORDS_DIR"),
        records.to_string_lossy().into_owned(),
    )];
    return World {
        _root: root,
        _runtime: None,
        home,
        bin,
        state,
        records,
        hosts,
        host_root,
        data,
        runtime,
        utm_data,
        utm_calls,
        node_marker,
        node_args,
        calls_at_hand_over,
        env,
        provider_log: None,
    };
}

/// Replace the trap `node` with one that marks the hand-over,
/// copies the provider's call log as it stands at that moment,
/// and runs the real Node.
/// The copy is made with shell builtins,
/// because the stand-in's `PATH` holds no other program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usePassthroughNode = (world, node) => writeFileSync(join(world.bin, 'node'), `#!/bin/sh\n...copy the log...\nexec "${node}" "$@"`);
/// ```
fn use_passthrough_node(
    world: &mut World,
    node: &Path,
) {
    let script: PathBuf = world.bin.join("node");
    let log: String = match &world.provider_log {
        Some(path) => path.display().to_string(),
        None => String::new(),
    };
    fs::write(
        script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{marker}\"\nprintf '%s\\n' \"$@\" > \"{args}\"\n: > \"{asked}\"\nif [ -f \"{log}\" ]; then while IFS= read -r line; do printf '%s\\n' \"$line\" >> \"{asked}\"; done < \"{log}\"; fi\nexec \"{node}\" \"$@\"\n",
            marker = world.node_marker.display(),
            args = world.node_args.display(),
            asked = world.calls_at_hand_over.display(),
            node = node.display()
        ),
    )
    .expect("the passthrough node must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the passthrough node must be executable");
}

/// Write one provider record into a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeRecord = (folder, name, provider, state, extra) => writeFileSync(join(folder, `${name}.json`), JSON.stringify({ version: 1, name, provider, state, attempt: 'attempt-1', createdAt: '2027-01-01T00:00:00.000Z', pid: 1, processStart: '', ...extra }));
/// ```
fn write_record_in(
    folder: &Path,
    name: &str,
    provider: &str,
    state: &str,
    extra: &[(&str, Value)],
) {
    fs::create_dir_all(folder).expect("the provider-record folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(1));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("provider".to_owned(), Value::from(provider));
    object.insert("state".to_owned(), Value::from(state));
    object.insert("attempt".to_owned(), Value::from("attempt-1"));
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00.000Z"),
    );
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("processStart".to_owned(), Value::from(""));
    for (key, value) in extra {
        object.insert((*key).to_owned(), value.clone());
    }
    fs::write(
        folder.join(format!("{name}.json")).as_path(),
        Value::Object(object).to_string(),
    )
    .expect("the provider record must be writable");
}

/// Write one ready record into a world's provider-record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeReadyRecord = (world, provider, extra = []) => writeRecord(world.records, MACHINE, provider, 'ready', extra);
/// ```
fn write_ready_record(
    world: &World,
    provider: &str,
    extra: &[(&str, Value)],
) {
    write_record_in(world.records.as_path(), MACHINE, provider, "ready", extra);
}

/// Prepare a world whose handed-over call lists every provider:
/// the hosts file names no computer,
/// so none is asked,
/// and warnings are off,
/// because today's program stamps each one with the time of its own run,
/// so two runs never print it alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forAListingOfEveryProvider = (world) => { writeFileSync(world.hosts, '{"hosts":{}}'); world.env.push(['MVM_HOSTS_FILE', world.hosts], ['MONOCHROMATIC_WARN', 'false']); };
/// ```
fn for_a_listing_of_every_provider(world: &mut World) {
    fs::write(world.hosts.as_path(), "{\"hosts\":{}}\n").expect("the hosts file must be writable");
    world.env.push((
        String::from("MVM_HOSTS_FILE"),
        world.hosts.to_string_lossy().into_owned(),
    ));
    world
        .env
        .push((String::from("MONOCHROMATIC_WARN"), String::from("false")));
}

/// Add a Podman stand-in and its settings to one world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addPodman = (world, body) => { writeFileSync(standIn, `const fs = require('node:fs'); fs.appendFileSync(...); ${body}`); world.env.push(['MVM_PODMAN_COMMAND', JSON.stringify([node, standIn])], ['MVM_FAKE_PODMAN_DIR', world.state]); };
/// ```
fn add_podman(
    world: &mut World,
    body: &str,
) {
    let text: String = format!(
        "const fs = require('node:fs');\nconst dir = process.env.MVM_FAKE_PODMAN_DIR;\nfs.appendFileSync(dir + '/calls.jsonl', JSON.stringify(process.argv.slice(2)) + '\\n');\n{body}\n"
    );
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = world.bin.join("podman-stand-in.cjs");
    fs::write(stand_in.as_path(), text).expect("the stand-in must be writable");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    world
        .env
        .push((String::from("MVM_PODMAN_COMMAND"), encoded));
    world.env.push((
        String::from("MVM_FAKE_PODMAN_DIR"),
        world.state.to_string_lossy().into_owned(),
    ));
    world.provider_log = Some(world.state.join("calls.jsonl"));
}

/// Add the Beam stand-in and its world to one world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addBeam = (world, worldValue) => { writeFileSync(join(world.state, 'world.json'), JSON.stringify(worldValue)); world.env.push(['MVM_BEAM_COMMAND', JSON.stringify([node, fixture])], ['MVM_FAKE_BEAM_DIR', world.state]); };
/// ```
fn add_beam(
    world: &mut World,
    world_value: &Value,
) {
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    fs::write(
        world.state.join("world.json").as_path(),
        world_value.to_string(),
    )
    .expect("the Beam world must be writable");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    world.env.push((String::from("MVM_BEAM_COMMAND"), encoded));
    world.env.push((
        String::from("MVM_FAKE_BEAM_DIR"),
        world.state.to_string_lossy().into_owned(),
    ));
    world.provider_log = Some(world.state.join("calls.jsonl"));
}

/// Add the libvirt stand-in,
/// its scenario and the machine's metadata to one world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addLibvirt = (world, scenario) => { writeFileSync(join(world.state, 'scenario.json'), scenario); ... };
/// ```
fn add_libvirt(
    world: &mut World,
    scenario: &str,
) {
    let node: PathBuf = node_on_path();
    fs::write(world.state.join("scenario.json").as_path(), scenario)
        .expect("the scenario must be writable");
    let stand_in: PathBuf = world.bin.join("virsh-stand-in.cjs");
    fs::write(stand_in.as_path(), VIRSH_STAND_IN).expect("the stand-in must be writable");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    world
        .env
        .push((String::from("MVM_VIRSH_COMMAND"), encoded.clone()));
    world
        .env
        .push((String::from("MVM_QEMU_IMG_COMMAND"), encoded));
    world.env.push((
        String::from("MVM_FAKE_VIRSH_DIR"),
        world.state.to_string_lossy().into_owned(),
    ));
    let machine_folder: PathBuf = world
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(MACHINE);
    fs::create_dir_all(machine_folder.as_path()).expect("the machine folder must be creatable");
    fs::write(
        machine_folder.join("meta.json").as_path(),
        format!(
            "{{\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"defaultUser\":\"user\",\"image\":\"ubuntu\",\"osFamily\":\"linux\",\"shell\":\"{SHELL}\"}}"
        ),
    )
    .expect("the metadata record must be writable");
}

/// Add the Hyper-V stand-ins,
/// their host world and the Linux machine's note to one world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addHyperV = (world) => { write hosts.jsonc and notes attempt-linux-1.json; write world files; set MVM_HOST_* and MVM_HYPER_V_GUEST_SSH_COMMAND; };
/// ```
fn add_hyper_v(world: &mut World) {
    let node: PathBuf = node_on_path();
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("axhv-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    world.runtime = runtime_dir.path().to_path_buf();
    world._runtime = Some(runtime_dir);
    let hosts_text: String =
        format!("{{\n  \"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"hyper-v\"]}}}}\n}}\n");
    fs::write(world.hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let node_text: String = node
        .to_str()
        .expect("the Node path must be UTF-8")
        .to_owned();
    let stand_in_text: String = stand_in
        .to_str()
        .expect("the stand-in path must be UTF-8")
        .to_owned();
    let ssh_words: Vec<String> = vec![node_text.clone(), stand_in_text.clone()];
    let ssh_command: String =
        serde_json::to_string(&ssh_words).expect("the stand-in command must encode as JSON");
    let scp_words: Vec<String> = vec![node_text.clone(), stand_in_text, String::from("--scp")];
    let scp_command: String =
        serde_json::to_string(&scp_words).expect("the scp stand-in must encode as JSON");
    let guest_script: PathBuf = world._root.path().join("guest-ssh.cjs");
    fs::write(guest_script.as_path(), GUEST_SSH_STAND_IN)
        .expect("the guest ssh stand-in must be writable");
    let guest_words: Vec<String> = vec![
        node_text,
        guest_script
            .to_str()
            .expect("the guest ssh script path must be UTF-8")
            .to_owned(),
    ];
    let guest_ssh_command: String =
        serde_json::to_string(&guest_words).expect("the guest command must encode as JSON");
    fs::write(
        world.state.join(format!("{HOST_ALIAS}.json")).as_path(),
        "{\"mode\":\"ok\"}",
    )
    .expect("the host world must be writable");
    fs::write(
        world
            .state
            .join("guest-ssh-world.json")
            .as_path(),
        "{\"stdout\":[{\"text\":\"hv-out\\n\"}],\"stderr\":[{\"text\":\"hv-err\\n\"}],\"exitCode\":7}",
    )
    .expect("the guest world must be writable");
    let notes_folder: PathBuf = world.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let folder: String = format!("{}/{HYPER_V_MACHINE}", world.host_root.display());
    let attempt: String = format!("attempt-{HYPER_V_MACHINE}");
    let mut note = serde_json::Map::new();
    note.insert("attempt".to_owned(), Value::from(attempt.clone()));
    note.insert("backend".to_owned(), Value::from("hyper-v"));
    note.insert("computer".to_owned(), Value::from("made-up-computer"));
    note.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    note.insert("folder".to_owned(), Value::from(folder.clone()));
    note.insert(
        "machineId".to_owned(),
        Value::from(format!("id-{HYPER_V_MACHINE}")),
    );
    note.insert("name".to_owned(), Value::from(HYPER_V_MACHINE));
    note.insert("pid".to_owned(), Value::from(1));
    note.insert("state".to_owned(), Value::from("ready"));
    fs::write(
        notes_folder.join(format!("{attempt}.json")).as_path(),
        Value::Object(note).to_string(),
    )
    .expect("the note file must be writable");
    fs::write(
        format!("{folder}\\guest-ip.txt").as_str(),
        HYPER_V_GUEST_ADDRESS,
    )
    .expect("the guest address file must be writable");
    let scp_log: PathBuf = world.state.join("scp-calls.log");
    world.env.push((
        String::from("XDG_RUNTIME_DIR"),
        world.runtime.to_string_lossy().into_owned(),
    ));
    world.env.push((
        String::from("MVM_FAKE_HOST_ALIAS"),
        String::from(HOST_ALIAS),
    ));
    world.env.push((
        String::from("MVM_FAKE_SSH_DIR"),
        world.state.to_string_lossy().into_owned(),
    ));
    world.env.push((
        String::from("MVM_HOST_ROOT_FOLDER"),
        world.host_root.to_string_lossy().into_owned(),
    ));
    world.env.push((
        String::from("MVM_HOSTS_FILE"),
        world.hosts.to_string_lossy().into_owned(),
    ));
    world
        .env
        .push((String::from("MVM_HOST_SSH_COMMAND"), ssh_command));
    world
        .env
        .push((String::from("MVM_HOST_SCP_COMMAND"), scp_command));
    world.env.push((
        String::from("MVM_FAKE_SCP_LOG"),
        scp_log.to_string_lossy().into_owned(),
    ));
    world.env.push((
        String::from("MVM_HYPER_V_GUEST_SSH_COMMAND"),
        guest_ssh_command,
    ));
    world.env.push((
        String::from("MVM_HYPER_V_DATA_DIR"),
        world.data.to_string_lossy().into_owned(),
    ));
    world.env.push((
        String::from("MVM_HOST_COMMAND_TIMEOUT_MS"),
        String::from("30000"),
    ));
    world.env.push((
        String::from("MVM_HOST_CONNECTION_IDLE_SECONDS"),
        String::from("30"),
    ));
    world.env.push((
        String::from("MVM_HOST_CONNECTION_PROBE_MS"),
        String::from("500"),
    ));
    world.env.push((
        String::from("MVM_WINDOWS_EXEC_START_TIMEOUT_MS"),
        String::from("30000"),
    ));
    world.env.push((
        String::from("MVM_WINDOWS_EXEC_RETRY_DELAY_MS"),
        String::from("1"),
    ));
    world
        .env
        .push((String::from("MONOCHROMATIC_WARN"), String::from("false")));
    world.env.push((
        String::from("MONOCHROMATIC_LOG_CONSOLE"),
        String::from("off"),
    ));
}

/// Add the UTM stand-ins,
/// their Mac world and a Linux guest's note to one world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addUtm = (world) => { write hosts.jsonc, note attempt-1.json, utmctl stand-in and guest stand-in; set MVM_HOST_* and MVM_UTM_*; };
/// ```
fn add_utm(world: &mut World) {
    let node: PathBuf = node_on_path();
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("axutm-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    world.runtime = runtime_dir.path().to_path_buf();
    world._runtime = Some(runtime_dir);
    fs::write(
        world
            .state
            .join("guest-ssh-world.json")
            .as_path(),
        "{\"stdout\":[{\"text\":\"utm-out\\n\"}],\"stderr\":[{\"text\":\"utm-err\\n\"}],\"exitCode\":6}",
    )
    .expect("the guest world must be writable");
    fs::write(
        world.state.join("ip-address-answer").as_path(),
        format!("{UTM_ADDRESS}\n"),
    )
    .expect("the address answer must be writable");
    let utmctl_script: PathBuf = world._root.path().join("utmctl-stand-in.sh");
    let utm_calls: String = world.utm_calls.to_string_lossy().into_owned();
    let state_text: String = world.state.to_string_lossy().into_owned();
    fs::write(
        utmctl_script.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{utm_calls}'\nif [ \"$1\" = list ]; then\n  printf 'UUID Status Name\\n'\nelif [ \"$1\" = ip-address ]; then\n  cat '{state_text}/ip-address-answer'\nelse\n  printf 'unexpected utmctl call: %s\\n' \"$*\" >&2\n  exit 1\nfi\n"
        ),
    )
    .expect("the utmctl stand-in must be writable");
    fs::set_permissions(utmctl_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the utmctl stand-in must be executable");
    let hosts_text: String =
        format!("{{\n  \"hosts\":{{\"{UTM_ALIAS}\":{{\"backends\":[\"utm\"]}}}}\n}}\n");
    fs::write(world.hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let host_stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let ssh_words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        host_stand_in
            .to_str()
            .expect("the host stand-in path must be UTF-8")
            .to_owned(),
    ];
    let ssh_command: String =
        serde_json::to_string(&ssh_words).expect("the host stand-in must encode as JSON");
    let utmctl_words: Vec<String> = vec![
        String::from("sh"),
        utmctl_script
            .to_str()
            .expect("the utmctl script path must be UTF-8")
            .to_owned(),
    ];
    let utmctl_command: String =
        serde_json::to_string(&utmctl_words).expect("the utmctl command must encode as JSON");
    let guest_script: PathBuf = world._root.path().join("guest-ssh-stand-in.cjs");
    fs::write(guest_script.as_path(), GUEST_SSH_STAND_IN)
        .expect("the guest stand-in must be writable");
    let guest_words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        guest_script
            .to_str()
            .expect("the guest script path must be UTF-8")
            .to_owned(),
    ];
    let guest_ssh_command: String =
        serde_json::to_string(&guest_words).expect("the guest command must encode as JSON");
    let notes_folder: PathBuf = world.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut note = serde_json::Map::new();
    note.insert("attempt".to_owned(), Value::from("attempt-1"));
    note.insert("backend".to_owned(), Value::from("utm"));
    note.insert("computer".to_owned(), Value::from("computer-one"));
    note.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    note.insert(
        "folder".to_owned(),
        Value::from(format!("{}/attempt-1", world.host_root.display())),
    );
    note.insert("machineId".to_owned(), Value::from(UTM_UUID));
    note.insert("name".to_owned(), Value::from(UTM_MACHINE));
    note.insert("pid".to_owned(), Value::from(1));
    note.insert("state".to_owned(), Value::from("ready"));
    fs::write(
        notes_folder.join("attempt-1.json").as_path(),
        Value::Object(note).to_string(),
    )
    .expect("the note file must be writable");
    world.env.push((
        String::from("XDG_RUNTIME_DIR"),
        world.runtime.to_string_lossy().into_owned(),
    ));
    world
        .env
        .push((String::from("MVM_FAKE_HOST_ALIAS"), String::from(UTM_ALIAS)));
    world.env.push((
        String::from("MVM_FAKE_SSH_DIR"),
        world.state.to_string_lossy().into_owned(),
    ));
    world.env.push((
        String::from("MVM_HOST_ROOT_FOLDER"),
        world.host_root.to_string_lossy().into_owned(),
    ));
    world.env.push((
        String::from("MVM_HOSTS_FILE"),
        world.hosts.to_string_lossy().into_owned(),
    ));
    world
        .env
        .push((String::from("MVM_HOST_SSH_COMMAND"), ssh_command));
    world.env.push((
        String::from("MVM_HOST_COMMAND_TIMEOUT_MS"),
        String::from("30000"),
    ));
    world.env.push((
        String::from("MVM_HOST_CONNECTION_IDLE_SECONDS"),
        String::from("30"),
    ));
    world.env.push((
        String::from("MVM_HOST_CONNECTION_PROBE_MS"),
        String::from("500"),
    ));
    world
        .env
        .push((String::from("MVM_UTMCTL_COMMAND"), utmctl_command));
    world
        .env
        .push((String::from("MVM_UTMCTL_TIMEOUT_MS"), String::from("30000")));
    world.env.push((
        String::from("MVM_UTM_DATA_DIR"),
        world.utm_data.to_string_lossy().into_owned(),
    ));
    world
        .env
        .push((String::from("MVM_UTM_SSH_COMMAND"), guest_ssh_command));
    world
        .env
        .push((String::from("MONOCHROMATIC_WARN"), String::from("false")));
}

/// Build the command that runs one of the two programs for `--backend auto`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, world) => spawn(program, [...words, '--backend', 'auto', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    world: &World,
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "auto"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", world.home.as_os_str());
    command.env("PATH", world.bin.as_os_str());
    for (name, value) in &world.env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

/// Run the Rust program over one world and require it started no Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runRust = (world, args) => { const output = spawnSync(BIN, ['--backend', 'auto', ...args], { env }); assert(!existsSync(world.nodeMarker)); return output; };
/// ```
fn run_rust(
    world: &World,
    args: &[&str],
) -> Output {
    let output: Output = program_command(Path::new(BIN), &[], args, world)
        .output()
        .expect("the Rust program must start");
    assert!(
        !world.node_marker.exists(),
        "the Rust program must answer {args:?} without starting Node; trap args: {}",
        fs::read_to_string(world.node_args.as_path()).unwrap_or_default()
    );
    return output;
}

/// Run today's TypeScript program directly over one world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runTypeScript = (world, args) => spawnSync(node, [cliPath, '--backend', 'auto', ...args], { env });
/// ```
fn run_typescript(
    world: &World,
    args: &[&str],
) -> Output {
    let node: PathBuf = node_on_path();
    let cli_text: String = cli_path_text();
    return program_command(node.as_path(), &[cli_text.as_str()], args, world)
        .output()
        .expect("the TypeScript program must start");
}

/// Assert both programs printed the same streams and ended with the same status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const assertSameAnswer = (name, rustOutput, tsOutput) => assert.deepEqual([rustOutput.status, rustOutput.stdout, rustOutput.stderr], [tsOutput.status, tsOutput.stdout, tsOutput.stderr]);
/// ```
fn assert_same_answer(
    name: &str,
    rust_output: &Output,
    ts_output: &Output,
) {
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

/// Read one world's provider call log,
/// or empty text when the provider was never called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logOf = (world) => world.providerLog === undefined ? '' : readFileSync(world.providerLog, 'utf8');
/// ```
fn log_of(world: &World) -> String {
    return match &world.provider_log {
        Some(path) => fs::read_to_string(path.as_path()).unwrap_or_default(),
        None => String::new(),
    };
}

/// Assert a handed-over call asked the provider nothing before today's program started,
/// and asked in all exactly what today's program asks on its own,
/// so nothing is asked twice.
/// The passthrough `node` of `rust_world` wrote the copy this reads;
/// both programs have run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const assertNothingAskedTwice = (rustWorld, tsWorld) => { assert.equal(readFileSync(rustWorld.callsAtHandOver, 'utf8'), ''); assert.equal(logOf(rustWorld), logOf(tsWorld)); };
/// ```
fn assert_nothing_asked_twice(
    rust_world: &World,
    ts_world: &World,
) {
    let asked_before: String = fs::read_to_string(rust_world.calls_at_hand_over.as_path())
        .expect("the passthrough node must have copied the provider's log before starting Node");
    assert_eq!(
        asked_before, "",
        "the Rust program must ask the provider nothing before the hand-over"
    );
    assert_eq!(
        log_of(rust_world),
        log_of(ts_world),
        "the handed-over call must ask the provider what today's program asks"
    );
}

/// Build a Beam world holding one running `mvm-dev` machine with one command answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beamWorld = (stdout) => ({ machines: { 'mvm-dev': { name: 'mvm-dev', status: 'running', spec: { cpu: 4000, memory: 8192, cpu_tier: 'spot' } } }, execReply: { exit_code: 3, stdout, stderr: 'beam-err\n' } });
/// ```
fn beam_world() -> Value {
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(4_000));
    spec.insert("memory".to_owned(), Value::from(8_192));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    let mut machine = serde_json::Map::new();
    machine.insert("name".to_owned(), Value::from(BEAM_FULL_NAME));
    machine.insert("status".to_owned(), Value::from("running"));
    machine.insert("spec".to_owned(), Value::Object(spec));
    let mut machines = serde_json::Map::new();
    machines.insert(BEAM_FULL_NAME.to_owned(), Value::Object(machine));
    let mut reply = serde_json::Map::new();
    reply.insert("exit_code".to_owned(), Value::from(3));
    reply.insert("stdout".to_owned(), Value::from("beam-out\n"));
    reply.insert("stderr".to_owned(), Value::from("beam-err\n"));
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machines));
    root.insert("execReply".to_owned(), Value::Object(reply));
    return Value::Object(root);
}

/// A ready Podman record answers through Podman exec without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a ready podman record without node', () => { ... });
/// ```
#[test]
fn answers_a_ready_podman_record_without_node() {
    let body: &str = "process.stdout.write('podman-out\\n'); process.stderr.write('podman-err\\n'); process.exit(4);";
    let mut rust_world: World = new_world("mvm-auto-podman-");
    add_podman(&mut rust_world, body);
    write_ready_record(&rust_world, "podman", &[]);
    let mut ts_world: World = new_world("mvm-auto-podman-ts-");
    add_podman(&mut ts_world, body);
    write_ready_record(&ts_world, "podman", &[]);
    let args: [&str; 5] = ["exec", MACHINE, "--", "uname", "-a"];
    let rust_output: Output = run_rust(&rust_world, args.as_slice());
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a ready podman record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(4));
    assert_eq!(rust_output.stdout.as_slice(), b"podman-out\n");
    assert_eq!(rust_output.stderr.as_slice(), b"podman-err\n");
    assert_eq!(
        log_of(&rust_world),
        log_of(&ts_world),
        "both programs must make the same Podman call"
    );
    assert!(
        !log_of(&rust_world).is_empty(),
        "the Podman stand-in must have been called"
    );
}

/// A ready Podman record of a gone container reports what Podman reports,
/// without Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a gone machine as today does', () => { ... });
/// ```
#[test]
fn answers_a_gone_podman_machine_as_today_does() {
    let body: &str =
        "process.stderr.write('Error: no such container: mvm-dev\\n'); process.exit(125);";
    let mut rust_world: World = new_world("mvm-auto-podman-gone-");
    add_podman(&mut rust_world, body);
    write_ready_record(&rust_world, "podman", &[]);
    let mut ts_world: World = new_world("mvm-auto-podman-gone-ts-");
    add_podman(&mut ts_world, body);
    write_ready_record(&ts_world, "podman", &[]);
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = run_rust(&rust_world, args.as_slice());
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a gone podman machine", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(125));
    assert_eq!(
        rust_output.stderr.as_slice(),
        b"Error: no such container: mvm-dev\n"
    );
}

/// A ready Beam record answers through Beam exec without starting Node.
/// The two programs hand Beam different words on purpose:
/// the Rust program wraps the command so the client's own errors can be told from the guest's,
/// as `tests/beam_exec.rs` covers,
/// so the streams and the status are compared,
/// and each program's one call must carry the guest's quoted command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a ready beam record without node', () => { ... });
/// ```
#[test]
fn answers_a_ready_beam_record_without_node() {
    let world_value: Value = beam_world();
    let mut rust_world: World = new_world("mvm-auto-beam-");
    add_beam(&mut rust_world, &world_value);
    write_ready_record(&rust_world, "beam", &[]);
    let mut ts_world: World = new_world("mvm-auto-beam-ts-");
    add_beam(&mut ts_world, &world_value);
    write_ready_record(&ts_world, "beam", &[]);
    let args: [&str; 5] = ["exec", MACHINE, "--", "uname", "-a"];
    let rust_output: Output = run_rust(&rust_world, args.as_slice());
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a ready beam record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(3));
    assert_eq!(rust_output.stdout.as_slice(), b"beam-out\n");
    assert_eq!(rust_output.stderr.as_slice(), b"beam-err\n");
    // The guest's line as `shell_line_from_words` of `src/shell_line_from_exec_words.rs` quotes it.
    let guest_line: &str = "'uname' '-a'";
    for world in [&rust_world, &ts_world] {
        let log: String = log_of(world);
        assert_eq!(log.lines().count(), 1, "Beam must be asked once: {log}");
        assert!(
            log.contains(&format!("\"{BEAM_FULL_NAME}\"")) && log.contains(guest_line),
            "the one call must carry the guest's command to the recorded machine: {log}"
        );
    }
}

/// A ready libvirt record answers through the guest agent without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a ready libvirt record without node', () => { ... });
/// ```
#[test]
fn answers_a_ready_libvirt_record_without_node() {
    let scenario: &str =
        "{\"stdout\":\"libvirt-out\\n\",\"stderr\":\"libvirt-err\\n\",\"exitCode\":5}";
    let mut rust_world: World = new_world("mvm-auto-libvirt-");
    add_libvirt(&mut rust_world, scenario);
    write_ready_record(&rust_world, "libvirt", &[]);
    let mut ts_world: World = new_world("mvm-auto-libvirt-ts-");
    add_libvirt(&mut ts_world, scenario);
    write_ready_record(&ts_world, "libvirt", &[]);
    let args: [&str; 5] = ["exec", MACHINE, "--", "uname", "-a"];
    let rust_output: Output = run_rust(&rust_world, args.as_slice());
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a ready libvirt record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(5));
    assert_eq!(rust_output.stdout.as_slice(), b"libvirt-out\n");
    assert_eq!(rust_output.stderr.as_slice(), b"libvirt-err\n");
}

/// A ready Hyper-V record answers through the Linux guest without starting Node.
/// The record names no host,
/// as one today's program writes when it adopts a machine a listing shows;
/// a record that names its host is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a ready hyper-v record without node', () => { ... });
/// ```
#[test]
fn answers_a_ready_hyper_v_record_without_node() {
    let mut rust_world: World = new_world("mvm-auto-hyper-v-");
    add_hyper_v(&mut rust_world);
    write_record_in(
        rust_world.records.as_path(),
        HYPER_V_MACHINE,
        "hyper-v",
        "ready",
        &[],
    );
    let mut ts_world: World = new_world("mvm-auto-hyper-v-ts-");
    add_hyper_v(&mut ts_world);
    write_record_in(
        ts_world.records.as_path(),
        HYPER_V_MACHINE,
        "hyper-v",
        "ready",
        &[],
    );
    let args: [&str; 5] = ["exec", HYPER_V_MACHINE, "--", "uname", "-a"];
    let rust_output: Output = run_rust(&rust_world, args.as_slice());
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a ready hyper-v record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(7));
    assert_eq!(rust_output.stdout.as_slice(), b"hv-out\n");
    assert_eq!(rust_output.stderr.as_slice(), b"hv-err\n");
}

/// Run both programs over one host backend's ready record that names its host,
/// as a create on a host computer writes it,
/// and require the Rust program to hand the call to today's program,
/// which answers through the guest on that host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handedOverToTheHost = (rustWorld, tsWorld, backend, machine, alias) => { writeRecord(..., { host: alias }); /* run both */ return rustOutput; };
/// ```
fn handed_over_record_naming_its_host(
    rust_world: &mut World,
    ts_world: &World,
    backend: &str,
    machine: &str,
    alias: &str,
) -> Output {
    let node: PathBuf = node_on_path();
    let extra: [(&str, Value); 1] = [("host", Value::from(alias))];
    write_record_in(
        rust_world.records.as_path(),
        machine,
        backend,
        "ready",
        &extra,
    );
    write_record_in(
        ts_world.records.as_path(),
        machine,
        backend,
        "ready",
        &extra,
    );
    use_passthrough_node(rust_world, node.as_path());
    let args: [&str; 5] = ["exec", machine, "--", "uname", "-a"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a {backend} record naming its host over to Node"
    );
    let ts_output: Output = run_typescript(ts_world, args.as_slice());
    assert_same_answer("a record naming its host", &rust_output, &ts_output);
    return rust_output;
}

/// A ready Hyper-V record that names its host is handed over:
/// this program's Hyper-V exec takes no host from a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a ready hyper-v record naming its host', () => { ... });
/// ```
#[test]
fn hands_over_a_ready_hyper_v_record_naming_its_host() {
    let mut rust_world: World = new_world("mvm-auto-hyper-v-host-");
    add_hyper_v(&mut rust_world);
    let mut ts_world: World = new_world("mvm-auto-hyper-v-host-ts-");
    add_hyper_v(&mut ts_world);
    let output: Output = handed_over_record_naming_its_host(
        &mut rust_world,
        &ts_world,
        "hyper-v",
        HYPER_V_MACHINE,
        HOST_ALIAS,
    );
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout.as_slice(), b"hv-out\n");
    assert_eq!(output.stderr.as_slice(), b"hv-err\n");
}

/// A ready UTM record that names its Mac is handed over:
/// this program's UTM exec takes no host from a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a ready utm record naming its host', () => { ... });
/// ```
#[test]
fn hands_over_a_ready_utm_record_naming_its_host() {
    let mut rust_world: World = new_world("mvm-auto-utm-host-");
    add_utm(&mut rust_world);
    let mut ts_world: World = new_world("mvm-auto-utm-host-ts-");
    add_utm(&mut ts_world);
    let output: Output = handed_over_record_naming_its_host(
        &mut rust_world,
        &ts_world,
        "utm",
        UTM_MACHINE,
        UTM_ALIAS,
    );
    assert_eq!(output.status.code(), Some(6));
    assert_eq!(output.stdout.as_slice(), b"utm-out\n");
    assert_eq!(output.stderr.as_slice(), b"utm-err\n");
}

/// A ready UTM record answers through the Linux guest over SSH without starting Node.
/// The record names no host,
/// as one today's program writes when it adopts a machine a listing shows;
/// a record that names its host is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a ready utm record without node', () => { ... });
/// ```
#[test]
fn answers_a_ready_utm_record_without_node() {
    let mut rust_world: World = new_world("mvm-auto-utm-");
    add_utm(&mut rust_world);
    write_record_in(
        rust_world.records.as_path(),
        UTM_MACHINE,
        "utm",
        "ready",
        &[],
    );
    let mut ts_world: World = new_world("mvm-auto-utm-ts-");
    add_utm(&mut ts_world);
    write_record_in(ts_world.records.as_path(), UTM_MACHINE, "utm", "ready", &[]);
    let args: [&str; 5] = ["exec", UTM_MACHINE, "--", "uname", "-a"];
    let rust_output: Output = run_rust(&rust_world, args.as_slice());
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a ready utm record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(6));
    assert_eq!(rust_output.stdout.as_slice(), b"utm-out\n");
    assert_eq!(rust_output.stderr.as_slice(), b"utm-err\n");
}

/// Build the command that runs one program for a Google Cloud auto exec over a kept connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gcloudCommand = (program, words, sandbox, server) => spawn(program, [...words, '--backend', 'auto', 'exec', 'dev', '--', "printf 'gcloud-out\\n'; exit 4"], { env });
/// ```
fn gcloud_auto_command(
    program: &Path,
    words: &[&str],
    sandbox: &GcloudSandbox,
    server: &TestServer,
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args([
        "--backend",
        "auto",
        "exec",
        GCLOUD_NAME,
        "--",
        "printf 'gcloud-out\\n'; exit 4",
    ]);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.runtime.as_os_str());
    command.env("CLOUDSDK_CONFIG", sandbox.config.as_os_str());
    command.env("MVM_GCLOUD_COMPUTE_API_URL", server.api_url.as_str());
    command.env("MVM_GCLOUD_DATA_DIR", sandbox.data.as_os_str());
    command.env("MVM_GCLOUD_SSH_COMMAND", sandbox.ssh_command.as_str());
    command.env("MVM_GCLOUD_EXEC_STATE", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_GCLOUD_ANSWER_PAUSE_MS", "1");
    command.env("MVM_GCLOUD_ANSWER_WAIT_MS", "3000");
    command.env("MVM_GCLOUD_SSH_READY_POLL_MS", "1");
    command.env("MVM_GCLOUD_CONNECTION_PROBE_MS", "5000");
    command.env("MVM_GCLOUD_CONNECTION_IDLE_SECONDS", "30");
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    return file_sink_off::with_file_sink_off(command);
}

/// A ready Google Cloud record answers over the kept connection,
/// taking its project and zone from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a ready gcloud record without node', () => { ... });
/// ```
#[test]
fn answers_a_ready_gcloud_record_without_node() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox: GcloudSandbox = make_gcloud_sandbox("mvm-auto-gcloud-", node.as_path());
    let ts_sandbox: GcloudSandbox = make_gcloud_sandbox("mvm-auto-gcloud-ts-", node.as_path());
    open_kept_connection(&rust_sandbox, &server, node.as_path());
    open_kept_connection(&ts_sandbox, &server, node.as_path());
    let extra: [(&str, Value); 2] = [
        ("project", Value::from(GCLOUD_PROJECT)),
        ("zone", Value::from(GCLOUD_ZONE)),
    ];
    write_record_in(
        rust_sandbox.records.as_path(),
        GCLOUD_NAME,
        "gcloud",
        "ready",
        &extra,
    );
    write_record_in(
        ts_sandbox.records.as_path(),
        GCLOUD_NAME,
        "gcloud",
        "ready",
        &extra,
    );
    let cli_text: String = cli_path_text();
    let rust_output: Output = gcloud_auto_command(Path::new(BIN), &[], &rust_sandbox, &server)
        .output()
        .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer the gcloud record without starting Node; trap args: {}",
        fs::read_to_string(rust_sandbox.node_args.as_path()).unwrap_or_default()
    );
    let ts_output: Output =
        gcloud_auto_command(node.as_path(), &[cli_text.as_str()], &ts_sandbox, &server)
            .output()
            .expect("the TypeScript program must start");
    assert_same_answer("a ready gcloud record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(4));
    assert_eq!(rust_output.stdout.as_slice(), b"gcloud-out\n");
    let rust_ran: String =
        fs::read_to_string(rust_sandbox.state.join("guest-ran.jsonl")).unwrap_or_default();
    let ts_ran: String =
        fs::read_to_string(ts_sandbox.state.join("guest-ran.jsonl")).unwrap_or_default();
    assert_eq!(
        rust_ran, ts_ran,
        "both programs must run the same guest command"
    );
    assert!(
        rust_ran.contains("gcloud-out"),
        "the guest command must have run over the kept connection"
    );
}

/// A world with no provider record hands the whole call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over when no record stands', () => { ... });
/// ```
#[test]
fn hands_over_when_no_record_stands() {
    let node: PathBuf = node_on_path();
    let mut rust_world: World = new_world("mvm-auto-none-");
    for_a_listing_of_every_provider(&mut rust_world);
    use_passthrough_node(&mut rust_world, node.as_path());
    let mut ts_world: World = new_world("mvm-auto-none-ts-");
    for_a_listing_of_every_provider(&mut ts_world);
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), &rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a world with no record over to Node"
    );
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a world with no record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(1));
    let said: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(
        said.contains(&format!("no provider record routes mvm-{MACHINE} for exec")),
        "the refusal must be the one for a name no record routes: {said}"
    );
}

/// A record whose state is `creating` hands the whole call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a creating record', () => { ... });
/// ```
#[test]
fn hands_over_a_creating_record() {
    let node: PathBuf = node_on_path();
    let body: &str = "process.exit(0);";
    let mut rust_world: World = new_world("mvm-auto-creating-");
    add_podman(&mut rust_world, body);
    write_record_in(
        rust_world.records.as_path(),
        MACHINE,
        "podman",
        "creating",
        &[],
    );
    use_passthrough_node(&mut rust_world, node.as_path());
    let mut ts_world: World = new_world("mvm-auto-creating-ts-");
    add_podman(&mut ts_world, body);
    write_record_in(
        ts_world.records.as_path(),
        MACHINE,
        "podman",
        "creating",
        &[],
    );
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), &rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a creating record over to Node"
    );
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a creating record", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(1));
    assert_nothing_asked_twice(&rust_world, &ts_world);
}

/// A record whose state is `refused` hands the whole call to today's program.
/// Today's program removes the record and then lists every provider,
/// so Podman is asked after the hand-over and must not have been asked before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a refused record', () => { ... });
/// ```
#[test]
fn hands_over_a_refused_record() {
    let node: PathBuf = node_on_path();
    let body: &str = "process.exit(0);";
    let mut rust_world: World = new_world("mvm-auto-refused-");
    add_podman(&mut rust_world, body);
    for_a_listing_of_every_provider(&mut rust_world);
    write_record_in(
        rust_world.records.as_path(),
        MACHINE,
        "podman",
        "refused",
        &[],
    );
    use_passthrough_node(&mut rust_world, node.as_path());
    let mut ts_world: World = new_world("mvm-auto-refused-ts-");
    add_podman(&mut ts_world, body);
    for_a_listing_of_every_provider(&mut ts_world);
    write_record_in(
        ts_world.records.as_path(),
        MACHINE,
        "podman",
        "refused",
        &[],
    );
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), &rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a refused record over to Node"
    );
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a refused record", &rust_output, &ts_output);
    assert_nothing_asked_twice(&rust_world, &ts_world);
    assert!(
        !log_of(&rust_world).is_empty(),
        "today's program must have listed Podman after the hand-over"
    );
    assert!(
        !rust_world.records.join(format!("{MACHINE}.json")).exists(),
        "today's program must remove the refused record"
    );
}

/// A record naming a `run-commit` command account hands the whole call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a run-commit command account record', () => { ... });
/// ```
#[test]
fn hands_over_when_the_record_names_a_run_commit_account() {
    let node: PathBuf = node_on_path();
    let body: &str = "process.stdout.write('podman-out\\n');";
    let extra: [(&str, Value); 1] = [("commandUser", Value::from("root"))];
    let mut rust_world: World = new_world("mvm-auto-run-commit-");
    add_podman(&mut rust_world, body);
    write_ready_record(&rust_world, "podman", &extra);
    use_passthrough_node(&mut rust_world, node.as_path());
    let mut ts_world: World = new_world("mvm-auto-run-commit-ts-");
    add_podman(&mut ts_world, body);
    write_ready_record(&ts_world, "podman", &extra);
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), &rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a run-commit record over to Node"
    );
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a run-commit record", &rust_output, &ts_output);
    assert_nothing_asked_twice(&rust_world, &ts_world);
}

/// A record carrying any other command account is handed over as well:
/// which accounts change the command is today's program's to decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a record carrying any command account', () => { ... });
/// ```
#[test]
fn hands_over_when_the_record_carries_any_command_account() {
    let node: PathBuf = node_on_path();
    let body: &str = "process.stdout.write('podman-out\\n');";
    let extra: [(&str, Value); 1] = [("commandUser", Value::from("made-up-account"))];
    let mut rust_world: World = new_world("mvm-auto-account-");
    add_podman(&mut rust_world, body);
    write_ready_record(&rust_world, "podman", &extra);
    use_passthrough_node(&mut rust_world, node.as_path());
    let mut ts_world: World = new_world("mvm-auto-account-ts-");
    add_podman(&mut ts_world, body);
    write_ready_record(&ts_world, "podman", &extra);
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), &rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a record carrying a command account over to Node"
    );
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer(
        "a record carrying a command account",
        &rust_output,
        &ts_output,
    );
    assert_nothing_asked_twice(&rust_world, &ts_world);
}

/// A record naming a host alias hands the whole call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a record naming a host', () => { ... });
/// ```
#[test]
fn hands_over_when_the_record_names_a_host() {
    let node: PathBuf = node_on_path();
    let body: &str = "process.stdout.write('podman-out\\n');";
    let extra: [(&str, Value); 1] = [("host", Value::from(HOST_ALIAS))];
    let mut rust_world: World = new_world("mvm-auto-host-");
    add_podman(&mut rust_world, body);
    write_ready_record(&rust_world, "podman", &extra);
    use_passthrough_node(&mut rust_world, node.as_path());
    let mut ts_world: World = new_world("mvm-auto-host-ts-");
    add_podman(&mut ts_world, body);
    write_ready_record(&ts_world, "podman", &extra);
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), &rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a record naming a host over to Node"
    );
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a record naming a host", &rust_output, &ts_output);
    assert_nothing_asked_twice(&rust_world, &ts_world);
}

/// A ready record of a provider the auto chain does not reach hands the whole call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a provider outside the chain', () => { ... });
/// ```
#[test]
fn hands_over_a_provider_the_chain_does_not_reach() {
    let node: PathBuf = node_on_path();
    let body: &str = "process.stdout.write('podman-out\\n');";
    let mut rust_world: World = new_world("mvm-auto-hetzner-");
    add_podman(&mut rust_world, body);
    write_ready_record(&rust_world, "hetzner", &[]);
    use_passthrough_node(&mut rust_world, node.as_path());
    let mut ts_world: World = new_world("mvm-auto-hetzner-ts-");
    add_podman(&mut ts_world, body);
    write_ready_record(&ts_world, "hetzner", &[]);
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output = program_command(Path::new(BIN), &[], args.as_slice(), &rust_world)
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_world.node_marker.exists(),
        "the Rust program must hand a provider outside the chain over to Node"
    );
    let ts_output: Output = run_typescript(&ts_world, args.as_slice());
    assert_same_answer("a provider outside the chain", &rust_output, &ts_output);
    assert_eq!(rust_output.status.code(), Some(1));
    assert_nothing_asked_twice(&rust_world, &ts_world);
}
