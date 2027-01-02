//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program for `--backend gcloud sizes`,
//!     over the same made-up kept machine types and price list,
//!     comparing both programs' streams byte for byte.
//! Why:
//!     The Rust program answers the listing from the kept files without starting Node,
//!     and hands the whole call over when a file is missing,
//!     unreadable or older than today's program accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-sizes.test.ts: run both programs with one HOME holding fresh or old kept files.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in scripts, permissions and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that build the sandbox and its kept files.
use std::fs;
/// Import `PermissionsExt` to make the stand-in scripts executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts each program.
use std::process::{
    Command,
    Output,
};
/// Import the wall clock for the kept files' moments.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the timestamp type that formats the kept files' moments.
use jiff::Timestamp;
/// Import the JSON value type that writes the made-up kept files.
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

/// First made-up zone,
/// in the region its name names.
const ZONE_A: &str = "northamerica-northeast1-a";
/// Region of the first made-up zone.
const REGION_A: &str = "northamerica-northeast1";

/// Second made-up zone,
/// in the region its name names.
const ZONE_B: &str = "us-central1-a";
/// Region of the second made-up zone.
const REGION_B: &str = "us-central1";

/// Third made-up zone,
/// kept in the file but not named by `MVM_GCLOUD_ZONES`.
const ZONE_C: &str = "us-east1-b";
/// Region of the unnamed third zone.
const REGION_C: &str = "us-east1";

/// The zone list both programs read from `MVM_GCLOUD_ZONES`.
const ZONES_TEXT: &str = "northamerica-northeast1-a,us-central1-a";

/// Entries naming a region and one of its zones and another region's zone,
/// to check region expansion,
/// order and deduplication.
const REGION_AND_ZONE_TEXT: &str = "us-central1,us-central1-a,us-east1-b";

/// A region no kept zone belongs to.
const UNKNOWN_REGION: &str = "nowhere-nowhere1";

/// Milliseconds in one second.
const ONE_SECOND_MS: i64 = 1_000;

/// Milliseconds in one day.
const DAY_MS: i64 = 86_400_000;

/// An age comfortably inside the kept files' one-day limit.
const FRESH_AGE_MS: i64 = 3_600_000;

/// An age one second past the kept files' one-day limit.
const ONE_SECOND_TOO_OLD_MS: i64 = DAY_MS + ONE_SECOND_MS;

/// An age older than the kept files' one-day limit.
const OLD_AGE_MS: i64 = 2 * DAY_MS;

/// One scenario both programs must answer alike.
struct Scenario {
    /// The case's name in failure messages.
    name: &'static str,
    /// Arguments to the `sizes` command after `--backend gcloud sizes`.
    args: &'static [&'static str],
    /// Age of the kept machine-types file,
    /// or none to leave it absent.
    kept_age_ms: Option<i64>,
    /// Age of the dated price list,
    /// or none to leave it absent.
    price_age_ms: Option<i64>,
    /// Whether the project comes from gcloud's configuration files instead of `MVM_GCLOUD_PROJECT`.
    project_from_config: bool,
    /// Whether `MVM_GCLOUD_ZONES` names the zones.
    zones_from_env: bool,
    /// Whether a stand-in `gcloud` answers the calls today's program may make.
    stand_in_gcloud: bool,
    /// Whether the Rust program must hand the call over to Node.
    expect_handover: bool,
}

