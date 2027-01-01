//! What:
//!     Times `mvm --backend beam exec` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the Beam stand-in both use.
//! Why:
//!     The command is now answered without starting Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-beam-exec-is.test.ts: alternate the Rust mvm and node cli.ts exec.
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
/// Import the filesystem calls that write the stand-in's world.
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
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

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

/// Build the stand-in world holding one machine and one exec reply.
fn write_world(state: &Path) {
    let world = r#"{"machines":{"mvm-dev":{"name":"mvm-dev","status":"running","spec":{"cpu":4000,"memory":8192,"cpu_tier":"spot"}}},"execReply":{"exit_code":0,"stdout":"out-line\n","stderr":"err-line\n"}}"#;
    fs::write(state.join("world.json").as_path(), world).expect("the world file must be writable");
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
    /// The stand-in state folder.
    state: PathBuf,
    /// The case's own provider-record folder named through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Run the exec once through the Rust program or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            Command::new(BIN)
        } else {
            Command::new(self.node_path.as_path())
        };
        if side == Side::Control {
            command.arg(self.script_path.as_path());
        }
        command.args(["--backend", "beam", "exec", "dev", "--", "uname -a"]);
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_BEAM_COMMAND", self.beam_command.as_str());
        command.env("MVM_FAKE_BEAM_DIR", self.state.as_os_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env_remove("MVM_BACKEND");
        command.env_remove("MVM_HOSTS_FILE");
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: stdout={stdout:?} stderr={stderr:?}"
        );
        assert_eq!(stdout, "out-line\n");
        assert_eq!(stderr, "err-line\n");
        return elapsed;
    }
}

/// Answering `--backend beam exec` takes at most a quarter more time than today's program alone.
#[test]
fn beam_exec_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-beam-exec-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    write_world(state.as_path());
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    let beam_command: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let records: PathBuf = root.path().join("provider-records");
    let mut programs: Programs = Programs {
        script_path,
        node_path: node,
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
    judged.expect_within("mvm --backend beam exec answered in Rust");
}
