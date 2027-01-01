//! What:
//!     Times `mvm --backend beam destroy` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the Beam stand-in both use.
//! Why:
//!     The command is now answered without starting Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-beam-destroy-is.test.ts: alternate the Rust mvm and node cli.ts destroy.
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
/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that write and reset the stand-in's world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Full name of the one machine the stand-in's world holds.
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

/// The delay between listing reads both programs are given,
/// copied from the stand-in environment in `package/mvm/cli/src/backend/beam/fixture.beam-world.ts:463`.
const DESTROY_POLL_MS: &str = "1";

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
            // The first executable candidate is the Node this test runs directly.
            return candidate;
        }
    }
    // What: `panic!` stops the test when no Node exists.
    // Why:  the control arm cannot run without it.
    panic!("no executable node on PATH");
}

/// Build one stand-in world holding the machine the timed destroy ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = () => ({ machines: { 'mvm-yd-01': { name: 'mvm-yd-01', status: 'running', spec: { cpu: 4000, memory: 8192, cpu_tier: 'spot' } } } });
/// ```
fn world() -> Value {
    // What: the spec block holding the numbers mvm reads.
    // Why:  the stand-in copies the record unchanged into its JSON list.
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(4_000));
    spec.insert("memory".to_owned(), Value::from(8_192));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    // What: one owned machine record.
    // Why:  the timed destroy ends this machine.
    let mut machine = serde_json::Map::new();
    machine.insert("name".to_owned(), Value::from(MACHINE_NAME));
    machine.insert("status".to_owned(), Value::from("running"));
    machine.insert("spec".to_owned(), Value::Object(spec));
    // What: the map holding that machine under its full name.
    // Why:  the stand-in keys its world machines by name.
    let mut machines = serde_json::Map::new();
    machines.insert(MACHINE_NAME.to_owned(), Value::Object(machine));
    // What: the world file's top-level object.
    // Why:  the stand-in requires a top-level `machines` map.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machines));
    return Value::Object(root);
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node's absolute path,
    /// used by the control arm without a PATH.
    node_path: PathBuf,
    /// The `MVM_BEAM_COMMAND` value naming Node and the stand-in.
    beam_command: String,
    /// The folder holding both programs' home.
    home: PathBuf,
    /// The stand-in state folder whose world is rewritten before every turn.
    state: PathBuf,
    /// The case's own provider-record folder named through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The world text written before every turn.
    world_text: String,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Reset the world,
    /// run the destroy once through the Rust program or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What: a fresh world with the machine standing.
        // Why:  each turn's destroy removes the machine from the previous turn's world.
        fs::write(
            self.state.join("world.json").as_path(),
            self.world_text.as_str(),
        )
        .expect("the world file must be resettable");
        // What: the clock moment just before the program starts.
        // Why:  one turn measures from start call to finished output.
        let started: Instant = Instant::now();
        // What: the command of this side, the Rust program or Node running today's script.
        // Why:  both run the same destroy call over the same stand-in world.
        let mut command: Command = if side == Side::Subject {
            Command::new(BIN)
        } else {
            Command::new(self.node_path.as_path())
        };
        if side == Side::Control {
            command.arg(self.script_path.as_path());
        }
        command.args(["--backend", "beam", "destroy", SHORT_NAME]);
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_BEAM_COMMAND", self.beam_command.as_str());
        command.env("MVM_FAKE_BEAM_DIR", self.state.as_os_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MVM_BEAM_DESTROY_POLL_MS", DESTROY_POLL_MS);
        // What: the finished program's streams and status.
        // Why:  a turn that failed its work must stop the test, not look fast.
        let output = command.output().expect("the timed program must start");
        // What: the clock moment when the program has finished.
        // Why:  the span of this turn is the difference from `started`.
        let elapsed: Duration = started.elapsed();
        // What: both streams as text for the checks.
        // Why:  the refusal wait fails the test with a readable message.
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: stdout={stdout:?} stderr={stderr:?}"
        );
        assert!(
            stdout.contains("VM yd-01 destroyed") && stdout.contains("destroying mvm-yd-01"),
            "the timed program must print today's destroy lines: {stdout:?}"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend beam destroy` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts destroy in turns', () => { ... });
/// ```
#[test]
fn beam_destroy_costs_at_most_a_quarter_over_running_todays_program_directly() {
    // What: the disposable root holding the home, the stand-in state and the records folder.
    // Why:  nothing this test writes outlives it.
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-beam-destroy-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    // What: the home folder both programs read.
    // Why:  no program writes into the real account's home.
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    // What: the stand-in state folder.
    // Why:  its world file is reset before every turn.
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    // What: the reset world text.
    // Why:  every turn starts from the same listed machine.
    let world_text: String = world().to_string();
    // What: Node's path and the stand-in script both programs start.
    // Why:  today's `beamCommand` reads this JSON array.
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    let beam_command: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    // What: today's TypeScript program's path.
    // Why:  the control arm runs it directly.
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    // What: the provider-record folder named to both programs.
    // Why:  none is written, and no test touches the real account folder.
    let records: PathBuf = root.path().join("provider-records");
    // What: the two programs and the environment their turns read.
    // Why:  the shared comparison takes turns over this value.
    let mut programs: Programs = Programs {
        script_path,
        node_path: node,
        beam_command,
        home,
        state,
        records,
        world_text,
        _root: root,
    };
    // What: the comparison's verdict over the counted turns.
    // Why:  the test requires the Rust program to stay within the bound.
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
    judged.expect_within("mvm --backend beam destroy answered in Rust");
}
