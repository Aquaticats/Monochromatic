//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend hyper-v exec <name> -- <command…>`,
//!     over the TypeScript tests' SSH stand-in and made-up host state,
//!     comparing both programs' streams,
//!     exit status and host calls byte for byte.
//! Why:
//!     The Rust program runs a command in a Linux or Windows Hyper-V machine without starting Node,
//!     keeps today's answers and host commands,
//!     and hands over before a host is asked when a case is not its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hyper-v-exec.test.ts: write a stand-in host world and run both programs with one environment.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and its files.
use std::fs;
/// Import the buffered reader used to see one output line before the command ends.
use std::io::{
    BufRead,
    BufReader,
    Read as _,
};
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import `CommandExt` to start each program in its own process group.
use std::os::unix::process::CommandExt as _;
/// Import `ExitStatusExt` to read the signal that ended a program.
use std::os::unix::process::ExitStatusExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder,
/// its finished output and stream handles.
use std::process::{
    Command,
    Output,
    Stdio,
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

/// The made-up SSH alias every sandbox uses.
const HOST_ALIAS: &str = "made-up-host";

/// The guest address the Linux stand-in reports.
const GUEST_ADDRESS: &str = "172.25.208.61";

/// One case's disposable host world,
/// its home,
/// the trap `node` and the stand-in commands.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node`.
    bin: PathBuf,
    /// The stand-in's state folder.
    state: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The hosts file naming the made-up host.
    hosts: PathBuf,
    /// The made-up host's root folder on this disk.
    host_root: PathBuf,
    /// The runtime folder the sockets stand in.
    runtime: PathBuf,
    /// The runtime folder kept alive while the case runs.
    _runtime: TempDir,
    /// The local data folder holding Hyper-V key and upload scratch.
    data: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_HOST_SSH_COMMAND` JSON array naming the stand-in command.
    ssh_command: String,
    /// The `MVM_HOST_SCP_COMMAND` JSON array naming the stand-in scp command.
    scp_command: String,
    /// The `MVM_HYPER_V_GUEST_SSH_COMMAND` JSON array naming the guest ssh stand-in.
    guest_ssh_command: String,
    /// The log of scp copies the stand-in made.
    scp_log: PathBuf,
}

/// Find Node on this test process's `PATH`.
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

/// Parse one made-up JSON fixture text into a value.
fn json_value(text: &str) -> Value {
    return serde_json::from_str::<Value>(text).expect("the test's made-up JSON must parse");
}

/// Build the guest ssh stand-in program text.
fn guest_ssh_stand_in_text() -> String {
    return String::from(
        r#"
const fs = require('node:fs');
const path = require('node:path');
const state = process.env.MVM_FAKE_SSH_DIR;
fs.appendFileSync(path.join(state, 'guest-ssh-calls.jsonl'), JSON.stringify(process.argv.slice(2)) + '\n');
let world = {};
try { world = JSON.parse(fs.readFileSync(path.join(state, 'guest-ssh-world.json'), 'utf8')); } catch {}
function bytesOf(chunk) {
  return chunk.textBase64 === undefined ? Buffer.from(chunk.text ?? '', 'utf8') : Buffer.from(chunk.textBase64, 'base64');
}
function wait(ms) {
  return new Promise(function go(resolve) { setTimeout(resolve, ms); });
}
(async function run() {
  for (const chunk of world.stdout ?? []) {
    if ((chunk.delayMs ?? 0) > 0) await wait(chunk.delayMs);
    process.stdout.write(bytesOf(chunk));
  }
  for (const chunk of world.stderr ?? []) {
    if ((chunk.delayMs ?? 0) > 0) await wait(chunk.delayMs);
    process.stderr.write(bytesOf(chunk));
  }
  process.exitCode = world.exitCode ?? 0;
})();
"#,
    );
}

/// Build one sandbox with a trap `node` and a made-up hosts file.
fn make_sandbox(
    prefix: &str,
    node: &Path,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let data: PathBuf = root.path().join("hyper-v-data");
    fs::create_dir_all(data.as_path()).expect("the data folder must be creatable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("hv-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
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
    let hosts_text: String = format!(
        "{{\n  // made-up comment\n  \"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"hyper-v\"]}}}}\n}}\n"
    );
    fs::write(hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let stand_in_text: String = stand_in
        .to_str()
        .expect("the stand-in path must be UTF-8")
        .to_owned();
    let node_text: String = node
        .to_str()
        .expect("the Node path must be UTF-8")
        .to_owned();
    let ssh_words: Vec<String> = vec![node_text.clone(), stand_in_text.clone()];
    let ssh_command: String =
        serde_json::to_string(&ssh_words).expect("the stand-in command must encode as JSON");
    let scp_words: Vec<String> = vec![node_text.clone(), stand_in_text, String::from("--scp")];
    let scp_command: String =
        serde_json::to_string(&scp_words).expect("the scp stand-in command must encode as JSON");
    let guest_script: PathBuf = root.path().join("guest-ssh.cjs");
    fs::write(guest_script.as_path(), guest_ssh_stand_in_text())
        .expect("the guest ssh stand-in must be writable");
    let guest_words: Vec<String> = vec![
        node_text,
        guest_script
            .to_str()
            .expect("the guest ssh script path must be UTF-8")
            .to_owned(),
    ];
    let guest_ssh_command: String = serde_json::to_string(&guest_words)
        .expect("the guest ssh stand-in command must encode as JSON");
    let scp_log: PathBuf = state.join("scp-calls.log");
    fs::write(state.join("host.json").as_path(), "{\"mode\":\"ok\"}")
        .expect("the world file must be writable");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        hosts,
        host_root,
        runtime,
        _runtime: runtime_dir,
        data,
        node_marker,
        node_args,
        ssh_command,
        scp_command,
        guest_ssh_command,
        scp_log,
    };
}

/// Write the stand-in alias world file.
fn write_world(
    sandbox: &Sandbox,
    fields: Value,
) {
    let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
    fs::write(path.as_path(), fields.to_string()).expect("the host world file must be writable");
}

/// Write the guest ssh stand-in's scenario.
fn write_guest_world(
    sandbox: &Sandbox,
    fields: Value,
) {
    let path: PathBuf = sandbox.state.join("guest-ssh-world.json");
    fs::write(path.as_path(), fields.to_string())
        .expect("the guest ssh world file must be writable");
}

/// Write one ready note into a sandbox's host root and answer its folder.
fn write_ready_note(
    sandbox: &Sandbox,
    attempt: &str,
    name: &str,
    folder: &str,
    machine_id: &str,
) {
    let notes_folder: PathBuf = sandbox.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(attempt));
    object.insert("backend".to_owned(), Value::from("hyper-v"));
    object.insert("computer".to_owned(), Value::from("made-up-computer"));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder));
    object.insert("machineId".to_owned(), Value::from(machine_id));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("state".to_owned(), Value::from("ready"));
    fs::write(
        notes_folder.join(format!("{attempt}.json")).as_path(),
        Value::Object(object).to_string(),
    )
    .expect("the note file must be writable");
}

/// Write one Windows machine record into the stand-in host.
fn write_vm_record(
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

/// Write one ready Windows machine with its marker,
/// credentials and VM record.
fn write_windows_machine(
    sandbox: &Sandbox,
    name: &str,
    id: &str,
) {
    let folder: String = format!("{}/windows-{name}", sandbox.host_root.display());
    let folder_path: PathBuf = PathBuf::from(folder.as_str());
    fs::create_dir_all(folder_path.as_path()).expect("the machine folder must be creatable");
    let credentials_folder: PathBuf = sandbox.host_root.join("base");
    fs::create_dir_all(credentials_folder.as_path())
        .expect("the credentials folder must be creatable");
    let credentials_path: String = format!(
        "{}/base/windows-credentials.json",
        sandbox.host_root.display()
    );
    fs::write(
        credentials_path.as_str(),
        "{\"password\":\"made-up-password\"}",
    )
    .expect("the credentials file must be writable");
    let mut marker = serde_json::Map::new();
    marker.insert(
        "computerName".to_owned(),
        Value::from(format!("mvm-{name}")),
    );
    marker.insert("credentialsPath".to_owned(), Value::from(credentials_path));
    fs::write(
        folder_path.join("windows-machine.json").as_path(),
        Value::Object(marker).to_string(),
    )
    .expect("the machine marker must be writable");
    write_ready_note(
        sandbox,
        &format!("attempt-{name}"),
        name,
        folder.as_str(),
        id,
    );
    write_vm_record(sandbox, id, folder.as_str(), "Running");
}

/// Write one ready Linux machine with its recorded guest address.
fn write_linux_machine(
    sandbox: &Sandbox,
    name: &str,
    id: &str,
) {
    let folder: String = format!("{}/{name}", sandbox.host_root.display());
    write_ready_note(
        sandbox,
        &format!("attempt-{name}"),
        name,
        folder.as_str(),
        id,
    );
    let address_path: String = format!("{folder}\\guest-ip.txt");
    fs::write(address_path.as_str(), GUEST_ADDRESS)
        .expect("the guest address file must be writable");
}

/// Write a provider record naming a run-commit command account.
fn write_command_user_record(
    sandbox: &Sandbox,
    name: &str,
) {
    // What: the provider-record folder both programs read.
    // Why:  the record tells exec this machine ran its run-commit command as root.
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the provider-record folder must be creatable");
    // What: one valid record naming the machine and its command account.
    // Why:  today's program wraps the command with this account and checkout.
    let record: String = format!(
        "{{\"version\":1,\"name\":\"{name}\",\"provider\":\"hyper-v\",\"state\":\"ready\",\"attempt\":\"attempt-1\",\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"pid\":1,\"processStart\":\"0\",\"commandUser\":\"root\"}}"
    );
    fs::write(
        sandbox.records.join(format!("{name}.json")).as_path(),
        record,
    )
    .expect("the provider record must be writable");
}

/// Put a marker-writing wrapper around the real Node on the test's PATH.
fn install_node_wrapper(
    sandbox: &Sandbox,
    node: &Path,
) {
    // What: a stand-in `node` that records the hand-over and then runs the real Node.
    // Why:  the Rust program must hand over and its answer must match today's program's.
    let script: String = format!(
        "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nexec \"{}\" \"$@\"\n",
        sandbox.node_marker.display(),
        node.display(),
    );
    let path: PathBuf = sandbox.bin.join("node");
    fs::write(path.as_path(), script).expect("the node wrapper must be writable");
    fs::set_permissions(path.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the node wrapper must be executable");
}

/// Build the command that runs one of the two programs.
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "hyper-v"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.runtime.as_os_str());
    command.env("MVM_FAKE_HOST_ALIAS", HOST_ALIAS);
    command.env("MVM_FAKE_SSH_DIR", sandbox.state.as_os_str());
    command.env("MVM_HOST_ROOT_FOLDER", sandbox.host_root.as_os_str());
    command.env("MVM_HOSTS_FILE", sandbox.hosts.as_os_str());
    command.env("MVM_HOST_SSH_COMMAND", sandbox.ssh_command.as_str());
    command.env("MVM_HOST_SCP_COMMAND", sandbox.scp_command.as_str());
    command.env("MVM_FAKE_SCP_LOG", sandbox.scp_log.as_os_str());
    command.env(
        "MVM_HYPER_V_GUEST_SSH_COMMAND",
        sandbox.guest_ssh_command.as_str(),
    );
    command.env("MVM_HYPER_V_DATA_DIR", sandbox.data.as_os_str());
    command.env("MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
    command.env("MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
    command.env("MVM_HOST_CONNECTION_PROBE_MS", "500");
    command.env("MVM_WINDOWS_EXEC_START_TIMEOUT_MS", "30000");
    command.env("MVM_WINDOWS_EXEC_RETRY_DELAY_MS", "1");
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command;
}

/// Run the Rust program over one sandbox and assert it started no Node.
fn run_rust(
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
    stdin_bytes: Option<&[u8]>,
) -> Output {
    let mut command = program_command(Path::new(BIN), &[], args, sandbox, extra_env);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if stdin_bytes.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().expect("the Rust program must start");
    if let Some(bytes) = stdin_bytes {
        use std::io::Write as _;
        let mut handle = child.stdin.take().expect("the stdin pipe must stand");
        handle
            .write_all(bytes)
            .expect("the standard input must be writable");
    }
    let output: Output = child
        .wait_with_output()
        .expect("the Rust program must finish");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {args:?} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    return output;
}

/// Run today's TypeScript program over one sandbox.
fn run_typescript(
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
    stdin_bytes: Option<&[u8]>,
) -> Output {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    let mut command = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        sandbox,
        extra_env,
    );
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if stdin_bytes.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().expect("the TypeScript program must start");
    if let Some(bytes) = stdin_bytes {
        use std::io::Write as _;
        let mut handle = child.stdin.take().expect("the stdin pipe must stand");
        handle
            .write_all(bytes)
            .expect("the standard input must be writable");
    }
    return child
        .wait_with_output()
        .expect("the TypeScript program must finish");
}

/// Read a JSON-lines file into its parsed values.
fn json_lines(path: &Path) -> Vec<Value> {
    let text: String = fs::read_to_string(path).unwrap_or_default();
    let mut values: Vec<Value> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        values.push(serde_json::from_str::<Value>(line).expect("each line must be JSON"));
    }
    return values;
}

/// Replace every random script file name in one text with one placeholder.
fn without_script_file_names(text: &str) -> String {
    let marker: &str = "mvm-machine-";
    let mut result: String = String::new();
    let mut rest: &str = text;
    while let Some(at) = rest.find(marker) {
        result.push_str(&rest[..at + marker.len()]);
        let after: &str = &rest[at + marker.len()..];
        match after.find(".ps1") {
            Some(end) => {
                result.push_str("<name>.ps1");
                rest = &after[end + 4..];
            }
            None => {
                result.push_str(after);
                rest = "";
            }
        }
    }
    result.push_str(rest);
    return result;
}

/// Normalize one call record's timestamp away and its sandbox root to one placeholder.
fn normalized_calls(sandbox: &Sandbox) -> Vec<Value> {
    let root_text: String = sandbox
        ._root
        .path()
        .to_str()
        .expect("the sandbox path must be UTF-8")
        .to_owned();
    let mut calls: Vec<Value> = json_lines(sandbox.state.join("calls.jsonl").as_path());
    for call in calls.iter_mut() {
        if let Some(object) = call.as_object_mut() {
            object.remove("at");
        }
        let replaced: String = call.to_string().replace(root_text.as_str(), "<sandbox>");
        let text: String = without_script_file_names(replaced.as_str());
        *call = serde_json::from_str::<Value>(text.as_str()).expect("the call must stay JSON");
    }
    return calls;
}

/// Normalize relay events away from process numbers and ports.
fn normalized_relays(sandbox: &Sandbox) -> Vec<Value> {
    let mut events: Vec<Value> = json_lines(sandbox.state.join("relays.jsonl").as_path());
    for event in events.iter_mut() {
        if let Some(object) = event.as_object_mut() {
            if object.contains_key("pid") {
                object.insert("pid".to_owned(), Value::from("<pid>"));
            }
            if object.contains_key("port") {
                object.insert("port".to_owned(), Value::from("<port>"));
            }
        }
    }
    return events;
}

/// Replace every loopback port number in one text with one placeholder.
fn without_loopback_ports(text: &str) -> String {
    let marker: &str = "127.0.0.1:";
    let mut result: String = String::new();
    let mut rest: &str = text;
    while let Some(at) = rest.find(marker) {
        result.push_str(&rest[..at + marker.len()]);
        let after: &str = &rest[at + marker.len()..];
        let digits: usize = after.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            result.push_str("<port>");
            rest = &after[digits..];
        } else {
            rest = after;
        }
    }
    result.push_str(rest);
    return result;
}

/// Normalize guest ssh arguments away from the sandbox root and relay port.
fn normalized_guest_calls(sandbox: &Sandbox) -> Vec<Value> {
    let root_text: String = sandbox
        ._root
        .path()
        .to_str()
        .expect("the sandbox path must be UTF-8")
        .to_owned();
    let mut calls: Vec<Value> = json_lines(sandbox.state.join("guest-ssh-calls.jsonl").as_path());
    for call in calls.iter_mut() {
        let text: String =
            without_loopback_ports(&call.to_string().replace(root_text.as_str(), "<sandbox>"));
        *call =
            serde_json::from_str::<Value>(text.as_str()).expect("the guest call must stay JSON");
    }
    return calls;
}

/// Normalize the scp log away from the sandbox root and the script's random name.
fn normalized_scp(sandbox: &Sandbox) -> Vec<String> {
    let root_text: String = sandbox
        ._root
        .path()
        .to_str()
        .expect("the sandbox path must be UTF-8")
        .to_owned();
    let mut lines: Vec<String> = Vec::new();
    for line in fs::read_to_string(sandbox.scp_log.as_path())
        .unwrap_or_default()
        .lines()
    {
        if line.is_empty() {
            continue;
        }
        let replaced: String = line.replace(root_text.as_str(), "<sandbox>");
        lines.push(without_script_file_names(replaced.as_str()));
    }
    return lines;
}

/// Count the Windows exec runs the stand-in recorded.
fn exec_run_count(sandbox: &Sandbox) -> usize {
    return json_lines(
        sandbox
            .state
            .join(HOST_ALIAS)
            .join("exec-runs.jsonl")
            .as_path(),
    )
    .len();
}

/// Compare both programs' answer and host calls over two identical fresh sandboxes.
fn check_both<F: Fn(&Sandbox)>(
    name: &str,
    prefix: &str,
    args: &[&str],
    setup: F,
    extra_env: &[(&str, &str)],
    stdin_bytes: Option<&[u8]>,
) -> (Output, Sandbox) {
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&rust_sandbox);
    let rust_output: Output = run_rust(args, &rust_sandbox, extra_env, stdin_bytes);
    let ts_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&ts_sandbox);
    let ts_output: Output = run_typescript(args, &ts_sandbox, extra_env, stdin_bytes);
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
    assert_eq!(
        normalized_calls(&rust_sandbox),
        normalized_calls(&ts_sandbox),
        "both programs must make the same host calls for {name}",
    );
    assert_eq!(
        normalized_relays(&rust_sandbox),
        normalized_relays(&ts_sandbox),
        "both programs must make the same relay calls for {name}",
    );
    assert_eq!(
        normalized_guest_calls(&rust_sandbox),
        normalized_guest_calls(&ts_sandbox),
        "both programs must make the same guest ssh calls for {name}",
    );
    assert_eq!(
        normalized_scp(&rust_sandbox),
        normalized_scp(&ts_sandbox),
        "both programs must make the same scp calls for {name}",
    );
    assert_eq!(
        exec_run_count(&rust_sandbox),
        exec_run_count(&ts_sandbox),
        "both programs must run the Windows command the same number of times for {name}",
    );
    return (rust_output, rust_sandbox);
}

/// Write a world with both streams and a failing status.
fn windows_world_with_streams() -> impl Fn(&Sandbox) {
    return |sandbox: &Sandbox| {
        write_windows_machine(sandbox, "win-1", "id-win-1");
        write_world(
            sandbox,
            json_value(
                r#"{"mode": "ok", "execStatus": 7, "execStdout": "out line\n", "execStderr": "err line\n"}"#,
            ),
        );
    };
}

/// A Windows command answers both streams apart and keeps its failing status.
#[test]
fn runs_a_windows_command_with_both_streams_and_a_failing_status() {
    let (output, _sandbox) = check_both(
        "a failing Windows command with both streams",
        "mvm-hyper-v-exec-win-streams-",
        &["exec", "win-1", "--", "Write-Output", "hi"],
        windows_world_with_streams(),
        &[],
        None,
    );
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout.as_slice(), b"out line\n");
    assert_eq!(output.stderr.as_slice(), b"err line\n");
}

/// Several Windows words with quotes,
/// spaces and a newline reach PowerShell unchanged.
#[test]
fn keeps_quotes_spaces_and_a_newline_in_windows_words() {
    let setup = |sandbox: &Sandbox| {
        write_windows_machine(sandbox, "win-1", "id-win-1");
        write_world(
            sandbox,
            json_value(r#"{"mode": "ok", "execEchoArgs": true}"#),
        );
    };
    let (output, _sandbox) = check_both(
        "Windows words with quotes, spaces and a newline",
        "mvm-hyper-v-exec-win-words-",
        &[
            "exec",
            "win-1",
            "--",
            "node.exe",
            "two words",
            "50%",
            "it's",
            "a\"b",
            "C:\\dir with space\\",
            "",
            "line\nbreak",
        ],
        setup,
        &[],
        None,
    );
    assert_eq!(output.status.code(), Some(0));
    let echoed: Value = serde_json::from_slice(output.stdout.as_slice())
        .expect("the echoed native arguments must be JSON");
    assert_eq!(
        echoed,
        Value::Array(vec![
            Value::from("two words"),
            Value::from("50%"),
            Value::from("it's"),
            Value::from("a\\\"b"),
            Value::from("C:\\dir with space\\\\"),
            Value::from("\"\""),
            Value::from("line\nbreak"),
        ]),
    );
}

/// Windows output reaches standard output before the command ends.
#[test]
fn streams_windows_output_before_the_command_ends() {
    let setup = |sandbox: &Sandbox| {
        write_windows_machine(sandbox, "win-1", "id-win-1");
        write_world(
            sandbox,
            json_value(
                r#"{"mode": "ok", "execStatus": 3, "windowsExecChunks": [{"stream": "O", "text": "first\n"}, {"stream": "O", "text": "second\n", "delayMs": 400}]}"#,
            ),
        );
    };
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-win-live-", node.as_path());
    setup(&rust_sandbox);
    let (rust_output, rust_early) = read_first_line_before_exit(
        Path::new(BIN),
        &[],
        &["exec", "win-1", "--", "Write-Output", "hi"],
        &rust_sandbox,
    );
    assert!(
        rust_early,
        "the Rust program must show the first line before the command ends"
    );
    assert!(!rust_sandbox.node_marker.exists());
    let ts_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-win-live-", node.as_path());
    setup(&ts_sandbox);
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    let (ts_output, ts_early) = read_first_line_before_exit(
        node.as_path(),
        &[cli_text.as_str()],
        &["exec", "win-1", "--", "Write-Output", "hi"],
        &ts_sandbox,
    );
    assert!(
        ts_early,
        "the TypeScript program must show the first line before the command ends"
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
        )
    );
    assert_eq!(rust_output.stdout.as_slice(), b"first\nsecond\n");
}

/// Start one program in its own process group,
/// signal that group once its first output line arrives,
/// and answer its streams and status.
fn interrupt_after_first_line(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
) -> Output {
    let mut command = program_command(program, words, args, sandbox, &[]);
    command.process_group(0);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().expect("the program must start");
    let stdout_pipe = child.stdout.take().expect("the stdout pipe must stand");
    let mut reader = BufReader::new(stdout_pipe);
    let mut first_line = String::new();
    reader
        .read_line(&mut first_line)
        .expect("the first line must be readable");
    assert_eq!(
        first_line, "before\n",
        "the command must print before the interrupt"
    );
    let group: i32 = child.id() as i32;
    let sent = unsafe { libc::kill(-group, libc::SIGINT) };
    assert_eq!(sent, 0, "the interrupt must reach the program's group");
    let mut rest_stdout: Vec<u8> = Vec::new();
    reader
        .read_to_end(&mut rest_stdout)
        .expect("the rest of standard output must be readable");
    let mut stdout_bytes: Vec<u8> = first_line.into_bytes();
    stdout_bytes.extend_from_slice(rest_stdout.as_slice());
    let mut stderr_pipe = child.stderr.take().expect("the stderr pipe must stand");
    let mut stderr_bytes: Vec<u8> = Vec::new();
    stderr_pipe
        .read_to_end(&mut stderr_bytes)
        .expect("standard error must be readable");
    let status = child.wait().expect("the program must finish");
    return Output {
        status,
        stdout: stdout_bytes,
        stderr: stderr_bytes,
    };
}

/// A person's interrupt ends a Windows command in the guest and reports 130.
#[test]
fn ends_a_windows_command_on_interrupt_and_stops_the_guest_process() {
    let setup = |sandbox: &Sandbox| {
        write_windows_machine(sandbox, "win-1", "id-win-1");
        write_world(
            sandbox,
            json_value(
                r#"{"mode": "ok", "windowsExecChunks": [{"stream": "O", "text": "before\n"}, {"stream": "O", "text": "after\n", "delayMs": 5000}]}"#,
            ),
        );
    };
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-interrupt-win-", node.as_path());
    setup(&rust_sandbox);
    let rust_output: Output = interrupt_after_first_line(
        Path::new(BIN),
        &[],
        &["exec", "win-1", "--", "Write-Output", "hi"],
        &rust_sandbox,
    );
    let ts_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-interrupt-win-ts-", node.as_path());
    setup(&ts_sandbox);
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    let ts_output: Output = interrupt_after_first_line(
        node.as_path(),
        &[cli_text.as_str()],
        &["exec", "win-1", "--", "Write-Output", "hi"],
        &ts_sandbox,
    );
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must not start Node"
    );
    assert_eq!(rust_output.status.signal(), None);
    assert_eq!(rust_output.status.code(), Some(130));
    assert_eq!(ts_output.status.code(), Some(130));
    assert_eq!(rust_output.stdout.as_slice(), b"before\n");
    assert_eq!(rust_output.stdout.as_slice(), ts_output.stdout.as_slice());
    assert_eq!(rust_output.stderr.as_slice(), ts_output.stderr.as_slice());
    let rust_stopped: Vec<Value> = json_lines(
        rust_sandbox
            .state
            .join(HOST_ALIAS)
            .join("stopped-pids.jsonl")
            .as_path(),
    );
    let ts_stopped: Vec<Value> = json_lines(
        ts_sandbox
            .state
            .join(HOST_ALIAS)
            .join("stopped-pids.jsonl")
            .as_path(),
    );
    assert_eq!(rust_stopped, ts_stopped);
    assert_eq!(rust_stopped, vec![json_value(r#"{"pid":4242}"#)]);
}

/// A person's interrupt ends a Linux command in the guest and stops the relay.
#[test]
fn ends_a_linux_command_on_interrupt_and_stops_the_relay() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox, "linux-1", "id-linux-1");
        write_world(sandbox, json_value(r#"{"mode": "ok"}"#));
        write_guest_world(
            sandbox,
            json_value(
                r#"{"stdout": [{"text": "before\n"}, {"text": "after\n", "delayMs": 5000}], "exitCode": 0}"#,
            ),
        );
    };
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-interrupt-linux-", node.as_path());
    setup(&rust_sandbox);
    let rust_output: Output = interrupt_after_first_line(
        Path::new(BIN),
        &[],
        &["exec", "linux-1", "--", "true"],
        &rust_sandbox,
    );
    let ts_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-interrupt-linux-ts-", node.as_path());
    setup(&ts_sandbox);
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    let ts_output: Output = interrupt_after_first_line(
        node.as_path(),
        &[cli_text.as_str()],
        &["exec", "linux-1", "--", "true"],
        &ts_sandbox,
    );
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must not start Node"
    );
    assert_eq!(rust_output.status.signal(), None);
    assert_eq!(rust_output.status.code(), Some(130));
    assert_eq!(ts_output.status.code(), Some(130));
    assert_eq!(rust_output.stdout.as_slice(), b"before\n");
    assert_eq!(rust_output.stdout.as_slice(), ts_output.stdout.as_slice());
    assert_eq!(rust_output.stderr.as_slice(), ts_output.stderr.as_slice());
    assert_eq!(
        normalized_relays(&rust_sandbox),
        normalized_relays(&ts_sandbox)
    );
    assert_eq!(
        normalized_guest_calls(&rust_sandbox),
        normalized_guest_calls(&ts_sandbox)
    );
}

/// Run one program with stdout piped and answer whether its first line arrived before it exited.
fn read_first_line_before_exit(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
) -> (Output, bool) {
    let mut child = program_command(program, words, args, sandbox, &[])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program must start");
    let stdout_pipe = child.stdout.take().expect("the stdout pipe must stand");
    let mut reader = BufReader::new(stdout_pipe);
    let mut first_line: String = String::new();
    reader
        .read_line(&mut first_line)
        .expect("the first line must be readable");
    let early: bool = child
        .try_wait()
        .expect("the child status must be readable")
        .is_none();
    let mut rest_stdout: Vec<u8> = Vec::new();
    reader
        .read_to_end(&mut rest_stdout)
        .expect("the rest of standard output must be readable");
    let mut stdout_bytes: Vec<u8> = first_line.into_bytes();
    stdout_bytes.extend_from_slice(rest_stdout.as_slice());
    let mut stderr_pipe = child.stderr.take().expect("the stderr pipe must stand");
    let mut stderr_bytes: Vec<u8> = Vec::new();
    stderr_pipe
        .read_to_end(&mut stderr_bytes)
        .expect("standard error must be readable");
    let status = child.wait().expect("the child must finish");
    return (
        Output {
            status,
            stdout: stdout_bytes,
            stderr: stderr_bytes,
        },
        early,
    );
}

/// A Windows `--stdin` call is answered with the input forwarded.
#[test]
fn forwards_windows_stdin() {
    let setup = |sandbox: &Sandbox| {
        write_windows_machine(sandbox, "win-1", "id-win-1");
        write_world(
            sandbox,
            json_value(r#"{"mode": "ok", "execStdout": "got it\n"}"#),
        );
    };
    let (output, _sandbox) = check_both(
        "Windows exec with --stdin",
        "mvm-hyper-v-exec-win-stdin-",
        &["exec", "--stdin", "win-1", "--", "Write-Output", "hi"],
        setup,
        &[],
        Some(b"input line\n"),
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout.as_slice(), b"got it\n");
}

/// A Linux command answers its streams and status,
/// and `--stdin` is refused without reaching the guest.
#[test]
fn runs_a_linux_command_and_refuses_stdin() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox, "linux-1", "id-linux-1");
        write_world(sandbox, json_value(r#"{"mode": "ok"}"#));
        write_guest_world(
            sandbox,
            json_value(
                r#"{"stdout": [{"text": "out-line\n"}], "stderr": [{"text": "err-line\n"}], "exitCode": 5}"#,
            ),
        );
    };
    let (output, rust_sandbox) = check_both(
        "a Linux command with quotes, a space and a newline",
        "mvm-hyper-v-exec-linux-",
        &[
            "exec",
            "linux-1",
            "--",
            "printf",
            "%s\\n",
            "a b",
            "it's",
            "line\nbreak",
        ],
        setup,
        &[],
        None,
    );
    assert_eq!(output.status.code(), Some(5));
    assert_eq!(output.stdout.as_slice(), b"out-line\n");
    assert_eq!(output.stderr.as_slice(), b"err-line\n");
    let guest_calls: Vec<Value> =
        json_lines(rust_sandbox.state.join("guest-ssh-calls.jsonl").as_path());
    assert_eq!(guest_calls.len(), 1, "one guest ssh call runs the command");
    let args: &Vec<Value> = guest_calls[0]
        .as_array()
        .expect("the guest ssh call must be a word array");
    assert_eq!(
        args.last().and_then(Value::as_str),
        Some("'printf' '%s\\n' 'a b' 'it'\\''s' 'line\nbreak'"),
        "the caller's several words must reach the guest shell quoted",
    );
    let (stdin_output, rust_stdin_sandbox) = check_both(
        "Linux exec with --stdin",
        "mvm-hyper-v-exec-linux-stdin-",
        &["exec", "--stdin", "linux-1", "--", "cat"],
        setup,
        &[],
        Some(b"input\n"),
    );
    assert_eq!(stdin_output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(stdin_output.stderr.as_slice()).starts_with(
            "mvm: the hyper-v backend cannot hand a guest command this process's standard input:"
        ),
        "the refusal must name the limit: {:?}",
        String::from_utf8_lossy(stdin_output.stderr.as_slice())
    );
    assert_eq!(
        json_lines(
            rust_stdin_sandbox
                .state
                .join("guest-ssh-calls.jsonl")
                .as_path()
        )
        .len(),
        0,
        "--stdin must be refused before the guest is asked",
    );
}

/// A ready Windows machine whose VM is off loses its command with today's sentence.
#[test]
fn answers_an_off_windows_machine() {
    let setup = |sandbox: &Sandbox| {
        let folder: String = format!("{}/windows-win-off", sandbox.host_root.display());
        let folder_path: PathBuf = PathBuf::from(folder.as_str());
        fs::create_dir_all(folder_path.as_path()).expect("the machine folder must be creatable");
        let credentials_folder: PathBuf = sandbox.host_root.join("base");
        fs::create_dir_all(credentials_folder.as_path())
            .expect("the credentials folder must be creatable");
        let credentials_path: String = format!(
            "{}/base/windows-credentials.json",
            sandbox.host_root.display()
        );
        fs::write(
            credentials_path.as_str(),
            "{\"password\":\"made-up-password\"}",
        )
        .expect("the credentials file must be writable");
        let mut marker = serde_json::Map::new();
        marker.insert("computerName".to_owned(), Value::from("mvm-win-off"));
        marker.insert("credentialsPath".to_owned(), Value::from(credentials_path));
        fs::write(
            folder_path.join("windows-machine.json").as_path(),
            Value::Object(marker).to_string(),
        )
        .expect("the marker must be writable");
        write_ready_note(
            sandbox,
            "attempt-win-off",
            "win-off",
            folder.as_str(),
            "id-win-off",
        );
        write_world(sandbox, json_value(r#"{"mode": "ok"}"#));
    };
    let (output, _sandbox) = check_both(
        "a Windows machine whose VM is off",
        "mvm-hyper-v-exec-win-off-",
        &["exec", "win-off", "--", "Write-Output", "hi"],
        setup,
        &[],
        None,
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice()).contains(
            "the command in Windows machine win-off on host made-up-host was lost before it answered; the command may still be running in the machine, and its result is unknown: machine id-win-off not found"
        ),
        "the lost sentence must quote the host's words: {:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// A name no ready note records is refused with today's sentence.
#[test]
fn answers_a_machine_that_is_not_ours() {
    let setup = |sandbox: &Sandbox| {
        write_world(sandbox, json_value(r#"{"mode": "ok"}"#));
    };
    let (output, _sandbox) = check_both(
        "a machine no note records",
        "mvm-hyper-v-exec-not-ours-",
        &["exec", "not-ours", "--", "true"],
        setup,
        &[],
        None,
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        format!(
            "mvm: no Hyper-V machine named not-ours is recorded on host {HOST_ALIAS}: create one with mvm --backend hyper-v create not-ours\n"
        ),
    );
}

/// A Windows command whose connection breaks after it started reports the partial output and lost result.
#[test]
fn reports_a_connection_that_breaks_in_the_middle() {
    let setup = |sandbox: &Sandbox| {
        write_windows_machine(sandbox, "win-1", "id-win-1");
        write_world(
            sandbox,
            json_value(
                r#"{"mode": "ok", "windowsExecChunks": [{"stream": "O", "text": "part\n"}], "windowsExecFailAfterChunks": true}"#,
            ),
        );
    };
    let (output, _sandbox) = check_both(
        "a Windows connection that breaks in the middle",
        "mvm-hyper-v-exec-win-broke-",
        &["exec", "win-1", "--", "Write-Output", "hi"],
        setup,
        &[],
        None,
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout.as_slice(), b"part\n");
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice()).contains(
            "the command in Windows machine win-1 on host made-up-host was lost before it answered; the command may still be running in the machine, and its result is unknown: the Hyper-V socket target process has ended"
        ),
        "the lost sentence must name the broken connection: {:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// A Linux guest ssh connection that breaks in the middle ends with today's relay-ended sentence.
#[test]
fn reports_a_linux_ssh_connection_that_breaks() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox, "linux-1", "id-linux-1");
        write_world(sandbox, json_value(r#"{"mode": "ok"}"#));
        write_guest_world(
            sandbox,
            json_value(
                r#"{"stderr": [{"text": "Connection reset by 127.0.0.1 port 20000\n"}], "exitCode": 255}"#,
            ),
        );
    };
    let (output, _sandbox) = check_both(
        "a Linux guest connection that breaks",
        "mvm-hyper-v-exec-linux-broke-",
        &["exec", "linux-1", "--", "true"],
        setup,
        &[],
        None,
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "Connection reset by 127.0.0.1 port 20000
mvm: the live SSH session holding the relay to machine linux-1 ended in the middle of the command; the command may still be running in the guest, and its exit code is unknown
",
    );
}

/// A machine whose record names a run-commit command user is handed to today's program.
#[test]
fn hands_a_command_user_machine_to_todays_program() {
    // What: the node path both programs' stand-ins already use.
    // Why:  the Rust program's hand-over must run the same real Node.
    let node: PathBuf = node_on_path();
    // What: today's TypeScript program path.
    // Why:  the control runs it directly.
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox, "linux-1", "id-linux-1");
        write_world(sandbox, json_value(r#"{"mode": "ok"}"#));
        write_guest_world(
            sandbox,
            json_value(r#"{"stdout": [{"text": "out-line\n"}], "stderr": [], "exitCode": 0}"#),
        );
        write_command_user_record(sandbox, "linux-1");
    };
    let args: [&str; 4] = ["exec", "linux-1", "--", "uname -a"];
    // What: the sandbox the Rust program runs over.
    // Why:  its wrapper proves the hand-over and the real Node answers the call.
    let rust_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-user-", node.as_path());
    setup(&rust_sandbox);
    install_node_wrapper(&rust_sandbox, node.as_path());
    // What: an identical sandbox for today's program.
    // Why:  both runs must see the same stand-in and record.
    let ts_sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-user-ts-", node.as_path());
    setup(&ts_sandbox);
    let rust_output: Output = program_command(Path::new(BIN), &[], &args, &rust_sandbox, &[])
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_sandbox.node_marker.exists(),
        "the Rust program must hand a command-user machine over to Node"
    );
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &args,
        &ts_sandbox,
        &[],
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
        "the two programs must answer the command-user machine alike"
    );
    assert_eq!(
        normalized_calls(&rust_sandbox),
        normalized_calls(&ts_sandbox),
        "both programs must make the same host calls for a command-user machine"
    );
    assert_eq!(
        normalized_guest_calls(&rust_sandbox),
        normalized_guest_calls(&ts_sandbox),
        "both programs must make the same guest ssh calls for a command-user machine"
    );
}

/// Calls this program does not answer are handed over before any host call.
#[test]
fn hands_over_before_asking_the_host() {
    let node: PathBuf = node_on_path();
    let cases: Vec<(&str, Vec<&str>, Vec<(&str, &str)>)> = vec![
        (
            "verbose",
            vec!["--verbose", "exec", "win-1", "--", "true"],
            vec![],
        ),
        ("empty command", vec!["exec", "win-1", "--"], vec![]),
        (
            "malformed guest ssh command",
            vec!["exec", "win-1", "--", "true"],
            vec![("MVM_HYPER_V_GUEST_SSH_COMMAND", "not json")],
        ),
        (
            "malformed scp command",
            vec!["exec", "win-1", "--", "true"],
            vec![("MVM_HOST_SCP_COMMAND", "not json")],
        ),
    ];
    for (label, args, extra_env) in cases {
        let sandbox: Sandbox = make_sandbox("mvm-hyper-v-exec-handover-", node.as_path());
        let output: Output =
            program_command(Path::new(BIN), &[], args.as_slice(), &sandbox, &extra_env)
                .output()
                .expect("the Rust program must start");
        assert_eq!(
            output.status.code(),
            Some(TRAP_NODE_STATUS),
            "the Rust program must hand over {label}; stderr={:?}",
            String::from_utf8_lossy(output.stderr.as_slice()),
        );
        assert!(sandbox.node_marker.exists(), "Node must start for {label}");
        assert!(
            normalized_calls(&sandbox).is_empty(),
            "the Rust program must not ask the host before handing over {label}",
        );
    }
}
