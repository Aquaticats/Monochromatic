//! What:
//!     Times `mvm --backend beam sizes` answered by this program against
//!     today's TypeScript program run directly,
//!     in turns on the clock.
//! Why:
//!     The command is now answered from the kept Beam price list without Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-beam-sizes-is.test.ts: alternate the Rust mvm and node cli.ts sizes.
//! ```

// What: `#![cfg(unix)]` builds this test binary only for Unix systems.
// Why:  the program under test exists on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that write the kept file.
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
    SystemTime,
    UNIX_EPOCH,
};

/// Import the timestamp type that formats the kept file's moment.
use jiff::Timestamp;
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
/// Import the JSON value type that writes the kept file.
use serde_json::Value;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Calendar day the stand-in price list carries as its read date,
/// copied from `FIXTURE_PRICE_READ_ON` in
/// `package/mvm/cli/src/backend/price-lists/fixture.price-lists.ts`.
const PRICE_READ_ON: &str = "2026-12-19";

/// The listing's first line both programs print,
/// built the way `beamSizesLines` in
/// `package/mvm/cli/src/backend/beam-size.ts` builds it.
const EXPECTED_PREFIX: &str = "Beam has no fixed server types: a create asks for 4 vCPUs and 8192 MiB (8.00 GiB) of memory to satisfy the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number) in region global; Beam price list read on 2026-12-19; it asks for spot first, then shared, then performance, which is taken when spot or shared is unavailable or shared refuses the machine's size:";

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

/// Milliseconds since 1970 of the current moment.
fn now_ms() -> i64 {
    let span = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock must be after 1970");
    return i64::try_from(span.as_millis()).expect("the clock must fit in milliseconds");
}

/// Format the current moment as an ISO timestamp with milliseconds.
fn iso_now() -> String {
    let instant = Timestamp::from_millisecond(now_ms()).expect("moment must be in range");
    return instant.strftime("%Y-%m-%dT%H:%M:%S.%3fZ").to_string();
}

/// Write the fresh kept Beam price list both programs read.
fn write_fresh_file(home: &Path) {
    let dir: PathBuf = home.join(".cache").join("mvm").join("price-lists");
    fs::create_dir_all(dir.as_path()).expect("the price list folder must be creatable");
    let mut entries = serde_json::Map::new();
    // The three tiers and their rates are the rows of
    // `package/mvm/cli/src/backend/price-lists/fixture.price-lists.ts`
    // (`FIXTURE_BEAM_RATES`), captured from Beam's pricing page read on
    // 2026-12-19.
    for (tier, cpu_per_hour, memory_gib_hour) in [
        ("spot", 0.0063, 0.00135),
        ("shared", 0.011, 0.0055),
        ("performance", 0.05, 0.01),
    ] {
        let mut rates = serde_json::Map::new();
        rates.insert("cpuPerHour".to_owned(), Value::from(cpu_per_hour));
        rates.insert("memoryGiBHour".to_owned(), Value::from(memory_gib_hour));
        entries.insert(tier.to_owned(), Value::Object(rates));
    }
    let mut file_map = serde_json::Map::new();
    file_map.insert("version".to_owned(), Value::from(1));
    file_map.insert(
        "source".to_owned(),
        Value::String("https://example.test/pricing.md".to_owned()),
    );
    file_map.insert("readOn".to_owned(), Value::String(PRICE_READ_ON.to_owned()));
    file_map.insert("savedAt".to_owned(), Value::String(iso_now()));
    file_map.insert("entries".to_owned(), Value::Object(entries));
    let file = Value::Object(file_map);
    fs::write(dir.join("beam.json").as_path(), file.to_string())
        .expect("the price list file must be writable");
}

/// The two programs that take turns and the kept file both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// The folder holding both programs' home and fresh kept file.
    home: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Run the call once through the Rust program or directly and answer the
    /// clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            let mut built = Command::new(BIN);
            built.args(["--backend", "beam", "sizes"]);
            built
        } else {
            let mut direct = Command::new("node");
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "beam", "sizes"]);
            direct
        };
        command.env("HOME", self.home.as_os_str());
        command.env_remove("MVM_BACKEND");
        command.env_remove("MVM_PRICE_LISTS_DIR");
        command.env_remove("XDG_CACHE_HOME");
        command.env_remove("MVM_BEAM_COMMAND");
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
            stdout.starts_with(EXPECTED_PREFIX),
            "the timed program must print today's listing header"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend beam sizes` takes at most a quarter more time than
/// today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts sizes in turns', () => { ... });
/// ```
#[test]
fn beam_sizes_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-beam-sizes-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    write_fresh_file(home.as_path());
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        home,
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
    judged.expect_within("mvm --backend beam sizes answered in Rust");
}