/// The scenarios both programs answer.
const SCENARIOS: [Scenario; 18] = [
    Scenario {
        name: "default floors",
        args: &[],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "named machine type",
        args: &["--server-type", "n4-standard-16"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "on-demand rental",
        args: &["--rental", "on-demand"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "no-spot rental",
        args: &["--no-spot"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "arm64 image",
        args: &["--image", "ubuntu-2604-lts-arm64"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "kvm need",
        args: &["--needs-vm", "kvm"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "graphics card need",
        args: &["--needs-vm", "graphics-card"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "vcpus and memory floors",
        args: &["--vcpus", "8", "--memory", "16"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "disk floor with the default floors",
        args: &["--disk-gib", "100"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "named type beside a floor refused",
        args: &["--server-type", "n4-highcpu-4", "--vcpus", "4"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "nothing fits the floors",
        args: &["--vcpus", "64"],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "project from gcloud configuration files",
        args: &[],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: true,
        zones_from_env: true,
        stand_in_gcloud: false,
        expect_handover: false,
    },
    Scenario {
        name: "missing kept machine types",
        args: &[],
        kept_age_ms: None,
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: true,
        expect_handover: true,
    },
    Scenario {
        name: "old kept machine types",
        args: &[],
        kept_age_ms: Some(OLD_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: true,
        expect_handover: true,
    },
    Scenario {
        name: "old price list",
        args: &[],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(OLD_AGE_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: true,
        expect_handover: true,
    },
    Scenario {
        name: "missing price list",
        args: &[],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: None,
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: true,
        expect_handover: true,
    },
    Scenario {
        name: "price list one second too old",
        args: &[],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(ONE_SECOND_TOO_OLD_MS),
        project_from_config: false,
        zones_from_env: true,
        stand_in_gcloud: true,
        expect_handover: true,
    },
    Scenario {
        name: "zones not named",
        args: &[],
        kept_age_ms: Some(FRESH_AGE_MS),
        price_age_ms: Some(FRESH_AGE_MS),
        project_from_config: false,
        zones_from_env: false,
        stand_in_gcloud: true,
        expect_handover: true,
    },
];

/// What the kept zone list holds in a kept-zones case.
#[derive(Clone, Copy)]
enum KeptZonesState {
    /// Older than its limit by this many milliseconds,
    /// negative for a moment in the future.
    Aged(i64),
    /// Same as `Aged`,
    /// with the third zone's status set to `DOWN`.
    DownZoneAged(i64),
    /// The file holds truncated JSON.
    Damaged,
    /// The file holds a zone without its status.
    WrongShape,
    /// No kept zone list file stands.
    Missing,
}

/// One kept-zones scenario both programs must answer alike.
struct ZoneScenario {
    /// The case's name in failure messages.
    name: &'static str,
    /// Arguments to the `sizes` command after `--backend gcloud sizes`.
    args: &'static [&'static str],
    /// `MVM_GCLOUD_ZONES` text when the environment names the entries.
    zones_env: Option<&'static str>,
    /// What the kept zone list holds.
    kept_zones: KeptZonesState,
    /// Whether the Rust program must hand the call over to Node.
    expect_handover: bool,
}

/// The kept zone list cases both programs answer.
const ZONE_SCENARIOS: [ZoneScenario; 12] = [
    ZoneScenario {
        name: "no zones named from a fresh kept zone list",
        args: &[],
        zones_env: None,
        kept_zones: KeptZonesState::Aged(FRESH_AGE_MS),
        expect_handover: false,
    },
    ZoneScenario {
        name: "a region in --location",
        args: &["--location", REGION_A],
        zones_env: None,
        kept_zones: KeptZonesState::Aged(FRESH_AGE_MS),
        expect_handover: false,
    },
    ZoneScenario {
        name: "a region in MVM_GCLOUD_ZONES",
        args: &[],
        zones_env: Some(REGION_A),
        kept_zones: KeptZonesState::Aged(FRESH_AGE_MS),
        expect_handover: false,
    },
    ZoneScenario {
        name: "a region and a zone together",
        args: &["--location", REGION_AND_ZONE_TEXT],
        zones_env: None,
        kept_zones: KeptZonesState::Aged(FRESH_AGE_MS),
        expect_handover: false,
    },
    ZoneScenario {
        name: "a zone that is not up",
        args: &["--location", REGION_C],
        zones_env: None,
        kept_zones: KeptZonesState::DownZoneAged(FRESH_AGE_MS),
        expect_handover: false,
    },
    ZoneScenario {
        name: "a region nobody knows",
        args: &["--location", UNKNOWN_REGION],
        zones_env: None,
        kept_zones: KeptZonesState::Aged(FRESH_AGE_MS),
        expect_handover: false,
    },
    ZoneScenario {
        name: "kept zone list exactly at its limit",
        args: &[],
        zones_env: None,
        kept_zones: KeptZonesState::Aged(DAY_MS),
        expect_handover: true,
    },
    ZoneScenario {
        name: "kept zone list one second past its limit",
        args: &[],
        zones_env: None,
        kept_zones: KeptZonesState::Aged(DAY_MS + ONE_SECOND_MS),
        expect_handover: true,
    },
    ZoneScenario {
        name: "kept zone list from the future",
        args: &[],
        zones_env: None,
        // An hour ahead,
        // so the list is still from the future after both programs ran on a slow machine.
        kept_zones: KeptZonesState::Aged(-FRESH_AGE_MS),
        expect_handover: true,
    },
    ZoneScenario {
        name: "damaged kept zone list",
        args: &[],
        zones_env: None,
        kept_zones: KeptZonesState::Damaged,
        expect_handover: true,
    },
    ZoneScenario {
        name: "kept zone list of another shape",
        args: &[],
        zones_env: None,
        kept_zones: KeptZonesState::WrongShape,
        expect_handover: true,
    },
    ZoneScenario {
        name: "missing kept zone list",
        args: &[],
        zones_env: None,
        kept_zones: KeptZonesState::Missing,
        expect_handover: true,
    },
];

/// One case's disposable folder and the programs' environment.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`.
    bin: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the stand-in `gcloud` writes its words to.
    gcloud_log: PathBuf,
    /// The gcloud configuration folder `CLOUDSDK_CONFIG` names.
    gcloud_config: PathBuf,
    /// `MVM_GCLOUD_COMMAND` naming the stand-in `gcloud` as a JSON array.
    gcloud_command: String,
}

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

/// Milliseconds since 1970 of the current moment.
fn now_ms() -> i64 {
    let span = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock must be after 1970");
    return i64::try_from(span.as_millis()).expect("the clock must fit in milliseconds");
}

/// Format a moment a given age before now as an ISO timestamp with milliseconds.
fn iso_ago(age_ms: i64) -> String {
    let instant = Timestamp::from_millisecond(now_ms() - age_ms).expect("moment must be in range");
    return instant.strftime("%Y-%m-%dT%H:%M:%S.%3fZ").to_string();
}

/// The hex SHA-256 digest of the made-up project id.
fn project_digest() -> String {
    let bytes = Sha256::digest(PROJECT.as_bytes());
    let mut hex: String = String::new();
    for byte in bytes {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    return hex;
}

/// Build a sandbox holding a trap `node`,
/// a stand-in `gcloud` and gcloud's configuration folder.
fn make_sandbox(prefix: &str) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let node_marker: PathBuf = root.path().join("node-started");
    let gcloud_log: PathBuf = root.path().join("gcloud-calls");
    let real_node: PathBuf = node_on_path();
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nexec \"{}\" \"$@\"\n",
            node_marker.display(),
            real_node.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    let gcloud_script: PathBuf = bin.join("gcloud");
    fs::write(
        gcloud_script.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"{}\"\nexit 1\n",
            gcloud_log.display()
        ),
    )
    .expect("the stand-in gcloud must be writable");
    fs::set_permissions(gcloud_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the stand-in gcloud must be executable");
    let gcloud_config: PathBuf = root.path().join("gcloud-config");
    fs::create_dir_all(gcloud_config.join("configurations").as_path())
        .expect("the gcloud configuration folder must be creatable");
    fs::write(gcloud_config.join("active_config").as_path(), "default\n")
        .expect("the active config must be writable");
    fs::write(
        gcloud_config
            .join("configurations")
            .join("config_default")
            .as_path(),
        "[core]\nproject = blue-example-project\n",
    )
    .expect("the configuration file must be writable");
    let gcloud_command: String = format!("[\"{}\"]", gcloud_script.display());
    return Sandbox {
        _root: root,
        home,
        bin,
        node_marker,
        gcloud_log,
        gcloud_config,
        gcloud_command,
    };
}

/// Build one kept machine-type record.
fn kept_type(
    name: &str,
    zone: &str,
    region: &str,
    vcpus: u32,
    memory_gib: u32,
    architecture: Option<&str>,
) -> serde_json::Value {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::String(name.to_owned()));
    record.insert("accelerators".to_owned(), Value::Array(Vec::new()));
    record.insert("zone".to_owned(), Value::String(zone.to_owned()));
    record.insert("region".to_owned(), Value::String(region.to_owned()));
    record.insert("vcpus".to_owned(), Value::from(vcpus));
    record.insert("memoryGiB".to_owned(), Value::from(memory_gib));
    if let Some(word) = architecture {
        record.insert("architecture".to_owned(), Value::String(word.to_owned()));
    }
    return Value::Object(record);
}

/// Build one kept zone record.
fn kept_zone_record(
    name: &str,
    region: &str,
    status: &str,
) -> serde_json::Value {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::String(name.to_owned()));
    record.insert("region".to_owned(), Value::String(region.to_owned()));
    record.insert("status".to_owned(), Value::String(status.to_owned()));
    return Value::Object(record);
}

/// Build one normalized price rate record.
fn rate(
    family: &str,
    region: &str,
    resource: &str,
    usage: &str,
    usd_per_hour: f64,
) -> serde_json::Value {
    let mut entry = serde_json::Map::new();
    entry.insert("family".to_owned(), Value::String(family.to_owned()));
    entry.insert("region".to_owned(), Value::String(region.to_owned()));
    entry.insert("resource".to_owned(), Value::String(resource.to_owned()));
    entry.insert("usage".to_owned(), Value::String(usage.to_owned()));
    entry.insert("usdPerHour".to_owned(), Value::from(usd_per_hour));
    return Value::Object(entry);
}

/// Add both usage kinds of one family's CPU and RAM rates in one region.
fn add_family_rates(
    entries: &mut Vec<serde_json::Value>,
    family: &str,
    region: &str,
    spot_cpu: f64,
    spot_ram: f64,
    standard_cpu: f64,
    standard_ram: f64,
) {
    entries.push(rate(family, region, "CPU", "Preemptible", spot_cpu));
    entries.push(rate(family, region, "RAM", "Preemptible", spot_ram));
    entries.push(rate(family, region, "CPU", "OnDemand", standard_cpu));
    entries.push(rate(family, region, "RAM", "OnDemand", standard_ram));
}

/// The made-up price list's rate entries.
fn price_entries() -> Vec<serde_json::Value> {
    let mut entries: Vec<serde_json::Value> = Vec::new();
    add_family_rates(&mut entries, "n4", REGION_A, 0.00604, 0.0008, 0.0302, 0.004);
    add_family_rates(
        &mut entries,
        "n4",
        REGION_B,
        0.00845,
        0.0012,
        0.0382,
        0.0051,
    );
    add_family_rates(&mut entries, "n1", REGION_A, 0.005, 0.0007, 0.025, 0.0035);
    add_family_rates(&mut entries, "n1", REGION_B, 0.006, 0.0009, 0.03, 0.004);
    add_family_rates(&mut entries, "n2", REGION_A, 0.004, 0.0006, 0.02, 0.003);
    add_family_rates(&mut entries, "n2", REGION_B, 0.005, 0.0008, 0.025, 0.0035);
    add_family_rates(&mut entries, "e2", REGION_A, 0.002, 0.0003, 0.01, 0.0015);
    add_family_rates(&mut entries, "e2", REGION_B, 0.0025, 0.0004, 0.012, 0.0018);
    add_family_rates(&mut entries, "e2", REGION_C, 0.001, 0.0001, 0.005, 0.0005);
    add_family_rates(&mut entries, "n4a", REGION_A, 0.006, 0.0008, 0.03, 0.004);
    entries.push(rate(
        "nvidia-tesla-t4",
        REGION_A,
        "GPU",
        "Preemptible",
        0.0005,
    ));
    entries.push(rate("nvidia-tesla-t4", REGION_A, "GPU", "OnDemand", 0.0035));
    return entries;
}

/// Write the made-up kept machine-types file when an age is given.
fn write_kept_types(
    home: &Path,
    age_ms: i64,
) {
    let zone_a_types: Vec<serde_json::Value> = vec![
        kept_type("n4-highcpu-4", ZONE_A, REGION_A, 4, 8, None),
        kept_type("n4-standard-16", ZONE_A, REGION_A, 16, 64, None),
        kept_type("n1-standard-8", ZONE_A, REGION_A, 8, 16, None),
        kept_type("n2-standard-4", ZONE_A, REGION_A, 4, 16, None),
        kept_type("e2-standard-4", ZONE_A, REGION_A, 4, 16, None),
        kept_type("n4a-standard-4", ZONE_A, REGION_A, 4, 8, Some("ARM64")),
        kept_type("n1-standard-4", ZONE_A, REGION_A, 4, 8, None),
        kept_type("n2-highmem-4", ZONE_A, REGION_A, 4, 16, None),
    ];
    let zone_b_types: Vec<serde_json::Value> = vec![
        kept_type("n4-highcpu-4", ZONE_B, REGION_B, 4, 8, None),
        kept_type("n4-standard-16", ZONE_B, REGION_B, 16, 64, None),
        kept_type("n1-standard-8", ZONE_B, REGION_B, 8, 16, None),
        kept_type("n2-standard-4", ZONE_B, REGION_B, 4, 16, None),
        kept_type("e2-standard-4", ZONE_B, REGION_B, 4, 16, None),
    ];
    let zone_c_types: Vec<serde_json::Value> =
        vec![kept_type("e2-standard-4", ZONE_C, REGION_C, 4, 16, None)];
    let read_at: String = iso_ago(age_ms);
    let mut zones = serde_json::Map::new();
    let mut zone_a = serde_json::Map::new();
    zone_a.insert("readAt".to_owned(), Value::String(read_at.clone()));
    zone_a.insert("types".to_owned(), Value::Array(zone_a_types));
    zones.insert(ZONE_A.to_owned(), Value::Object(zone_a));
    let mut zone_b = serde_json::Map::new();
    zone_b.insert("readAt".to_owned(), Value::String(read_at.clone()));
    zone_b.insert("types".to_owned(), Value::Array(zone_b_types));
    zones.insert(ZONE_B.to_owned(), Value::Object(zone_b));
    let mut zone_c = serde_json::Map::new();
    zone_c.insert("readAt".to_owned(), Value::String(read_at));
    zone_c.insert("types".to_owned(), Value::Array(zone_c_types));
    zones.insert(ZONE_C.to_owned(), Value::Object(zone_c));
    let mut file_map = serde_json::Map::new();
    file_map.insert("zones".to_owned(), Value::Object(zones));
    let file = Value::Object(file_map);
    let dir: PathBuf = home.join(".cache").join("mvm").join("gcloud-machine-types");
    fs::create_dir_all(dir.as_path()).expect("the kept types folder must be creatable");
    let path: PathBuf = dir.join(format!("{}.shape-2.json", project_digest()));
    fs::write(path.as_path(), file.to_string()).expect("the kept types file must be writable");
}

/// Write the made-up dated price list when an age is given.
fn write_price_list(
    home: &Path,
    age_ms: i64,
) {
    let dir: PathBuf = home.join(".cache").join("mvm").join("price-lists");
    fs::create_dir_all(dir.as_path()).expect("the price list folder must be creatable");
    let mut file_map = serde_json::Map::new();
    file_map.insert("version".to_owned(), Value::from(1));
    file_map.insert(
        "source".to_owned(),
        Value::String("https://example.test/skus".to_owned()),
    );
    file_map.insert("readOn".to_owned(), Value::String("2026-12-19".to_owned()));
    file_map.insert("savedAt".to_owned(), Value::String(iso_ago(age_ms)));
    file_map.insert("entries".to_owned(), Value::Array(price_entries()));
    let file = Value::Object(file_map);
    fs::write(dir.join("gcloud-compute.json").as_path(), file.to_string())
        .expect("the price list file must be writable");
}

/// Write one whole kept zone list when its state gives zones.
fn write_zone_list(
    path: &Path,
    age_ms: i64,
    third_status: &str,
) {
    let zones: Vec<serde_json::Value> = vec![
        kept_zone_record(ZONE_A, REGION_A, "UP"),
        kept_zone_record(ZONE_B, REGION_B, "UP"),
        kept_zone_record(ZONE_C, REGION_C, third_status),
    ];
    let mut file_map = serde_json::Map::new();
    file_map.insert("readAt".to_owned(), Value::String(iso_ago(age_ms)));
    file_map.insert("zones".to_owned(), Value::Array(zones));
    fs::write(path, Value::Object(file_map).to_string())
        .expect("the kept zones file must be writable");
}

/// Write the made-up kept zone list in the case's state.
fn write_kept_zones(
    home: &Path,
    state: KeptZonesState,
) {
    let dir: PathBuf = home.join(".cache").join("mvm").join("gcloud-machine-types");
    fs::create_dir_all(dir.as_path()).expect("the kept types folder must be creatable");
    let path: PathBuf = dir.join(format!("zones-{}.shape-1.json", project_digest()));
    match state {
        KeptZonesState::Aged(age_ms) => write_zone_list(path.as_path(), age_ms, "UP"),
        KeptZonesState::DownZoneAged(age_ms) => write_zone_list(path.as_path(), age_ms, "DOWN"),
        KeptZonesState::Damaged => {
            fs::write(path.as_path(), "{\"readAt\":")
                .expect("the damaged kept zones file must be writable");
        }
        KeptZonesState::WrongShape => {
            let mut file_map = serde_json::Map::new();
            file_map.insert("readAt".to_owned(), Value::String(iso_ago(FRESH_AGE_MS)));
            let mut without_status = serde_json::Map::new();
            without_status.insert("name".to_owned(), Value::String(ZONE_A.to_owned()));
            without_status.insert("region".to_owned(), Value::String(REGION_A.to_owned()));
            file_map.insert(
                "zones".to_owned(),
                Value::Array(vec![Value::Object(without_status)]),
            );
            fs::write(path.as_path(), Value::Object(file_map).to_string())
                .expect("the wrong-shape kept zones file must be writable");
        }
        KeptZonesState::Missing => {
            if path.exists() {
                fs::remove_file(path.as_path()).expect("the kept zones file must be removable");
            }
        }
    }
}

/// Run one program with the case's arguments and environment.
fn run_sizes_program(
    program: &Path,
    pre_words: &[&str],
    args: &[&str],
    project_from_config: bool,
    zones_env: Option<&str>,
    stand_in_gcloud: bool,
    sandbox: &Sandbox,
) -> Output {
    let mut command = Command::new(program);
    command.args(pre_words);
    command.args(["--backend", "gcloud", "sizes"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    if project_from_config {
        command.env("CLOUDSDK_CONFIG", sandbox.gcloud_config.as_os_str());
    } else {
        command.env("MVM_GCLOUD_PROJECT", PROJECT);
    }
    if let Some(text) = zones_env {
        command.env("MVM_GCLOUD_ZONES", text);
    }
    if stand_in_gcloud {
        command.env("MVM_GCLOUD_COMMAND", sandbox.gcloud_command.as_str());
    }
    return file_sink_off::with_file_sink_off(command)
        .output()
        .expect("the program under test must start");
}

/// Run one program with the case's environment.
fn run_program(
    program: &Path,
    pre_words: &[&str],
    scenario: &Scenario,
    sandbox: &Sandbox,
) -> Output {
    let zones_env: Option<&str> = if scenario.zones_from_env {
        Some(ZONES_TEXT)
    } else {
        None
    };
    return run_sizes_program(
        program,
        pre_words,
        scenario.args,
        scenario.project_from_config,
        zones_env,
        scenario.stand_in_gcloud,
        sandbox,
    );
}

/// Remove the trap `node` marker between runs.
fn clear_marker(sandbox: &Sandbox) {
    if sandbox.node_marker.exists() {
        fs::remove_file(sandbox.node_marker.as_path()).expect("the old marker must be removable");
    }
}

/// Both programs print the same streams and status for every case,
/// and the Rust one starts Node and asks gcloud nothing only when a kept file is fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers sizes word for word and hands over on a missing or old list', () => { ... });
/// ```
#[test]
fn both_programs_answer_gcloud_sizes_scenarios_byte_for_byte() {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    for scenario in SCENARIOS {
        let sandbox: Sandbox = make_sandbox("mvm-gcloud-sizes-");
        if let Some(age) = scenario.kept_age_ms {
            write_kept_types(sandbox.home.as_path(), age);
        } else {
            let path: PathBuf = sandbox
                .home
                .join(".cache")
                .join("mvm")
                .join("gcloud-machine-types")
                .join(format!("{}.shape-2.json", project_digest()));
            if path.exists() {
                fs::remove_file(path.as_path()).expect("the kept types file must be removable");
            }
        }
        if let Some(age) = scenario.price_age_ms {
            write_price_list(sandbox.home.as_path(), age);
        } else {
            let path: PathBuf = sandbox
                .home
                .join(".cache")
                .join("mvm")
                .join("price-lists")
                .join("gcloud-compute.json");
            if path.exists() {
                fs::remove_file(path.as_path()).expect("the price list file must be removable");
            }
        }
        clear_marker(&sandbox);
        let rust_output: Output = run_program(Path::new(BIN), &[], &scenario, &sandbox);
        let rust_started_node: bool = sandbox.node_marker.exists();
        let rust_asked_gcloud: bool = sandbox.gcloud_log.exists();
        if scenario.expect_handover {
            assert!(
                rust_started_node,
                "mvm must hand the {} case over to Node",
                scenario.name
            );
        } else {
            assert!(
                !rust_started_node,
                "mvm must answer the {} case without starting Node",
                scenario.name
            );
            assert!(
                !rust_asked_gcloud,
                "mvm must ask gcloud nothing for the {} case",
                scenario.name
            );
        }
        clear_marker(&sandbox);
        let ts_output: Output =
            run_program(node.as_path(), &[cli_text.as_str()], &scenario, &sandbox);
        let rust_stdout: String =
            String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
        let rust_stderr: String =
            String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
        let ts_stdout: String = String::from_utf8_lossy(ts_output.stdout.as_slice()).into_owned();
        let ts_stderr: String = String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned();
        assert_eq!(
            (
                rust_output.status.code(),
                rust_stdout.as_str(),
                rust_stderr.as_str()
            ),
            (
                ts_output.status.code(),
                ts_stdout.as_str(),
                ts_stderr.as_str()
            ),
            "the two programs must answer the {} case alike",
            scenario.name
        );
    }
}

/// The Rust program answers `--no-spot` byte for byte as `--rental on-demand` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers --no-spot like --rental on-demand', () => { ... });
/// ```
#[test]
fn no_spot_answers_like_on_demand() {
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-no-spot-");
    write_kept_types(sandbox.home.as_path(), FRESH_AGE_MS);
    write_price_list(sandbox.home.as_path(), FRESH_AGE_MS);
    let no_spot: Output = run_sizes_program(
        Path::new(BIN),
        &[],
        &["--no-spot"],
        false,
        Some(ZONES_TEXT),
        false,
        &sandbox,
    );
    let on_demand: Output = run_sizes_program(
        Path::new(BIN),
        &[],
        &["--rental", "on-demand"],
        false,
        Some(ZONES_TEXT),
        false,
        &sandbox,
    );
    assert_eq!(
        (
            no_spot.status.code(),
            String::from_utf8_lossy(no_spot.stdout.as_slice()),
            String::from_utf8_lossy(no_spot.stderr.as_slice()),
        ),
        (
            on_demand.status.code(),
            String::from_utf8_lossy(on_demand.stdout.as_slice()),
            String::from_utf8_lossy(on_demand.stderr.as_slice()),
        ),
        "--no-spot must answer byte for byte like --rental on-demand",
    );
}

/// Both programs print the same streams and status for every kept-zones case,
/// and the Rust one starts Node and asks gcloud nothing while the kept zone list is fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers sizes from a fresh kept zone list and hands over on a missing or stale one', () => { ... });
/// ```
#[test]
fn both_programs_answer_kept_zones_byte_for_byte() {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    for scenario in ZONE_SCENARIOS {
        let sandbox: Sandbox = make_sandbox("mvm-gcloud-kept-zones-");
        write_kept_types(sandbox.home.as_path(), FRESH_AGE_MS);
        write_price_list(sandbox.home.as_path(), FRESH_AGE_MS);
        write_kept_zones(sandbox.home.as_path(), scenario.kept_zones);
        clear_marker(&sandbox);
        let rust_output: Output = run_sizes_program(
            Path::new(BIN),
            &[],
            scenario.args,
            false,
            scenario.zones_env,
            scenario.expect_handover,
            &sandbox,
        );
        let rust_started_node: bool = sandbox.node_marker.exists();
        let rust_asked_gcloud: bool = sandbox.gcloud_log.exists();
        if scenario.expect_handover {
            assert!(
                rust_started_node,
                "mvm must hand the {} case over to Node",
                scenario.name
            );
        } else {
            assert!(
                !rust_started_node,
                "mvm must answer the {} case without starting Node",
                scenario.name
            );
            assert!(
                !rust_asked_gcloud,
                "mvm must ask gcloud nothing for the {} case",
                scenario.name
            );
        }
        clear_marker(&sandbox);
        let ts_output: Output = run_sizes_program(
            node.as_path(),
            &[cli_text.as_str()],
            scenario.args,
            false,
            scenario.zones_env,
            scenario.expect_handover,
            &sandbox,
        );
        let rust_stdout: String =
            String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
        let rust_stderr: String =
            String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
        let ts_stdout: String = String::from_utf8_lossy(ts_output.stdout.as_slice()).into_owned();
        let ts_stderr: String = String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned();
        assert_eq!(
            (
                rust_output.status.code(),
                rust_stdout.as_str(),
                rust_stderr.as_str()
            ),
            (
                ts_output.status.code(),
                ts_stdout.as_str(),
                ts_stderr.as_str()
            ),
            "the two programs must answer the {} case alike",
            scenario.name
        );
    }
}
