//! What:
//!     Times bringing back three files of one payload size,
//!     looped in one turn,
//!     by this crate's functions against today's TypeScript functions through Node,
//!     in turns on the clock.
//! Why:
//!     The Rust piece replaces a Node program's file writing,
//!     and the timing shows it is not slower for the caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture.bring-back-results.ts loops bringBackRunCommitResults; the Rust arm loops bring_back_results.
//! ```

// What:     `#![cfg(unix)]` builds this test binary only on Unix.
// Why:      today's program and the stand-in driver run on Unix paths.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the functions under test.
use monochromatic_mvm::bringing_back_what_a_command_left::files_a_command_left::{
    GUEST_CHECKOUT_DIR,
    GuestPathStyle,
    ResultTarget,
    bring_back_results,
    result_targets,
};
/// Import the filesystem calls that write the driver input and check the files.
use std::fs;
/// Import the path types both arms work in.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts Node.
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
/// Import the JSON value type that writes the driver input.
use serde_json::Value;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Bytes in each of the three files both arms bring back.
const PAYLOAD_BYTES: usize = 64 * 1024;

/// Bringings back in one turn,
/// so one Node start is not the whole turn.
const TURNS_LOOP: usize = 10;

/// The warm-up rounds thrown away before counting.
const WARM_UP_ROUNDS: usize = 1;

/// The counted rounds before the first verdict.
const COUNTED_ROUNDS: usize = 5;

/// The counted rounds at most before a failing verdict.
const COUNTED_ROUNDS_AT_MOST: usize = 8;

/// Most times the direct arm may take what the subject takes.
const MOST_TIMES_SUBJECT: f64 = 1.25;

/// Most the two control arms may differ before the run says nothing.
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// The two arms and the folders they write into.
struct Arms {
    /// The folder the Rust arm writes into.
    rust_folder: PathBuf,
    /// The folder today's arm writes into.
    today_folder: PathBuf,
    /// The driver input naming the guest files for today's arm.
    input_path: PathBuf,
    /// The targets both arms bring back.
    targets: Vec<ResultTarget>,
    /// One payload both arms write,
    /// byte for byte.
    payload: Vec<u8>,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Arms {
    /// Bring the files back looped times in this arm and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started: Instant = Instant::now();
        if side == Side::Subject {
            let mut read_file = |_resolved: &str| -> Result<Vec<u8>, String> {
                return Ok(self.payload.clone());
            };
            for _turn in 0..TURNS_LOOP {
                let failures = bring_back_results(
                    self.rust_folder.as_path(),
                    self.targets.as_slice(),
                    GUEST_CHECKOUT_DIR,
                    GuestPathStyle::Posix,
                    &mut read_file,
                );
                assert!(
                    failures.is_empty(),
                    "the Rust arm must bring every file back"
                );
            }
        } else {
            let fixture: PathBuf =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture.bring-back-results.ts");
            let output = Command::new("node")
                .arg(fixture.as_os_str())
                .arg(self.input_path.as_os_str())
                .arg(self.today_folder.as_os_str())
                .output()
                .expect("Node must start to run today's functions");
            assert!(
                output.status.success(),
                "today's driver must end 0: {}",
                String::from_utf8_lossy(output.stderr.as_slice())
            );
        }
        return started.elapsed();
    }
}

/// Bringing the files back takes at most a quarter more than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node bringing back in turns', () => { ... });
/// ```
#[test]
fn bringing_back_files_costs_at_most_a_quarter_over_todays_program() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-bring-back-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let rust_folder: PathBuf = root.path().join("rust-view");
    let today_folder: PathBuf = root.path().join("today-view");
    fs::create_dir_all(rust_folder.as_path()).expect("the Rust folder must be creatable");
    fs::create_dir_all(today_folder.as_path()).expect("today's folder must be creatable");
    let payload: Vec<u8> = vec![b'x'; PAYLOAD_BYTES];
    let payload_text: String = String::from_utf8(payload.clone()).expect("the payload is text");
    let targets: Vec<ResultTarget> = result_targets(
        &[
            "one.txt".to_owned(),
            "two.txt".to_owned(),
            "three.txt".to_owned(),
        ],
        GuestPathStyle::Posix,
    )
    .expect("three plain names map");
    let mut guest_files: serde_json::Map<String, Value> = serde_json::Map::new();
    for name in ["one.txt", "two.txt", "three.txt"] {
        guest_files.insert(
            format!("{GUEST_CHECKOUT_DIR}/{name}"),
            Value::from(payload_text.clone()),
        );
    }
    let mut input: serde_json::Map<String, Value> = serde_json::Map::new();
    input.insert("commandExitCode".to_owned(), Value::from(0));
    input.insert("guestFiles".to_owned(), Value::Object(guest_files));
    input.insert("loop".to_owned(), Value::from(TURNS_LOOP));
    input.insert("machineName".to_owned(), Value::from("stand-in-machine"));
    input.insert("style".to_owned(), Value::from("posix"));
    input.insert(
        "targetsFromGuestPaths".to_owned(),
        Value::Array(vec![
            Value::from("one.txt"),
            Value::from("two.txt"),
            Value::from("three.txt"),
        ]),
    );
    let input_path: PathBuf = root.path().join("driver-input.json");
    fs::write(input_path.as_path(), Value::Object(input).to_string())
        .expect("the driver input must be writable");
    let mut arms: Arms = Arms {
        rust_folder,
        today_folder,
        input_path,
        targets,
        payload,
        _root: root,
    };
    let judged = compare_two_programs(
        &mut arms,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_SUBJECT,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    judged.expect_within("bringing back files in Rust");
}
