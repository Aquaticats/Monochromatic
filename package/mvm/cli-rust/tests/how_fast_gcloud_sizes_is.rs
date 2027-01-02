//! What:
//!     Times `mvm --backend gcloud sizes` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock.
//! Why:
//!     The command is now answered from the kept machine types and price list without Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-gcloud-sizes-is.test.ts: alternate the Rust mvm and node cli.ts sizes.
//! ```

// What: `#![cfg(unix)]` builds this test binary only for Unix systems.
// Why:  the program under test exists on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that write the kept files.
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

/// Import the timestamp type that formats the kept files' moments.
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
/// Import the JSON value type that writes the kept files.
use serde_json::Value;
/// Import the SHA-256 digest that names the kept machine-types file.
use sha2::{
    Digest,
    Sha256,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Made-up project id whose digest names the kept machine-types file.
const PROJECT: &str = "blue-example-project";

/// Made-up zone both programs list.
const ZONE: &str = "northamerica-northeast1-a";

/// Region the made-up zone belongs to.
const REGION: &str = "northamerica-northeast1";

/// The listing's first line prefix both programs print.
const EXPECTED_PREFIX: &str = "on Google Cloud in northamerica-northeast1-a, 1 machine type fits the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number), ordered cheapest first by the spot rate from the Google Cloud price list read on 2026-12-19; the first 1:";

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

/// Write the fresh kept files today's program and this program read,
/// including the kept zone list the listing uses without named zones.
fn write_fresh_files(home: &Path) {
    let digest_bytes = Sha256::digest(PROJECT.as_bytes());
    let mut digest: String = String::new();
    for byte in digest_bytes {
        digest.push_str(format!("{byte:02x}").as_str());
    }
    let read_at: String = iso_now();
    let types_dir: PathBuf = home.join(".cache").join("mvm").join("gcloud-machine-types");
    fs::create_dir_all(types_dir.as_path()).expect("the kept types folder must be creatable");
    let mut machine_type = serde_json::Map::new();
    machine_type.insert("name".to_owned(), Value::String("n4-highcpu-4".to_owned()));
    machine_type.insert("accelerators".to_owned(), Value::Array(Vec::new()));
    machine_type.insert("zone".to_owned(), Value::String(ZONE.to_owned()));
    machine_type.insert("region".to_owned(), Value::String(REGION.to_owned()));
    machine_type.insert("vcpus".to_owned(), Value::from(4));
    machine_type.insert("memoryGiB".to_owned(), Value::from(8));
    let mut zone = serde_json::Map::new();
    zone.insert("readAt".to_owned(), Value::String(read_at));
    zone.insert(
        "types".to_owned(),
        Value::Array(vec![Value::Object(machine_type)]),
    );
    let mut zones = serde_json::Map::new();
    zones.insert(ZONE.to_owned(), Value::Object(zone));
    let mut kept_map = serde_json::Map::new();
    kept_map.insert("zones".to_owned(), Value::Object(zones));
    let kept = Value::Object(kept_map);
    fs::write(
        types_dir.join(format!("{digest}.shape-2.json")).as_path(),
        kept.to_string(),
    )
    .expect("the kept types file must be writable");
    let mut kept_zone = serde_json::Map::new();
    kept_zone.insert("name".to_owned(), Value::String(ZONE.to_owned()));
    kept_zone.insert("region".to_owned(), Value::String(REGION.to_owned()));
    kept_zone.insert("status".to_owned(), Value::String("UP".to_owned()));
    let mut zone_list_map = serde_json::Map::new();
    zone_list_map.insert("readAt".to_owned(), Value::String(iso_now()));
    zone_list_map.insert(
        "zones".to_owned(),
        Value::Array(vec![Value::Object(kept_zone)]),
    );
    fs::write(
        types_dir
            .join(format!("zones-{digest}.shape-1.json"))
            .as_path(),
        Value::Object(zone_list_map).to_string(),
    )
    .expect("the kept zones file must be writable");
    let prices_dir: PathBuf = home.join(".cache").join("mvm").join("price-lists");
    fs::create_dir_all(prices_dir.as_path()).expect("the price list folder must be creatable");
    let mut entries: Vec<Value> = Vec::new();
    for (resource, usage, usd_per_hour) in [
        ("CPU", "Preemptible", 0.00604),
        ("RAM", "Preemptible", 0.0008),
        ("CPU", "OnDemand", 0.0302),
        ("RAM", "OnDemand", 0.004),
    ] {
        let mut entry = serde_json::Map::new();
        entry.insert("family".to_owned(), Value::String("n4".to_owned()));
        entry.insert("region".to_owned(), Value::String(REGION.to_owned()));
        entry.insert("resource".to_owned(), Value::String(resource.to_owned()));
        entry.insert("usage".to_owned(), Value::String(usage.to_owned()));
        entry.insert("usdPerHour".to_owned(), Value::from(usd_per_hour));
        entries.push(Value::Object(entry));
    }
    let mut prices_map = serde_json::Map::new();
    prices_map.insert("version".to_owned(), Value::from(1));
    prices_map.insert(
        "source".to_owned(),
        Value::String("https://example.test/skus".to_owned()),
    );
    prices_map.insert("readOn".to_owned(), Value::String("2026-12-19".to_owned()));
    prices_map.insert("savedAt".to_owned(), Value::String(iso_now()));
    prices_map.insert("entries".to_owned(), Value::Array(entries));
    let prices = Value::Object(prices_map);
    fs::write(
        prices_dir.join("gcloud-compute.json").as_path(),
        prices.to_string(),
    )
    .expect("the price list file must be writable");
}

/// The two programs that take turns and the kept files both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// The folder holding both programs' home and fresh kept files.
    home: PathBuf,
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
            built.args(["--backend", "gcloud", "sizes"]);
            built
        } else {
            let mut direct = Command::new("node");
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "gcloud", "sizes"]);
            direct
        };
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_GCLOUD_PROJECT", PROJECT);
        command.env_remove("MVM_GCLOUD_ZONES");
        command.env_remove("MVM_GCLOUD_MACHINE_TYPE");
        command.env_remove("MVM_PRICE_LISTS_DIR");
        command.env_remove("XDG_CACHE_HOME");
        command.env_remove("CLOUDSDK_CONFIG");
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

/// Answering `--backend gcloud sizes` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts sizes in turns', () => { ... });
/// ```
#[test]
fn gcloud_sizes_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-gcloud-sizes-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    write_fresh_files(home.as_path());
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
    judged.expect_within("mvm --backend gcloud sizes answered in Rust");
}
