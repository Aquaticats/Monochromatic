//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam sizes`,
//!     over the same made-up kept Beam price list,
//!     comparing both programs' streams byte for byte.
//! Why:
//!     The Rust program answers the listing from the kept file without starting Node,
//!     and hands the whole call over when that file is missing or older than today's program accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-sizes.test.ts: run both programs with one HOME holding a fresh or old kept price list.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in scripts and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that build the sandbox and its kept file.
use std::fs;
/// Import `PermissionsExt` to make the stand-in script executable.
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
/// Import the wall clock for the kept file's moment.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the timestamp type that formats the kept file's moment.
use jiff::Timestamp;
/// Import the JSON value type that writes the made-up kept file.
use serde_json::Value;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Calendar day the stand-in price list carries as its read date,
/// copied from `FIXTURE_PRICE_READ_ON` in `package/mvm/cli/src/backend/price-lists/fixture.price-lists.ts`.
const PRICE_READ_ON: &str = "2026-12-19";

/// Stand-in source field of the kept copy.
const PRICE_SOURCE: &str = "https://example.test/pricing.md";

/// Milliseconds in one second.
const ONE_SECOND_MS: i64 = 1_000;

/// Milliseconds in one day.
const DAY_MS: i64 = 86_400_000;

/// An age comfortably inside the kept file's one-day limit.
const FRESH_AGE_MS: i64 = 3_600_000;

/// An age one second past the kept file's one-day limit.
const ONE_SECOND_TOO_OLD_MS: i64 = DAY_MS + ONE_SECOND_MS;

/// An age older than the kept file's one-day limit.
const OLD_AGE_MS: i64 = 2 * DAY_MS;

/// One scenario both programs must answer alike.
struct Scenario {
    /// The case's name in failure messages.
    name: &'static str,
    /// Arguments to the `sizes` command after `--backend beam sizes`.
    args: &'static [&'static str],
    /// Age of the kept price list,
    /// or none to leave it absent.
    price_age_ms: Option<i64>,
    /// Whether the Rust program must hand the call over to Node.
    expect_handover: bool,
}

