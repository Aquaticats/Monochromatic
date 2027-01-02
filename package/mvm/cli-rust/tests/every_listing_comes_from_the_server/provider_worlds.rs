//! What:
//!     Builds one disposable stand-in world for each provider whose listing the Rust program answers.
//! Why:
//!     One test walks the program's own provider list and needs the same shape of home,
//!     runtime folder and stand-in command for every provider,
//!     with a way to see which process started the provider program or opened its connection.

/// Import the helper that finds the real Node on this test process's path.
/// What:
///     `node_on_path` answers the absolute path of the `node` program the test process can start.
///     Its sibling `real_home_path` answers a path in the account's real home.
/// Why:
///     The stand-in scripts run under Node through their absolute path,
///     while the program under test gets a trap `node` on its own `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nodeOnPath } from 'node:child_process';
/// ```
use monochromatic_empty_home::{
    node_on_path,
    real_home_path,
};

/// Import the filesystem calls that build each world's folders and files.
/// What:
///     `std::fs` creates folders,
/// writes files and sets permissions.
///     Its sibling `std::fs::read_dir` lists entries.
/// Why:
///     Every stand-in world is written before the program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission bits for executable stand-in scripts.
/// What:
///     `PermissionsExt::from_mode` turns an octal mode into Unix permissions.
///     Its sibling `set_permissions` writes them onto a path.
/// Why:
///     The wrapper and trap scripts must be executable by the started program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt as _;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     Each world's folders and files are named as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the JSON value type used to write world files.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling a struct deriving `Deserialize` refuses an unknown shape.
/// Why:
///     The stand-in worlds are JSON files with the shapes their fixtures read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify.
/// ```
use serde_json::Value;

/// Import the SHA-1 digest that names the AWS credential cache file.
/// What:
///     `Sha1` is a stateful digest and `Digest` gives `new`,
/// `update` and `finalize`.
///     Their sibling `Sha256` names provider-record digests.
/// Why:
///     Installed botocore names its SSO role-credential cache file by the SHA-1 of its profile arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha1::{
    Digest,
    Sha1,
};

/// Import the disposable folder builder.
/// What:
///     `Builder` configures one `TempDir` removed on drop.
///     Its sibling `TempDir::new` uses the system temporary folder.
/// Why:
///     Each world lives in its own folder that is removed when the case ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// Import the local HTTP stand-in used by the two HTTP providers.
use crate::http_stand_in::HttpStandIn;

/// Import the helper that makes a made-up AWS account number.
use crate::writing_an_aws_stand_in::made_up_account;

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
/// What:
///     `23` stands for a program handed over to the trap `node`.
/// Why:
///     The provider listings must be answered by the Rust program without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRAP_NODE_STATUS = 23;
/// ```
const TRAP_NODE_STATUS: i32 = 23;

/// How the test proves the server answered a provider's listing.
/// What:
///     `ParentLog` names the file a wrapper writes the parent process number to before it runs the provider stand-in,
///     and `Http` says the proof reads the server's socket while the HTTP stand-in holds its request.
///     Their sibling is the stand-in world that carries one of them.
/// Why:
///     Process providers show the server started their program,
///     and HTTP providers show the server opened their connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Proof = { kind: 'parentLog'; log: string } | { kind: 'http' };
/// ```
pub(crate) enum Proof {
    /// The server's process number must be the parent written in this log.
    ParentLog {
        /// File holding one parent process number per provider program start.
        log: PathBuf,
    },
    /// The server must hold the TCP connection to this stand-in's port.
    Http,
}

/// One disposable provider stand-in world.
/// What:
///     `ProviderWorld` holds the sandbox files,
///     the environment the program reads,
///     the HTTP stand-in when the provider talks HTTP,
///     and the proof that the server answered.
/// Why:
///     Each test arm builds a fresh world so no state from one run changes the next answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProviderWorld = { root: string; runtime: string; env: Record<string, string>; http?: HttpStandIn; proof: Proof };
/// ```
pub(crate) struct ProviderWorld {
    /// The local HTTP stand-in,
    /// when this provider reaches its provider over HTTP.
    pub(crate) http: Option<HttpStandIn>,
    /// How the test proves the server answered this provider's listing.
    pub(crate) proof: Proof,
    /// The runtime folder the server's address and log live under.
    pub(crate) runtime: PathBuf,
    /// Variables handed to the program under test for this provider.
    pub(crate) env: Vec<(String, String)>,
    /// The disposable sandbox root kept alive while the world runs.
    root: TempDir,
    /// The disposable runtime folder kept alive while the world runs.
    _runtime: TempDir,
}

