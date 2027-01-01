//! What:
//!     Times `mvm --backend hyper-v destroy <name>` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the SSH stand-in both use.
//! Why:
//!     The command is now answered without starting Node for its own logic,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-hyper-v-destroy-is.test.ts: alternate the Rust mvm and node cli.ts destroy.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the filesystem calls that write and reset the stand-in's world.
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

/// The machine name the destroy ends.
const MACHINE_NAME: &str = "yd-01";

/// The kept connection folder name inside `XDG_RUNTIME_DIR`,
/// copied from `HOST_SOCKET_FOLDER_NAME` in `package/mvm/cli/src/backend/hosts/socket.ts:38`.
const SOCKET_FOLDER_NAME: &str = "mvm-host-ssh";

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

/// Read this computer's mark as today's `computerMark` reads it.
fn computer_mark_of_this_computer() -> String {
    if let Ok(text) = fs::read_to_string("/etc/machine-id") {
        let trimmed: &str = text.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    let text: String =
        fs::read_to_string("/proc/sys/kernel/hostname").expect("the host name must be readable");
    return text.trim().to_owned();
}

/// Reset the world so one turn ends one standing machine with its folder and task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resetTurn = (hostRoot, state, hosts) => { rm hostRoot/state; mkdir; write hosts/note/vm/folder/task; };
/// ```
fn reset_turn(
    host_root: &Path,
    state: &Path,
    hosts: &Path,
    computer: &str,
) {
    let _ = fs::remove_dir_all(host_root);
    let _ = fs::remove_dir_all(state);
    fs::create_dir_all(host_root).expect("the host root must be creatable");
    fs::create_dir_all(state).expect("the state folder must be creatable");
    fs::write(
        hosts,
        format!("{{\"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"hyper-v\"]}}}}}}"),
    )
    .expect("the hosts file must be writable");
    let notes: PathBuf = host_root.join("notes");
    fs::create_dir_all(notes.as_path()).expect("the notes folder must be creatable");
    let folder: String = format!("{}/attempt-1", host_root.display());
    fs::create_dir_all(Path::new(folder.as_str())).expect("the attempt folder must be creatable");
    let mut note = serde_json::Map::new();
    note.insert("attempt".to_owned(), Value::from("attempt-1"));
    note.insert("backend".to_owned(), Value::from("hyper-v"));
    note.insert("computer".to_owned(), Value::from(computer));
    note.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    note.insert("folder".to_owned(), Value::from(folder.as_str()));
    note.insert("machineId".to_owned(), Value::from("id-1"));
    note.insert("name".to_owned(), Value::from(MACHINE_NAME));
    note.insert("pid".to_owned(), Value::from(1));
    note.insert("state".to_owned(), Value::from("ready"));
    fs::write(
        notes.join("attempt-1.json").as_path(),
        format!("{}\n", Value::Object(note)),
    )
    .expect("the note file must be writable");
    let alias_folder: PathBuf = state.join(HOST_ALIAS);
    fs::create_dir_all(alias_folder.as_path()).expect("the alias folder must be creatable");
    let mut vm = serde_json::Map::new();
    vm.insert("id".to_owned(), Value::from("id-1"));
    vm.insert("name".to_owned(), Value::from("made-up-vm"));
    vm.insert("folder".to_owned(), Value::from(folder.as_str()));
    vm.insert("diskPath".to_owned(), Value::from("C:\\mvm\\disk.vhdx"));
    vm.insert("parentPath".to_owned(), Value::from("C:\\mvm\\base.vhdx"));
    vm.insert("state".to_owned(), Value::from("Running"));
    vm.insert("computerName".to_owned(), Value::from("made-up-computer"));
    vm.insert("mac".to_owned(), Value::from("00:00:00:00:00:01"));
    vm.insert("networkAdapter".to_owned(), Value::from(true));
    fs::write(
        alias_folder.join("hyperv-vms.json").as_path(),
        Value::Array(vec![Value::Object(vm)]).to_string(),
    )
    .expect("the vm state file must be writable");
    let mut tasks = serde_json::Map::new();
    tasks.insert(
        "mvm-deadline-id-1".to_owned(),
        Value::Object(serde_json::Map::new()),
    );
    fs::write(
        alias_folder.join("tasks.json").as_path(),
        Value::Object(tasks).to_string(),
    )
    .expect("the tasks file must be writable");
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node executable that starts the direct arm and the stand-in.
    node: PathBuf,
    /// The `MVM_HOST_SSH_COMMAND` value naming the stand-in.
    ssh_command: String,
    /// This computer's mark the note carries.
    computer: String,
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
    /// The empty PATH folder both read.
    bin: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
    /// The runtime folder kept alive while the turns run.
    _runtime: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Reset the world,
    /// run the destroy once through the Rust program or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        reset_turn(
            self.host_root.as_path(),
            self.state.as_path(),
            self.hosts.as_path(),
            self.computer.as_str(),
        );
        let _ = fs::remove_dir_all(self.runtime.join(SOCKET_FOLDER_NAME).as_path());
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            let mut built = Command::new(BIN);
            built.args(["--backend", "hyper-v", "destroy", MACHINE_NAME]);
            built
        } else {
            let mut direct = Command::new(self.node.as_path());
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "hyper-v", "destroy", MACHINE_NAME]);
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
        command.env("MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
        command.env("MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
        command.env("MVM_HOST_CONNECTION_PROBE_MS", "500");
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MONOCHROMATIC_WARN", "false");
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: {stderr}"
        );
        assert!(
            stdout.contains("ended machine yd-01 on host made-up-speed-host"),
            "the timed program must print today's destroy line: {stdout:?}"
        );
        assert!(
            !stderr.contains("mvm:")
                && (stderr.is_empty()
                    || stderr
                        .lines()
                        .all(|line| return line.starts_with("logger notice:"))),
            "the timed program must report no failure on standard error: {stderr:?}"
        );
        return elapsed;
    }
}

/// Answering `--backend hyper-v destroy` takes at most a quarter more time than today's program alone.
#[test]
fn hyper_v_destroy_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let node: PathBuf = node_on_path();
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-hyper-v-destroy-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let records: PathBuf = root.path().join("records");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let runtime_root: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_root.as_path()).expect("the runtime root must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("hv-")
        .tempdir_in(runtime_root.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    let ssh_command: String =
        serde_json::to_string(&words).expect("the stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        node,
        ssh_command,
        computer: computer_mark_of_this_computer(),
        home,
        runtime,
        state,
        host_root,
        hosts,
        records,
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
    judged.expect_within("mvm --backend hyper-v destroy answered in Rust");
}