/// The scenarios both programs answer.
const SCENARIOS: [Scenario; 16] = [
    Scenario {
        name: "default floors",
        args: &[],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "vcpus only",
        args: &["--vcpus", "2"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "memory only",
        args: &["--memory", "4"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "vcpus and memory floors",
        args: &["--vcpus", "8", "--memory", "16"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "large machine",
        args: &["--vcpus", "16", "--memory", "32"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "spot rental",
        args: &["--rental", "spot"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "on-demand rental",
        args: &["--rental", "on-demand"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "no-spot rental",
        args: &["--no-spot"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "image ignored by Beam sizes",
        args: &["--image", "ubuntu-2604-lts-arm64"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "need ignored by Beam sizes",
        args: &["--needs-vm", "kvm"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "named server type refused",
        args: &["--server-type", "b3-8"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "location refused",
        args: &["--location", "bhs5"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "disk size refused",
        args: &["--disk-gib", "100"],
        price_age_ms: Some(FRESH_AGE_MS),
        expect_handover: false,
    },
    Scenario {
        name: "price list one second too old",
        args: &[],
        price_age_ms: Some(ONE_SECOND_TOO_OLD_MS),
        expect_handover: true,
    },
    Scenario {
        name: "old price list",
        args: &[],
        price_age_ms: Some(OLD_AGE_MS),
        expect_handover: true,
    },
    Scenario {
        name: "missing price list",
        args: &[],
        price_age_ms: None,
        expect_handover: true,
    },
];

/// One case's disposable folder and the stand-in programs on its `PATH`.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    bin: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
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

/// Build a sandbox holding a trap `node`.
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
    let node_args: PathBuf = root.path().join("node-args");
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf 'node-started\\n'\nexit 23\n",
            node_marker.display(),
            node_args.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    return Sandbox {
        _root: root,
        home,
        bin,
        node_marker,
        node_args,
    };
}

/// Write the stand-in dated price list at one age before now.
fn write_price_list(
    home: &Path,
    age_ms: i64,
) {
    // What: the folder the kept dated copies stand in.
    // Why:  both programs read `beam.json` under it.
    let dir: PathBuf = home.join(".cache").join("mvm").join("price-lists");
    fs::create_dir_all(dir.as_path()).expect("the price list folder must be creatable");
    // What: the map holding each tier's rates.
    // Why:  the file's `entries` field is keyed by the three published tiers.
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
    file_map.insert("source".to_owned(), Value::String(PRICE_SOURCE.to_owned()));
    file_map.insert("readOn".to_owned(), Value::String(PRICE_READ_ON.to_owned()));
    file_map.insert("savedAt".to_owned(), Value::String(iso_ago(age_ms)));
    file_map.insert("entries".to_owned(), Value::Object(entries));
    let file = Value::Object(file_map);
    fs::write(dir.join("beam.json").as_path(), file.to_string())
        .expect("the price list file must be writable");
}

/// Run one program with the case's environment.
fn run_program(
    program: &Path,
    pre_words: &[&str],
    scenario: &Scenario,
    sandbox: &Sandbox,
) -> Output {
    let mut command = Command::new(program);
    command.args(pre_words);
    command.args(["--backend", "beam", "sizes"]);
    command.args(scenario.args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    return file_sink_off::with_file_sink_off(command)
        .output()
        .expect("the program under test must start");
}

/// Remove the trap `node` markers between runs.
fn clear_marker(sandbox: &Sandbox) {
    if sandbox.node_marker.exists() {
        fs::remove_file(sandbox.node_marker.as_path()).expect("the old marker must be removable");
    }
    if sandbox.node_args.exists() {
        fs::remove_file(sandbox.node_args.as_path()).expect("the old args must be removable");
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
    let sandbox: Sandbox = make_sandbox("mvm-beam-no-spot-");
    write_price_list(sandbox.home.as_path(), FRESH_AGE_MS);
    let no_spot: Output = run_program(
        Path::new(BIN),
        &[],
        &Scenario {
            name: "no-spot rental",
            args: &["--no-spot"],
            price_age_ms: Some(FRESH_AGE_MS),
            expect_handover: false,
        },
        &sandbox,
    );
    let on_demand: Output = run_program(
        Path::new(BIN),
        &[],
        &Scenario {
            name: "on-demand rental",
            args: &["--rental", "on-demand"],
            price_age_ms: Some(FRESH_AGE_MS),
            expect_handover: false,
        },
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

/// Both programs print the same streams and status for every fresh-list case,
/// and the Rust one starts Node and asks Beam nothing only when a price list is fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers beam sizes word for word and hands over on a missing or old list', () => { ... });
/// ```
#[test]
fn both_programs_answer_beam_sizes_scenarios_byte_for_byte() {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    for scenario in SCENARIOS {
        let sandbox: Sandbox = make_sandbox("mvm-beam-sizes-");
        if let Some(age) = scenario.price_age_ms {
            write_price_list(sandbox.home.as_path(), age);
        }
        clear_marker(&sandbox);
        let rust_output: Output = run_program(Path::new(BIN), &[], &scenario, &sandbox);
        let rust_started_node: bool = sandbox.node_marker.exists();
        assert_eq!(
            rust_started_node,
            scenario.expect_handover,
            "mvm must {} the {} case",
            if scenario.expect_handover {
                "hand over"
            } else {
                "answer"
            },
            scenario.name
        );
        if scenario.expect_handover {
            let logged: String = fs::read_to_string(sandbox.node_args.as_path())
                .expect("the trap node must write its arguments");
            let logged_lines: Vec<&str> = logged.lines().collect();
            let mut expected: Vec<&str> = vec![cli_text.as_str(), "--backend", "beam", "sizes"];
            expected.extend_from_slice(scenario.args);
            assert_eq!(
                logged_lines, expected,
                "mvm must hand the {} case over unchanged",
                scenario.name
            );
            let rust_stdout: String =
                String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
            assert_eq!(
                (rust_output.status.code(), rust_stdout.as_str()),
                (Some(23), "node-started\n"),
                "mvm must pass the handed-over call's streams and status through for the {} case",
                scenario.name
            );
        } else {
            clear_marker(&sandbox);
            let ts_output: Output =
                run_program(node.as_path(), &[cli_text.as_str()], &scenario, &sandbox);
            let rust_stdout: String =
                String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
            let rust_stderr: String =
                String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
            let ts_stdout: String =
                String::from_utf8_lossy(ts_output.stdout.as_slice()).into_owned();
            let ts_stderr: String =
                String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned();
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
}