/// The borrowed sandbox root path.
/// What:
///     `root_path` answers the world's sandbox root.
///     Its sibling `runtime` is the public runtime path field.
/// Why:
///     The test puts each client's output and error files inside the world's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootPath = (world) => world.root;
/// ```
impl ProviderWorld {
    /// The sandbox root path.
    pub(crate) fn root_path(&self) -> &Path {
        return self.root.path();
    }
}

/// The common parts every provider world starts with.
/// What:
///     `Base` holds the sandbox root,
///     the runtime folder,
///     home and bin folders,
///     the provider-record folder and the base environment entries.
///     Its sibling is the provider-specific builder that adds its stand-in command.
/// Why:
///     Every provider gets the same empty home,
///     trap `node`,
/// short runtime path and logger switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Base = { root: TempDir; runtime: TempDir; home: string; bin: string; records: string; env: [string, string][] };
/// ```
struct Base {
    root: TempDir,
    runtime_dir: TempDir,
    runtime: PathBuf,
    home: PathBuf,
    bin: PathBuf,
    records: PathBuf,
    env: Vec<(String, String)>,
}

/// Turn one path into text for an environment value.
/// What:
///     `path_text` answers a path's UTF-8 text or panics.
///     Its sibling is `to_string_lossy` for paths that need not be UTF-8.
/// Why:
///     The test's temporary paths are UTF-8 and the program reads them as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathText = (path) => path.toString();
/// ```
fn path_text(path: &Path) -> String {
    return path
        .to_str()
        .expect("the test path must be UTF-8")
        .to_owned();
}

/// Build the common sandbox folders and base environment.
/// What:
///     `base` makes the sandbox under Cargo's test temporary folder,
///     a short runtime folder under the real home,
///     a trap `node` script in `bin`,
///     and returns the shared environment entries.
///     Its sibling is each provider's builder.
/// Why:
///     The server's socket path must fit one Unix address,
///     and the provider stand-ins need the logger's file sink turned off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const base = (prefix) => ({ root: mkdtemp(prefix), runtime: shortTempDir(), home, bin, records, env: [...] });
/// ```
fn base(prefix: &str) -> Base {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox root must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the sandbox home must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the sandbox bin folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path())
        .expect("the runtime parent folder must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("el-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
    let node_script: PathBuf = bin.join("node");
    let node_parents: PathBuf = root.path().join("node-parents.log");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$PPID\" >> '{}'\nexit {TRAP_NODE_STATUS}\n",
            node_parents.display()
        ),
    )
    .expect("the trap node script must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node script must be executable");
    let env: Vec<(String, String)> = vec![
        (String::from("HOME"), path_text(home.as_path())),
        (String::from("PATH"), path_text(bin.as_path())),
        (
            String::from("XDG_RUNTIME_DIR"),
            path_text(runtime.as_path()),
        ),
        (
            String::from("MVM_PROVIDER_RECORDS_DIR"),
            path_text(records.as_path()),
        ),
        (String::from("MONOCHROMATIC_WARN"), String::from("false")),
        (
            String::from("MONOCHROMATIC_LOG_CONSOLE"),
            String::from("off"),
        ),
        (String::from("MONOCHROMATIC_LOG_FILE"), String::from("off")),
    ];
    return Base {
        root,
        runtime_dir,
        runtime,
        home,
        bin,
        records,
        env,
    };
}

/// Put one variable into a world's environment.
/// What:
///     `set_env` replaces an existing entry or appends the new one.
///     Its sibling is building the environment list in `base`.
/// Why:
///     Each provider adds its own variables to the shared base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setEnv = (env, name, value) => { const row = env.find(([key]) => key === name); if (row) row[1] = value; else env.push([name, value]); };
/// ```
fn set_env(
    env: &mut Vec<(String, String)>,
    name: &str,
    value: &str,
) {
    for (key, current) in env.iter_mut() {
        if key == name {
            *current = value.to_owned();
            return;
        }
    }
    env.push((name.to_owned(), value.to_owned()));
}

