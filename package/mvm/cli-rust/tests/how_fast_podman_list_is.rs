//! What:
//!     Times `mvm --backend podman list` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the Podman stand-in both use.
//! Why:
//!     The command is now answered without starting Node for its own logic,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-podman-list-is.test.ts: alternate the Rust mvm and node cli.ts list.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that write the stand-in's state.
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
/// Import the JSON value type that writes the stand-in's state.
use serde_json::Value;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Full name of the one container the stand-in's state holds.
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

/// Write the stand-in state both programs read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeState = (dir) => writeFileSync(join(dir, 'state.json'), JSON.stringify({ builds: [], containers: [...], images: [] }));
/// ```
fn write_state(state: &Path) {
    // What: the labels the stand-in's `label=mvm=true` filter reads.
    // Why:  the one listed container must carry the mvm label.
    let mut labels = serde_json::Map::new();
    labels.insert("mvm".to_owned(), Value::from("true"));
    // What: one owned container row.
    // Why:  the stand-in prints it in its JSON list.
    let mut container = serde_json::Map::new();
    container.insert(
        "Image".to_owned(),
        Value::from("docker.io/library/ubuntu:26.04"),
    );
    container.insert("Labels".to_owned(), Value::Object(labels));
    container.insert(
        "Names".to_owned(),
        Value::Array(vec![Value::from(MACHINE_NAME)]),
    );
    container.insert("State".to_owned(), Value::from("running"));
    // What: the state file's top-level object.
    // Why:  the stand-in requires all three arrays to read a state file.
    let mut root = serde_json::Map::new();
    root.insert("builds".to_owned(), Value::Array(Vec::new()));
    root.insert(
        "containers".to_owned(),
        Value::Array(vec![Value::Object(container)]),
    );
    root.insert("images".to_owned(), Value::Array(Vec::new()));
    fs::write(
        state.join("state.json").as_path(),
        Value::Object(root).to_string(),
    )
    .expect("the state file must be writable");
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// The `MVM_PODMAN_COMMAND` value naming Node and the stand-in.
    podman_command: String,
    /// The folder holding both programs' home.
    home: PathBuf,
    /// The stand-in state folder.
    state: PathBuf,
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
            built.args(["--backend", "podman", "list"]);
            built
        } else {
            let mut direct = Command::new("node");
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "podman", "list"]);
            direct
        };
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_PODMAN_COMMAND", self.podman_command.as_str());
        command.env("MVM_FAKE_PODMAN_DIR", self.state.as_os_str());
        command.env_remove("MVM_BACKEND");
        command.env_remove("MVM_PROVIDER_RECORDS_DIR");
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
            stdout.starts_with("yd-01") && stdout.contains("running"),
            "the timed program must print today's listing row: {stdout:?}"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend podman list` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts list in turns', () => { ... });
/// ```
#[test]
fn podman_list_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-podman-list-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("podman-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    write_state(state.as_path());
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/fixture.fake-podman.ts");
    // What: the JSON array naming the stand-in command both programs start.
    // Why:  today's `podmanCommand` reads this variable for the Podman executable and its leading words.
    let podman_command: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        podman_command,
        home,
        state,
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
    judged.expect_within("mvm --backend podman list answered in Rust");
}
