//! What:
//!     Times `mvm --backend hyper-v exec` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the SSH stand-in both use.
//! Why:
//!     The command is now answered without starting Node for its own logic,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-hyper-v-exec-is.test.ts: alternate the Rust mvm and node cli.ts exec.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the filesystem calls that write the stand-in's world.
use std::fs;
/// Import `PermissionsExt` to make the trap directory private.
use std::os::unix::fs::PermissionsExt as _;
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts one program.
use std::process::Command;
/// Import the clock span types.
use std::time::{
    Duration,
    Instant,
};

/// Import the comparison of two programs that take turns.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import what the subject is held to.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The made-up SSH alias the stand-in answers for.
const HOST_ALIAS: &str = "made-up-speed-host";

/// The machine name every timed command runs in.
const MACHINE_NAME: &str = "linux-1";

/// The address the machine's start script recorded.
const GUEST_ADDRESS: &str = "172.25.208.61";

/// The warm-up rounds thrown away before counting.
const WARM_UP_ROUNDS: usize = 1;

/// The counted rounds before the first verdict.
const COUNTED_ROUNDS: usize = 20;

/// The counted rounds at most before a failing verdict.
const COUNTED_ROUNDS_AT_MOST: usize = 30;

/// Most times the Rust program may take what the direct program takes.
const MOST_TIMES_DIRECT: f64 = 1.25;

/// Most the two control arms may differ before the run says nothing.
const MOST_CONTROL_SPREAD: f64 = 2.0;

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

/// Write the stand-in host's note,
/// guest address,
/// world and hosts file.
fn write_world(
    host_root: &Path,
    state: &Path,
    hosts: &Path,
) {
    let notes: PathBuf = host_root.join("notes");
    fs::create_dir_all(notes.as_path()).expect("the notes folder must be creatable");
    let folder: String = format!("{}/{MACHINE_NAME}", host_root.display());
    let mut note = serde_json::Map::new();
    note.insert("attempt".to_owned(), Value::from("attempt-1"));
    note.insert("backend".to_owned(), Value::from("hyper-v"));
    note.insert("computer".to_owned(), Value::from("made-up-computer"));
    note.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    note.insert("folder".to_owned(), Value::from(folder.as_str()));
    note.insert("machineId".to_owned(), Value::from("id-linux-1"));
    note.insert("name".to_owned(), Value::from(MACHINE_NAME));
    note.insert("pid".to_owned(), Value::from(1));
    note.insert("state".to_owned(), Value::from("ready"));
    fs::write(
        notes.join("attempt-1.json").as_path(),
        Value::Object(note).to_string(),
    )
    .expect("the note file must be writable");
    let address_path: String = format!("{folder}\\guest-ip.txt");
    fs::write(address_path.as_str(), GUEST_ADDRESS)
        .expect("the guest address file must be writable");
    fs::write(state.join("host.json").as_path(), "{\"mode\":\"ok\"}")
        .expect("the world file must be writable");
    fs::write(
        hosts,
        format!("{{\"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"hyper-v\"]}}}}}}"),
    )
    .expect("the hosts file must be writable");
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node executable that starts the direct arm and every stand-in.
    node: PathBuf,
    /// The `MVM_HOST_SSH_COMMAND` value naming the host stand-in.
    ssh_command: String,
    /// The `MVM_HYPER_V_GUEST_SSH_COMMAND` value naming the guest stand-in.
    guest_ssh_command: String,
    /// The home folder both programs read.
    home: PathBuf,
    /// The runtime folder the socket stands in.
    runtime: PathBuf,
    /// The stand-in state folder.
    state: PathBuf,
    /// The host root folder.
    host_root: PathBuf,
    /// The hosts file.
    hosts: PathBuf,
    /// The provider-record folder both read.
    records: PathBuf,
    /// The local data folder holding the machine key path and uploads.
    data: PathBuf,
    /// The empty PATH folder both read.
    bin: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
    /// The runtime folder kept alive while the turns run.
    _runtime: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Run the call once through the Rust program or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            let mut built = Command::new(BIN);
            built.args(["--backend", "hyper-v", "exec", MACHINE_NAME, "--", "true"]);
            built
        } else {
            let mut direct = Command::new(self.node.as_path());
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "hyper-v", "exec", MACHINE_NAME, "--", "true"]);
            direct
        };
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("PATH", self.bin.as_os_str());
        command.env("XDG_RUNTIME_DIR", self.runtime.as_os_str());
        command.env("MVM_FAKE_HOST_ALIAS", HOST_ALIAS);
        command.env("MVM_FAKE_SSH_DIR", self.state.as_os_str());
        command.env("MVM_HOST_ROOT_FOLDER", self.host_root.as_os_str());
        command.env("MVM_HOSTS_FILE", self.hosts.as_os_str());
        command.env("MVM_HOST_SSH_COMMAND", self.ssh_command.as_str());
        command.env(
            "MVM_HYPER_V_GUEST_SSH_COMMAND",
            self.guest_ssh_command.as_str(),
        );
        command.env("MVM_HYPER_V_DATA_DIR", self.data.as_os_str());
        command.env("MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
        command.env("MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
        command.env("MVM_HOST_CONNECTION_PROBE_MS", "500");
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MONOCHROMATIC_WARN", "false");
        command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: {stderr}"
        );
        assert_eq!(
            stdout, "",
            "the timed program must print nothing on standard output"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend hyper-v exec` takes at most a quarter more time than today's program alone.
#[test]
fn hyper_v_exec_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let node: PathBuf = node_on_path();
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-hyper-v-exec-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let records: PathBuf = root.path().join("records");
    let data: PathBuf = root.path().join("hyper-v-data");
    fs::create_dir_all(data.as_path()).expect("the data folder must be creatable");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("hv-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
    write_world(host_root.as_path(), state.as_path(), hosts.as_path());
    let guest_script: PathBuf = root.path().join("guest-ssh.cjs");
    fs::write(guest_script.as_path(), "process.exit(0);\n")
        .expect("the guest ssh stand-in must be writable");
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let node_text: String = node
        .to_str()
        .expect("the Node path must be UTF-8")
        .to_owned();
    let ssh_words: Vec<String> = vec![
        node_text.clone(),
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    let ssh_command: String =
        serde_json::to_string(&ssh_words).expect("the stand-in command must encode as JSON");
    let guest_words: Vec<String> = vec![
        node_text,
        guest_script
            .to_str()
            .expect("the guest ssh script path must be UTF-8")
            .to_owned(),
    ];
    let guest_ssh_command: String = serde_json::to_string(&guest_words)
        .expect("the guest ssh stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        node,
        ssh_command,
        guest_ssh_command,
        home,
        runtime,
        state,
        host_root,
        hosts,
        records,
        data,
        bin,
        _root: root,
        _runtime: runtime_dir,
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DIRECT,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    judged.expect_within("mvm --backend hyper-v exec answered in Rust");
}