/// Read one path relative to the TypeScript program's source folder.
/// What:
///     `fixture_path` joins `package/mvm/cli/src` and the named fixture file.
///     Its sibling is `env!("CARGO_MANIFEST_DIR")` which is this package's folder.
/// Why:
///     The stand-ins are the same TypeScript fixtures the other listing tests use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixturePath = (name) => join(import.meta.dirname, '../cli/src', name);
/// ```
fn fixture_path(relative: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src")
        .join(relative);
}

/// Write one executable wrapper that records its parent and runs a Node fixture.
/// What:
///     `parent_wrapper` writes a shell script that appends `$PPID` to a log
///     and `exec`s Node with the named fixture and the wrapper's arguments,
///     then answers that script as a JSON command array.
///     Its sibling is the trap `node` script that detects a hand-over.
/// Why:
///     The log shows whether the client or the server started the provider stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // #!/bin/sh\n// printf '%s\n' "$PPID" >> log\n// exec node fixture "$@"\n
/// ```
fn parent_wrapper(
    base: &Base,
    relative_fixture: &str,
) -> (String, PathBuf) {
    let log: PathBuf = base.root.path().join("stand-in-parents.log");
    let wrapper: PathBuf = base.bin.join("stand-in-wrapper");
    let node: PathBuf = node_on_path();
    let fixture: PathBuf = fixture_path(relative_fixture);
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$PPID\" >> '{}'\nexec '{}' '{}' \"$@\"\n",
        log.display(),
        node.display(),
        fixture.display()
    );
    fs::write(wrapper.as_path(), script).expect("the stand-in wrapper script must be writable");
    fs::set_permissions(wrapper.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the stand-in wrapper script must be executable");
    let words: Vec<String> = vec![path_text(wrapper.as_path())];
    let encoded: String =
        serde_json::to_string(&words).expect("the stand-in command must encode as JSON");
    return (encoded, log);
}

/// Build the JSON object the Beam stand-in reads as its world.
/// What:
///     `beam_world` holds one running machine with its processor and memory spec.
///     Its sibling is the fixture's own `StandInMachine` shape in `package/mvm/cli/src/backend/beam/fixture.beam-cli-stand-in.ts`.
/// Why:
///     A successful listing prints one machine row instead of only the empty-listing line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beamWorld = () => ({ machines: { 'mvm-mq-01': { name: 'mvm-mq-01', status: 'running', spec: { cpu: 4000, memory: 8192, cpu_tier: 'spot' } } } });
/// ```
fn beam_world() -> Value {
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(4_000));
    spec.insert("memory".to_owned(), Value::from(8_192));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    let mut machine = serde_json::Map::new();
    machine.insert("name".to_owned(), Value::from("mvm-mq-01"));
    machine.insert("status".to_owned(), Value::from("running"));
    machine.insert("spec".to_owned(), Value::Object(spec));
    let mut machines = serde_json::Map::new();
    machines.insert("mvm-mq-01".to_owned(), Value::Object(machine));
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machines));
    return Value::Object(root);
}

/// Build the Podman stand-in state file with one running container.
/// What:
///     `podman_state` holds one labelled `mvm` container named `mvm-mq-01`.
///     Its sibling is the fixture's own state shape in `package/mvm/cli/src/fixture.fake-podman.ts`.
/// Why:
///     A successful listing prints one container row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const podmanState = () => ({ builds: [], containers: [{ Image: 'docker.io/library/ubuntu:26.04', Labels: { mvm: 'true' }, Names: ['mvm-mq-01'], State: 'running' }], images: [] });
/// ```
fn podman_state() -> Value {
    let mut labels = serde_json::Map::new();
    labels.insert("mvm".to_owned(), Value::from("true"));
    let mut container = serde_json::Map::new();
    container.insert(
        "Image".to_owned(),
        Value::from("docker.io/library/ubuntu:26.04"),
    );
    container.insert("Labels".to_owned(), Value::Object(labels));
    container.insert(
        "Names".to_owned(),
        Value::Array(vec![Value::from("mvm-mq-01")]),
    );
    container.insert("State".to_owned(), Value::from("running"));
    let mut root = serde_json::Map::new();
    root.insert("builds".to_owned(), Value::Array(Vec::new()));
    root.insert(
        "containers".to_owned(),
        Value::Array(vec![Value::Object(container)]),
    );
    root.insert("images".to_owned(), Value::Array(Vec::new()));
    return Value::Object(root);
}

