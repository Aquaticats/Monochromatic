//! What:
//!     Times `mvm spot-providers` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock.
//! Why:
//!     The command is now answered without Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-spot-providers-is.test.ts: alternate the Rust mvm and node cli.ts spot-providers.
//! ```

// What: `#![cfg(unix)]` builds this test binary only for Unix systems.
// Why:  the program under test exists on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that write the case's log.
use std::fs;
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
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The fixed moment the log is judged at;
/// a boundary input,
/// not a capture.
const FIXED_NOW_MS: i64 = 1_798_758_900_000;

/// A kept line's moment three hours before the fixed clock;
/// a boundary input.
const KEPT_AT: &str = "2026-12-31T20:15:00.000Z";

/// The exact standard output both programs print.
const EXPECTED_LINE: &str = "beam: good; last day 1 kept, 0 taken away; all lines 1 kept, 0 taken away; no machine taken away\n";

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

/// The two programs that take turns and the log both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Folder holding the built log file.
    log_dir: PathBuf,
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
            built.arg("spot-providers");
            built
        } else {
            let mut direct = Command::new("node");
            direct.arg(self.script_path.as_path());
            direct.arg("spot-providers");
            direct
        };
        command.env("HOME", self._root.path().as_os_str());
        command.env("MVM_SPOT_MACHINE_LOG_DIR", self.log_dir.as_os_str());
        command.env("MVM_TEST_CLOCK_MS", FIXED_NOW_MS.to_string());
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
            stdout, EXPECTED_LINE,
            "the timed program must print the line"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `spot-providers` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts spot-providers in turns', () => { ... });
/// ```
#[test]
fn spot_providers_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-spot-providers-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let log_dir: PathBuf = root.path().join("log");
    fs::create_dir_all(log_dir.as_path()).expect("the log folder must be creatable");
    let line: String = format!(
        "{{\"provider\":\"beam\",\"readyAt\":\"{KEPT_AT}\",\"endedAt\":\"{KEPT_AT}\",\"end\":\"kept\"}}\n"
    );
    fs::write(log_dir.join("spot-machine-log.jsonl"), line).expect("the log file must be writable");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        log_dir,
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
    judged.expect_within("mvm spot-providers answered in Rust");
}
