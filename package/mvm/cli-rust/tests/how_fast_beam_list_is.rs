//! What:
//!     Times `mvm --backend beam list` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the Beam stand-in both use.
//! Why:
//!     The command is now answered without starting Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-beam-list-is.test.ts: alternate the Rust mvm and node cli.ts list.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that write the stand-in's world.
use std::fs;
/// Import `PermissionsExt` to test whether a `node` candidate is executable.
/// What:
///     `PermissionsExt::mode` answers a file's Unix permission bits.
///     Its sibling `set_readonly` cannot express an executable mode.
/// Why:
///     Only an executable regular file named `node` is the Node this test starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: statSync(candidate).mode & 0o111.
/// ```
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

/// Full name of the one machine the stand-in's world holds.
const MACHINE_NAME: &str = "mvm-yd-01";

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

/// Version number today's `isProviderRecord` accepts,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
const PROVIDER_RECORD_VERSION: i64 = 1;

/// Number of made-up provider records the record-folder speed case holds.
const RECORD_COUNT: usize = 30;

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
/// ```
fn node_on_path() -> PathBuf {
    // What: the PATH value this test process carries.
    // Why:  Node runs today's program directly and the stand-in under both arms.
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        // What: this PATH folder's `node` candidate.
        // Why:  a candidate that is not an executable file is skipped.
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    // What: `panic!` stops the test when no Node exists.
    // Why:  the direct arm cannot run without it.
    panic!("no executable node on PATH");
}

/// Write the stand-in world both programs read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeWorld = (dir) => writeFileSync(join(dir, 'world.json'), JSON.stringify({ machines: { ... } }));
/// ```
fn write_world(state: &Path) {
    // What: the spec block holding the numbers mvm reads.
    // Why:  the listing prints the machine's size from them.
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(4_000));
    spec.insert("memory".to_owned(), Value::from(8_192));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    // What: one owned machine record.
    // Why:  the stand-in prints it in its JSON list.
    let mut machine = serde_json::Map::new();
    machine.insert("name".to_owned(), Value::from(MACHINE_NAME));
    machine.insert("status".to_owned(), Value::from("running"));
    machine.insert("spec".to_owned(), Value::Object(spec));
    // What: the map holding that machine under its name.
    // Why:  the stand-in keys its world machines by name.
    let mut machines = serde_json::Map::new();
    machines.insert(MACHINE_NAME.to_owned(), Value::Object(machine));
    // What: the world file's top-level object.
    // Why:  the stand-in requires a top-level `machines` map.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machines));
    fs::write(
        state.join("world.json").as_path(),
        Value::Object(root).to_string(),
    )
    .expect("the world file must be writable");
}

/// Write a folder of made-up provider records both programs read before the listing.
/// What:
///     This function writes `count` valid `.json` provider records into `records`,
///     one of which names the listed stand-in machine and its worktree.
///     Its sibling is `write_world`,
/// which writes the Beam stand-in's world.
/// Why:
///     The record folder has a measurable read cost and must let both arms answer without a sweep worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeRecords = (records, count) => { mkdirSync(records); for (let i = 0; i < count; i++) writeFileSync(join(records, `${i === 0 ? 'yd-01' : `other-${i}`}.json`), JSON.stringify(record)); };
/// ```
fn write_records(
    records: &Path,
    count: usize,
) {
    fs::create_dir_all(records).expect("the provider-record folder must be creatable");
    for index in 0..count {
        // What: the machine name this record stands for; the first matches the listed stand-in machine.
        // Why:  one record must print a worktree clause beside its listing row.
        let name: String = if index == 0 {
            String::from("yd-01")
        } else {
            format!("other-{index}")
        };
        // What: one valid provider record both programs read and skip as unowned.
        // Why:  its worktree is looked up by the listing while no sweep worker starts.
        let mut record = serde_json::Map::new();
        record.insert("version".to_owned(), Value::from(PROVIDER_RECORD_VERSION));
        record.insert("name".to_owned(), Value::from(name.as_str()));
        record.insert("provider".to_owned(), Value::from("beam"));
        record.insert("state".to_owned(), Value::from("ready"));
        record.insert("attempt".to_owned(), Value::from("attempt-1"));
        record.insert(
            "createdAt".to_owned(),
            Value::from("2027-01-01T00:00:00+00:00"),
        );
        record.insert("pid".to_owned(), Value::from(1));
        record.insert("processStart".to_owned(), Value::from("0"));
        record.insert(
            "worktree".to_owned(),
            Value::from(format!("wt-{index:012}").as_str()),
        );
        fs::write(
            records.join(format!("{name}.json")).as_path(),
            Value::Object(record).to_string(),
        )
        .expect("the made-up record file must be writable");
    }
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// The `MVM_BEAM_COMMAND` value naming Node and the stand-in.
    beam_command: String,
    /// The folder holding both programs' home and the stand-in state.
    home: PathBuf,
    /// The stand-in state folder.
    state: PathBuf,
    /// The case's own provider-record folder named through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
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
            built.args(["--backend", "beam", "list"]);
            built
        } else {
            let mut direct = Command::new("node");
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "beam", "list"]);
            direct
        };
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_BEAM_COMMAND", self.beam_command.as_str());
        command.env("MVM_FAKE_BEAM_DIR", self.state.as_os_str());
        command.env_remove("MVM_BACKEND");
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env_remove("MVM_HOSTS_FILE");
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
            stdout.starts_with("yd-01")
                && stdout.contains("running")
                && stdout.contains("4 vCPUs, 8 GiB"),
            "the timed program must print today's listing row: {stdout:?}"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend beam list` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts list in turns', () => { timeBeamList('mvm-fast-beam-list-', 0); });
/// ```
#[test]
fn beam_list_costs_at_most_a_quarter_over_running_todays_program_directly() {
    time_beam_list("mvm-fast-beam-list-", 0);
}

/// A folder of thirty provider records keeps the listing within a quarter of today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts list with thirty records', () => { timeBeamList('mvm-fast-beam-list-records-', RECORD_COUNT); });
/// ```
#[test]
fn beam_list_with_thirty_provider_records_costs_at_most_a_quarter_over_running_todays_program_directly()
 {
    time_beam_list("mvm-fast-beam-list-records-", RECORD_COUNT);
}

/// Time one case of the listing in turns,
/// with a chosen number of provider records.
/// What:
///     `fn time_beam_list` writes one stand-in world and optional record folder,
///     then judges the Rust program against today's program in turns.
///     Its sibling is the two test functions that name their case.
/// Why:
///     Both cases share the same exact timing and assertion shape.
fn time_beam_list(
    prefix: &str,
    record_count: usize,
) {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    write_world(state.as_path());
    let records: PathBuf = root.path().join("provider-records");
    if record_count > 0 {
        write_records(records.as_path(), record_count);
    }
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    // What: the JSON array naming the stand-in command both programs start.
    // Why:  today's `beamCommand` reads this variable for the Beam executable and its leading words.
    let beam_command: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        beam_command,
        home,
        state,
        records,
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
    judged.expect_within("mvm --backend beam list answered in Rust");
}
