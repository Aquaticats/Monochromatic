//! What:
//!     Times `mvm --backend beam leftovers` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the Beam stand-in both use.
//! Why:
//!     The command is now answered without starting Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-beam-leftovers-is.test.ts: alternate the Rust mvm and node cli.ts leftovers.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that write the stand-in's world and host folders.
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
/// Import the clock span types and the wall clock planting template ages from.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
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

/// Name of the folder under the home's `vms` directory the listing prints.
const LEFTOVER_FOLDER: &str = "left-over";

/// Name of the run-commit template the stand-in lists.
const TEMPLATE_NAME: &str = "wt-0123456789ab";

/// Milliseconds in one hour,
/// the age of the planted template.
const HOUR_MS: i64 = 3_600_000;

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

/// Write the stand-in world both programs read and the leftover folder both list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeWorld = (state, home) => { writeFileSync(join(state, 'world.json'), JSON.stringify({ machines: {...}, templates: {...} })); mkdirSync(join(home, '.local/share/mvm/vms', 'left-over'), { recursive: true }); };
/// ```
fn write_world(
    state: &Path,
    home: &Path,
) {
    // What: one owned machine record.
    // Why:  the stand-in prints it in its JSON list.
    let mut machine = serde_json::Map::new();
    machine.insert("name".to_owned(), Value::from(MACHINE_NAME));
    machine.insert("status".to_owned(), Value::from("running"));
    // What: the map holding that machine under its name.
    // Why:  the stand-in keys its world machines by name.
    let mut machines = serde_json::Map::new();
    machines.insert(MACHINE_NAME.to_owned(), Value::Object(machine));
    // What: one run-commit template record made an hour ago.
    // Why:  the listing prints its age and remove-template command.
    let mut template = serde_json::Map::new();
    template.insert(
        "createdAtMs".to_owned(),
        Value::from(wall_clock_ms() - HOUR_MS),
    );
    // What: the map holding that template under its name.
    // Why:  the stand-in prints one template row per key.
    let mut templates = serde_json::Map::new();
    templates.insert(TEMPLATE_NAME.to_owned(), Value::Object(template));
    // What: the world file's top-level object.
    // Why:  the stand-in requires a top-level `machines` map.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machines));
    root.insert("templates".to_owned(), Value::Object(templates));
    fs::write(
        state.join("world.json").as_path(),
        Value::Object(root).to_string(),
    )
    .expect("the world file must be writable");
    // What: the leftover folder the listing prints beside the template.
    // Why:  the command reads the home's `vms` directory on both arms.
    let folder: PathBuf = home.join(".local/share/mvm/vms").join(LEFTOVER_FOLDER);
    fs::create_dir_all(folder.as_path()).expect("the leftover folder must be creatable");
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
            built.args(["--backend", "beam", "leftovers"]);
            built
        } else {
            let mut direct = Command::new("node");
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "beam", "leftovers"]);
            direct
        };
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_BEAM_COMMAND", self.beam_command.as_str());
        command.env("MVM_FAKE_BEAM_DIR", self.state.as_os_str());
        command.env_remove("MVM_BACKEND");
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env_remove("MVM_HOSTS_FILE");
        let mut with_sink_off = file_sink_off::with_file_sink_off(command);
        let output = with_sink_off
            .output()
            .expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: {stderr}"
        );
        assert!(
            stdout.contains(LEFTOVER_FOLDER)
                && stdout.contains(TEMPLATE_NAME)
                && stdout.contains("nothing here was removed"),
            "the timed program must print today's leftover lines: {stdout:?}"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend beam leftovers` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts leftovers in turns', () => { timeBeamLeftovers('mvm-fast-beam-leftovers-'); });
/// ```
#[test]
fn beam_leftovers_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-beam-leftovers-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    write_world(state.as_path(), home.as_path());
    let records: PathBuf = root.path().join("provider-records");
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
    judged.expect_within("mvm --backend beam leftovers answered in Rust");
}
