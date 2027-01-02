//! What:
//!     Times `mvm --backend gcloud remove-template` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over a local Compute Engine stand-in both use.
//! Why:
//!     The command is now answered without starting Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-gcloud-remove-template-is.test.ts: alternate the Rust mvm and node cli.ts remove-template.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in server exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts;
/// the shared helpers use it.
#[allow(dead_code)]
mod file_sink_off;
/// Declares the shared stand-in server and sandbox helpers;
/// this binary uses only the subset the timed call needs.
#[allow(dead_code)]
mod gcloud_remove_template_support;

/// Import the shared helpers.
use gcloud_remove_template_support::{
    BIN,
    PROJECT,
    TestServer,
    WorldSeed,
    ZONE,
    ZONES_ENV,
    cli_path_text,
    empty_seed,
    node_on_path,
    reset_server,
    start_server,
    template_disk,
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
/// Import the filesystem calls that build the case folder.
use std::fs;
/// Import the borrowed and owned path types.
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

/// Unprefixed name of the template the timed removal removes.
const TEMPLATE_NAME: &str = "wt-yd-01";

/// Full disk name Compute Engine lists for that template.
const DISK_NAME: &str = "mvm-wt-yd-01";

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

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node's absolute path for the control arm.
    node_path: PathBuf,
    /// The folder holding both programs' home.
    home: PathBuf,
    /// The provider-record folder named through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The stand-in server both programs talk to.
    server: TestServer,
    /// The stand-in world reset before every turn.
    seed: WorldSeed,
    /// URL ending at the compute v1 path.
    api_url: String,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        reset_server(&self.server, &self.seed);
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            Command::new(BIN)
        } else {
            Command::new(self.node_path.as_path())
        };
        if side == Side::Control {
            command.arg(self.script_path.as_path());
        }
        command.args(["--backend", "gcloud", "remove-template", TEMPLATE_NAME]);
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_GCLOUD_PROJECT", PROJECT);
        command.env(ZONES_ENV, ZONE);
        command.env("MVM_GCLOUD_COMPUTE_API_URL", self.api_url.as_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MVM_GCLOUD_DESTROY_POLL_MS", "1");
        command.env("MONOCHROMATIC_LOG_FILE", "off");
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: stdout={stdout:?} stderr={stderr:?}"
        );
        assert!(
            stdout.contains(&format!(
                "removed the Google Cloud run-commit template disk {DISK_NAME} in {ZONE} (mvm-template={TEMPLATE_NAME})"
            )),
            "the timed program must print today's removal line: {stdout:?}"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend gcloud remove-template` takes at most a quarter more time than today's program alone.
#[test]
fn gcloud_remove_template_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-gcloud-remove-template-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk(DISK_NAME, ZONE, TEMPLATE_NAME));
    let server: TestServer = start_server(&seed);
    let api_url: String = server.api_url.clone();
    let script_path: PathBuf = Path::new(cli_path_text().as_str()).to_path_buf();
    let mut programs: Programs = Programs {
        script_path,
        node_path: node_on_path(),
        home,
        records,
        server,
        seed,
        api_url,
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
    judged.expect_within("mvm --backend gcloud remove-template answered in Rust");
}
