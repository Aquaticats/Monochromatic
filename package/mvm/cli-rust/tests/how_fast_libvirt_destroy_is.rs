//! What:
//!     Times `mvm --backend libvirt destroy` answered by this program against today's
//!     TypeScript program run directly,
//!     in turns on the clock,
//!     over the libvirt stand-in both use.
//! Why:
//!     The command is now answered without starting Node for its own logic,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-libvirt-destroy-is.test.ts: alternate the Rust mvm and node cli.ts destroy.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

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
/// Import the JSON value type that writes the stand-in's scenario.
use serde_json::Value;
/// Import the filesystem calls that write and reset the stand-in's world.
use std::fs;
/// Import `PermissionsExt` to test whether a `node` candidate is executable.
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

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Full name of the one machine the stand-in's scenario holds.
const MACHINE_NAME: &str = "mvm-yd-01";

/// Unprefixed name of the machine the destroy ends.
const SHORT_NAME: &str = "yd-01";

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

/// Write the stand-in scenario both programs read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeScenario = (dir) => writeFileSync(join(dir, 'scenario.json'), JSON.stringify({ domains: [{ name: 'mvm-yd-01', state: 'running' }] }));
/// ```
fn write_scenario(state: &Path) {
    let mut domain = serde_json::Map::new();
    domain.insert("name".to_owned(), Value::from(MACHINE_NAME));
    domain.insert("state".to_owned(), Value::from("running"));
    let mut root = serde_json::Map::new();
    root.insert(
        "domains".to_owned(),
        Value::Array(vec![Value::Object(domain)]),
    );
    fs::write(
        state.join("scenario.json").as_path(),
        Value::Object(root).to_string(),
    )
    .expect("the scenario must be writable");
}

/// Reset the world so one turn destroys a standing machine with a folder and a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resetTurn = (home, state, records) => { rm state.json, calls.jsonl, folder, record; mkdir vms/yd-01; write disk/meta; write record; };
/// ```
fn reset_turn(
    home: &Path,
    state: &Path,
    records: &Path,
) {
    let _ = fs::remove_file(state.join("state.json").as_path());
    let _ = fs::remove_file(state.join("calls.jsonl").as_path());
    let vms: PathBuf = home.join(".local/share/mvm/vms");
    let _ = fs::remove_dir_all(vms.as_path());
    let folder: PathBuf = vms.join(SHORT_NAME);
    fs::create_dir_all(folder.join("shared").as_path())
        .expect("the machine folder must be creatable");
    fs::write(folder.join("disk.qcow2").as_path(), "disk\n")
        .expect("the disk file must be writable");
    fs::write(folder.join("meta.json").as_path(), "{}")
        .expect("the metadata file must be writable");
    let _ = fs::remove_dir_all(records);
    fs::create_dir_all(records).expect("the record folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(1));
    object.insert("name".to_owned(), Value::from(SHORT_NAME));
    object.insert("provider".to_owned(), Value::from("libvirt"));
    object.insert("state".to_owned(), Value::from("ready"));
    object.insert("attempt".to_owned(), Value::from("attempt-1"));
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00+00:00"),
    );
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("processStart".to_owned(), Value::from("0"));
    fs::write(
        records.join(format!("{SHORT_NAME}.json")).as_path(),
        Value::Object(object).to_string(),
    )
    .expect("the record must be writable");
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node's absolute path,
    /// used by the control arm without a PATH.
    node_path: PathBuf,
    /// The `MVM_VIRSH_COMMAND` value naming Node and the stand-in.
    virsh_command: String,
    /// The folder holding both programs' home.
    home: PathBuf,
    /// The stand-in state folder.
    state: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// An empty folder on both programs' PATH so no host tool is looked up.
    bin: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: tempfile::TempDir,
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
            self.home.as_path(),
            self.state.as_path(),
            self.records.as_path(),
        );
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            let mut built = Command::new(BIN);
            built.args(["--backend", "libvirt", "destroy", SHORT_NAME]);
            built
        } else {
            let mut direct = Command::new(self.node_path.as_path());
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "libvirt", "destroy", SHORT_NAME]);
            direct
        };
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("PATH", self.bin.as_os_str());
        command.env("XDG_RUNTIME_DIR", self.home.as_os_str());
        command.env("MVM_VIRSH_COMMAND", self.virsh_command.as_str());
        command.env("MVM_FAKE_VIRSH_DIR", self.state.as_os_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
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
            stdout.contains("destroying VM yd-01") && stdout.contains("VM yd-01 destroyed"),
            "the timed program must print today's destroy lines: {stdout:?}"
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

/// Answering `--backend libvirt destroy` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts destroy in turns', () => { ... });
/// ```
#[test]
fn libvirt_destroy_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: tempfile::TempDir = tempfile::Builder::new()
        .prefix("mvm-fast-libvirt-destroy-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("virsh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    write_scenario(state.as_path());
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/fixture.fake-virsh.ts");
    let virsh_command: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        node_path: node,
        virsh_command,
        home,
        state,
        records,
        bin,
        _root: root,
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
    judged.expect_within("mvm --backend libvirt destroy answered in Rust");
}