/// Build the libvirt stand-in scenario with one running domain.
/// What:
///     `virsh_scenario` holds one `mvm-mq-01` domain in state `running`.
///     Its sibling is the fixture's own scenario shape in `package/mvm/cli/src/fixture.fake-virsh.ts`.
/// Why:
///     A successful listing prints one machine row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const virshScenario = () => ({ domains: [{ name: 'mvm-mq-01', state: 'running' }] });
/// ```
fn virsh_scenario() -> Value {
    let mut domain = serde_json::Map::new();
    domain.insert("name".to_owned(), Value::from("mvm-mq-01"));
    domain.insert("state".to_owned(), Value::from("running"));
    let mut root = serde_json::Map::new();
    root.insert(
        "domains".to_owned(),
        Value::Array(vec![Value::Object(domain)]),
    );
    return Value::Object(root);
}

/// Build the Beam provider world.
/// What:
///     `beam_world_for` starts from `base`,
/// writes the stand-in world and gives the wrapper command.
///     Its sibling is the other provider worlds.
/// Why:
///     The Beam listing runs one configured command through its stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beamWorldFor = () => { const b = base('beam-'); ... return { env: b.env, proof: { kind: 'parentLog', log }, ... }; };
/// ```
fn beam_world_for_test() -> ProviderWorld {
    let mut built: Base = base("mvm-list-server-beam-");
    let state: PathBuf = built.root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the Beam state folder must be creatable");
    fs::write(state.join("world.json").as_path(), beam_world().to_string())
        .expect("the Beam world file must be writable");
    let (command, log): (String, PathBuf) =
        parent_wrapper(&built, "backend/beam/fixture.beam-cli-stand-in.ts");
    set_env(&mut built.env, "MVM_BEAM_COMMAND", command.as_str());
    set_env(
        &mut built.env,
        "MVM_FAKE_BEAM_DIR",
        path_text(state.as_path()).as_str(),
    );
    return ProviderWorld {
        http: None,
        proof: Proof::ParentLog {
            log,
        },
        runtime: built.runtime.clone(),
        env: built.env,
        root: built.root,
        _runtime: built.runtime_dir,
    };
}

/// Build the Podman provider world.
/// What:
///     `podman_world_for_test` starts from `base`,
/// writes one container state and gives the wrapper command.
/// Why:
///     The Podman listing runs one configured command through its stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const podmanWorldFor = () => { ... };
/// ```
fn podman_world_for_test() -> ProviderWorld {
    let mut built: Base = base("mvm-list-server-podman-");
    let state: PathBuf = built.root.path().join("podman-state");
    fs::create_dir_all(state.as_path()).expect("the Podman state folder must be creatable");
    fs::write(
        state.join("state.json").as_path(),
        podman_state().to_string(),
    )
    .expect("the Podman state file must be writable");
    let (command, log): (String, PathBuf) = parent_wrapper(&built, "fixture.fake-podman.ts");
    set_env(&mut built.env, "MVM_PODMAN_COMMAND", command.as_str());
    set_env(
        &mut built.env,
        "MVM_FAKE_PODMAN_DIR",
        path_text(state.as_path()).as_str(),
    );
    return ProviderWorld {
        http: None,
        proof: Proof::ParentLog {
            log,
        },
        runtime: built.runtime.clone(),
        env: built.env,
        root: built.root,
        _runtime: built.runtime_dir,
    };
}

/// Build the libvirt provider world.
/// What:
///     `libvirt_world_for_test` starts from `base`,
/// writes one domain scenario and gives the wrapper command.
/// Why:
///     The libvirt listing runs one configured virsh command through its stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const libvirtWorldFor = () => { ... };
/// ```
fn libvirt_world_for_test() -> ProviderWorld {
    let mut built: Base = base("mvm-list-server-libvirt-");
    let state: PathBuf = built.root.path().join("virsh-state");
    fs::create_dir_all(state.as_path()).expect("the virsh state folder must be creatable");
    fs::write(
        state.join("scenario.json").as_path(),
        virsh_scenario().to_string(),
    )
    .expect("the virsh scenario must be writable");
    let (command, log): (String, PathBuf) = parent_wrapper(&built, "fixture.fake-virsh.ts");
    set_env(&mut built.env, "MVM_VIRSH_COMMAND", command.as_str());
    set_env(
        &mut built.env,
        "MVM_FAKE_VIRSH_DIR",
        path_text(state.as_path()).as_str(),
    );
    return ProviderWorld {
        http: None,
        proof: Proof::ParentLog {
            log,
        },
        runtime: built.runtime.clone(),
        env: built.env,
        root: built.root,
        _runtime: built.runtime_dir,
    };
}

/// Build a host provider world for Hyper-V or Windows Sandbox.
/// What:
///     `host_world` writes a hosts file naming one host for the backend
///     and gives the ssh stand-in wrapper command and host variables.
///     Its sibling is the UTM world that adds a utmctl command and data folder.
/// Why:
///     Both host listings reach the same ssh stand-in with the same world files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostWorld = (backend) => { ... };
/// ```
fn host_world(backend: &str) -> ProviderWorld {
    let mut built: Base = base(format!("mvm-list-server-{backend}-").as_str());
    let state: PathBuf = built.root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the ssh state folder must be creatable");
    let host_root: PathBuf = built.root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let hosts: PathBuf = built.root.path().join("hosts.jsonc");
    let hosts_text: String = format!(
        "{{\n  // made-up comment\n  \"hosts\":{{\"made-up-host\":{{\"backends\":[\"{backend}\"]}}}}\n}}\n"
    );
    fs::write(hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let (command, log): (String, PathBuf) =
        parent_wrapper(&built, "backend/hosts/fixture.ssh-stand-in.ts");
    set_env(&mut built.env, "MVM_HOST_SSH_COMMAND", command.as_str());
    set_env(&mut built.env, "MVM_FAKE_HOST_ALIAS", "made-up-host");
    set_env(
        &mut built.env,
        "MVM_FAKE_SSH_DIR",
        path_text(state.as_path()).as_str(),
    );
    set_env(
        &mut built.env,
        "MVM_HOST_ROOT_FOLDER",
        path_text(host_root.as_path()).as_str(),
    );
    set_env(
        &mut built.env,
        "MVM_HOSTS_FILE",
        path_text(hosts.as_path()).as_str(),
    );
    set_env(&mut built.env, "MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
    set_env(&mut built.env, "MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
    set_env(&mut built.env, "MVM_HOST_CONNECTION_PROBE_MS", "500");
    return ProviderWorld {
        http: None,
        proof: Proof::ParentLog {
            log,
        },
        runtime: built.runtime.clone(),
        env: built.env,
        root: built.root,
        _runtime: built.runtime_dir,
    };
}

/// Build the UTM provider world.
/// What:
///     `utm_world_for_test` starts from the host world's folders and adds an empty rows file
///     and a utmctl stand-in command that prints it.
/// Why:
///     The UTM listing reads the Mac's notes and asks utmctl for its machine list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const utmWorldFor = () => { ... };
/// ```
fn utm_world_for_test() -> ProviderWorld {
    let mut built: Base = base("mvm-list-server-utm-");
    let state: PathBuf = built.root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the ssh state folder must be creatable");
    let host_root: PathBuf = built.root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let utm_data: PathBuf = built.root.path().join("utm-data");
    fs::create_dir_all(utm_data.as_path()).expect("the utm data folder must be creatable");
    let utm_rows: PathBuf = built.root.path().join("utm-rows.txt");
    fs::write(utm_rows.as_path(), "UUID Status Name\n")
        .expect("the utm rows file must be writable");
    let utm_calls: PathBuf = built.root.path().join("utm-calls.txt");
    let utmctl_script: PathBuf = built.root.path().join("utmctl-stand-in.sh");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nif [ \"$1\" = list ]; then\n  cat '{}'\nelse\n  printf 'unexpected utmctl call: %s\\n' \"$*\" >&2\n  exit 1\nfi\n",
        utm_calls.display(),
        utm_rows.display()
    );
    fs::write(utmctl_script.as_path(), script).expect("the utmctl stand-in must be writable");
    fs::set_permissions(utmctl_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the utmctl stand-in must be executable");
    let hosts: PathBuf = built.root.path().join("hosts.jsonc");
    let hosts_text: String = String::from(
        "{\n  // made-up comment\n  \"hosts\":{\"made-up-host\":{\"backends\":[\"utm\"]}}\n}\n",
    );
    fs::write(hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let (command, log): (String, PathBuf) =
        parent_wrapper(&built, "backend/hosts/fixture.ssh-stand-in.ts");
    set_env(&mut built.env, "MVM_HOST_SSH_COMMAND", command.as_str());
    set_env(&mut built.env, "MVM_FAKE_HOST_ALIAS", "made-up-host");
    set_env(
        &mut built.env,
        "MVM_FAKE_SSH_DIR",
        path_text(state.as_path()).as_str(),
    );
    set_env(
        &mut built.env,
        "MVM_HOST_ROOT_FOLDER",
        path_text(host_root.as_path()).as_str(),
    );
    set_env(
        &mut built.env,
        "MVM_HOSTS_FILE",
        path_text(hosts.as_path()).as_str(),
    );
    set_env(&mut built.env, "MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
    set_env(&mut built.env, "MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
    set_env(&mut built.env, "MVM_HOST_CONNECTION_PROBE_MS", "500");
    let utmctl_words: Vec<String> = vec![String::from("sh"), path_text(utmctl_script.as_path())];
    let utmctl_command: String =
        serde_json::to_string(&utmctl_words).expect("the utmctl command must encode as JSON");
    set_env(
        &mut built.env,
        "MVM_UTMCTL_COMMAND",
        utmctl_command.as_str(),
    );
    set_env(&mut built.env, "MVM_UTMCTL_TIMEOUT_MS", "30000");
    set_env(
        &mut built.env,
        "MVM_UTM_DATA_DIR",
        path_text(utm_data.as_path()).as_str(),
    );
    return ProviderWorld {
        http: None,
        proof: Proof::ParentLog {
            log,
        },
        runtime: built.runtime.clone(),
        env: built.env,
        root: built.root,
        _runtime: built.runtime_dir,
    };
}

/// Build the AWS credential files an Amazon listing reads.
/// What:
///     `write_aws_credentials` writes the plain SSO profile and one fresh cache file
///     named by the SHA-1 of the profile's argument JSON.
///     Its sibling is the Rust reader in `src/aws/aws_credentials.rs`.
/// Why:
///     The Rust listing signs its requests from the cached role credentials without calling the AWS CLI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeAwsCredentials = (home) => { ... };
/// ```
fn write_aws_credentials(home: &Path) {
    let account: String = made_up_account();
    let config: String = format!(
        "[profile mvm]\nsso_session = made-up-session\nsso_account_id = {account}\nsso_role_name = made-up-role\n\n[sso-session made-up-session]\nsso_start_url = https://made-up.example/start\nsso_region = us-east-1\n"
    );
    let aws_folder: PathBuf = home.join(".aws");
    fs::create_dir_all(aws_folder.as_path()).expect("the .aws folder must be creatable");
    fs::write(aws_folder.join("config").as_path(), config)
        .expect("the AWS config must be writable");
    let arguments: String = format!(
        "{{\"accountId\":\"{account}\",\"roleName\":\"made-up-role\",\"sessionName\":\"made-up-session\"}}"
    );
    let mut hasher: Sha1 = Sha1::new();
    hasher.update(arguments.as_bytes());
    let digest = hasher.finalize();
    let mut hex: String = String::new();
    for byte in digest {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    let cache_folder: PathBuf = aws_folder.join("cli").join("cache");
    fs::create_dir_all(cache_folder.as_path()).expect("the AWS cache folder must be creatable");
    let cache: String = String::from(
        "{\"ProviderType\":\"sso\",\"Credentials\":{\"AccessKeyId\":\"made-up-access-key-id\",\"SecretAccessKey\":\"made-up-secret-key\",\"SessionToken\":\"made-up-session-token\",\"Expiration\":\"2999-01-01T00:00:00Z\",\"AccountId\":\"000000000000\"}}",
    );
    let cache_text: String = cache.replace("000000000000", account.as_str());
    fs::write(
        cache_folder.join(format!("{hex}.json")).as_path(),
        cache_text,
    )
    .expect("the AWS role-credential cache must be writable");
}

/// Build the Google Cloud provider world.
/// What:
///     `gcloud_world_for_test` starts a local HTTP stand-in that answers an empty instances list,
///     writes the fresh gone-run sweep stamp and sets the project,
/// zone and API URL.
/// Why:
///     The Rust listing answers an empty zone's instances over HTTPS-shaped HTTP.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gcloudWorldFor = () => { ... };
/// ```
fn gcloud_world_for_test() -> ProviderWorld {
    let mut built: Base = base("mvm-list-server-gcloud-");
    fs::create_dir_all(built.records.as_path()).expect("the records folder must be creatable");
    fs::write(built.records.join("gcloud-gone-run-sweep-at").as_path(), "")
        .expect("the fresh sweep stamp must be writable");
    let release: PathBuf = built.root.path().join("http-release");
    let http: HttpStandIn = crate::http_stand_in::start(release, |_request| {
        return String::from("{\"items\":[]}");
    });
    let api_url: String = format!("http://127.0.0.1:{}/compute/v1", http.port);
    set_env(&mut built.env, "MVM_GCLOUD_PROJECT", "blue-example-project");
    set_env(&mut built.env, "MVM_GCLOUD_ZONES", "us-central1-a");
    set_env(
        &mut built.env,
        "MVM_GCLOUD_COMPUTE_API_URL",
        api_url.as_str(),
    );
    return ProviderWorld {
        http: Some(http),
        proof: Proof::Http,
        runtime: built.runtime.clone(),
        env: built.env,
        root: built.root,
        _runtime: built.runtime_dir,
    };
}

/// Build the Amazon provider world.
/// What:
///     `aws_world_for_test` starts a local HTTP stand-in answering regions and an empty instances list,
///     writes fresh role credentials and the AWS data and hosts files.
/// Why:
///     The Rust listing asks Amazon's EC2 Query API through its signed HTTP client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const awsWorldFor = () => { ... };
/// ```
fn aws_world_for_test() -> ProviderWorld {
    let mut built: Base = base("mvm-list-server-aws-");
    fs::create_dir_all(built.records.as_path()).expect("the records folder must be creatable");
    let data_dir: PathBuf = built.home.join("aws-data");
    fs::create_dir_all(data_dir.join("machines").as_path())
        .expect("the AWS data folder must be creatable");
    let hosts_file: PathBuf = built.root.path().join("no-hosts");
    fs::write(hosts_file.as_path(), "").expect("the empty hosts file must be writable");
    write_aws_credentials(built.home.as_path());
    let release: PathBuf = built.root.path().join("http-release");
    let http: HttpStandIn = crate::http_stand_in::start(release, |request| {
        if request.body.contains("Action=DescribeRegions") {
            return String::from(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeRegionsResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><regionInfo><item><regionName>us-east-1</regionName></item></regionInfo></DescribeRegionsResponse>",
            );
        }
        return String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><reservationSet></reservationSet></DescribeInstancesResponse>",
        );
    });
    let api_url: String = format!("http://127.0.0.1:{}", http.port);
    set_env(
        &mut built.env,
        "MVM_HOSTS_FILE",
        path_text(hosts_file.as_path()).as_str(),
    );
    set_env(
        &mut built.env,
        "MVM_AWS_DATA_DIR",
        path_text(data_dir.as_path()).as_str(),
    );
    set_env(&mut built.env, "MVM_AWS_API_URL", api_url.as_str());
    return ProviderWorld {
        http: Some(http),
        proof: Proof::Http,
        runtime: built.runtime.clone(),
        env: built.env,
        root: built.root,
        _runtime: built.runtime_dir,
    };
}

/// Build one provider's stand-in world from its backend word.
/// What:
///     `make_world` matches the backend word to its builder
///     and panics when no stand-in is written for a word the program lists.
///     Its sibling is `monochromatic_mvm::provider_words::BACKEND_WORDS`.
/// Why:
///     Walking the program's own provider list must fail loudly when a new provider has no stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeWorld = (backend) => WORLDS[backend]();
/// ```
pub(crate) fn make_world(backend: &str) -> ProviderWorld {
    return match backend {
        "beam" => beam_world_for_test(),
        "podman" => podman_world_for_test(),
        "libvirt" => libvirt_world_for_test(),
        "hyper-v" => host_world("hyper-v"),
        "utm" => utm_world_for_test(),
        "windows-sandbox" => host_world("windows-sandbox"),
        "gcloud" => gcloud_world_for_test(),
        "aws" => aws_world_for_test(),
        _ => panic!("no stand-in world is written for provider {backend}"),
    };
}
