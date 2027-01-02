//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program for `--backend gcloud sizes`,
//!     over one kept machine-types file holding `a3-highgpu-4g` with cards built in as its cheapest row,
//!     comparing both programs' streams byte for byte and checking that row is left out.
//! Why:
//!     Google Cloud's record says which machine types have graphics cards built into them,
//!     the price list counts processors and memory only,
//!     and both programs must leave such a type out unless a card is asked for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-machine-type-with-cards-built-in-is-left-out.test.ts: run both programs with one HOME.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in `node` script and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that build the sandbox and its kept files.
use std::fs;
/// Import `PermissionsExt` to make the trap `node` executable.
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

/// Made-up zone both programs list.
const ZONE: &str = "us-central1-a";

/// Region the made-up zone belongs to.
const REGION: &str = "us-central1";

/// The date the stand-in price list states as its read day.
const PRICE_READ_ON: &str = "2026-12-19";

/// The card type built into `a3-highgpu-4g`,
/// as the real record names it.
const H100: &str = "nvidia-h100-80gb";

/// The card type an N1 machine attaches when one is asked for.
const T4: &str = "nvidia-tesla-t4";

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
}

/// Build a sandbox holding a trap `node`.
fn make_sandbox() -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix("mvm-gcloud-card-type-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let node_marker: PathBuf = root.path().join("node-started");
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
    return Sandbox {
        _root: root,
        home,
        bin,
        node_marker,
    };
}

/// Build one kept machine-type record,
/// with the cards built into it.
fn kept_type(
    name: &str,
    vcpus: u32,
    memory_gib: u32,
    accelerators: &[&str],
) -> Value {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::String(name.to_owned()));
    // What: `Vec::with_capacity` leaves room for one JSON text value per built-in card name.
    // Why:  the kept record holds the list of accelerator type names.
    //
    // In TS you'd write (pseudocode):
    // const acceleratorsJson: string[] = [];
    let mut accelerators_json: Vec<Value> = Vec::with_capacity(accelerators.len());
    for accelerator in accelerators {
        accelerators_json.push(Value::String((*accelerator).to_owned()));
    }
    record.insert("accelerators".to_owned(), Value::Array(accelerators_json));
    record.insert("zone".to_owned(), Value::String(ZONE.to_owned()));
    record.insert("region".to_owned(), Value::String(REGION.to_owned()));
    record.insert("vcpus".to_owned(), Value::from(vcpus));
    record.insert("memoryGiB".to_owned(), Value::from(memory_gib));
    return Value::Object(record);
}

/// Build one normalized price rate record.
fn rate(
    family: &str,
    resource: &str,
    usage: &str,
    usd_per_hour: f64,
) -> Value {
    let mut entry = serde_json::Map::new();
    entry.insert("family".to_owned(), Value::String(family.to_owned()));
    entry.insert("region".to_owned(), Value::String(REGION.to_owned()));
    entry.insert("resource".to_owned(), Value::String(resource.to_owned()));
    entry.insert("usage".to_owned(), Value::String(usage.to_owned()));
    entry.insert("usdPerHour".to_owned(), Value::from(usd_per_hour));
    return Value::Object(entry);
}

/// The made-up price list's rate entries,
/// where `a3` is cheaper than `e2`.
fn price_entries() -> Vec<Value> {
    return vec![
        rate("a3", "CPU", "Preemptible", 1e-6),
        rate("a3", "RAM", "Preemptible", 1e-7),
        rate("a3", "CPU", "OnDemand", 2e-6),
        rate("a3", "RAM", "OnDemand", 2e-7),
        rate("e2", "CPU", "Preemptible", 0.01),
        rate("e2", "RAM", "Preemptible", 0.001),
        rate("e2", "CPU", "OnDemand", 0.04),
        rate("e2", "RAM", "OnDemand", 0.004),
        rate("n1", "CPU", "Preemptible", 0.02),
        rate("n1", "RAM", "Preemptible", 0.002),
        rate("n1", "CPU", "OnDemand", 0.05),
        rate("n1", "RAM", "OnDemand", 0.005),
        rate(T4, "GPU", "Preemptible", 0.2),
        rate(T4, "GPU", "OnDemand", 0.35),
    ];
}

/// Write the made-up kept machine-types file with `a3-highgpu-4g` cheapest.
fn write_kept_types(home: &Path) {
    let read_at: String = iso_ago(0);
    let types: Vec<Value> = vec![
        kept_type("a3-highgpu-4g", 104, 936, &[H100]),
        kept_type("e2-standard-4", 4, 8, &[]),
        kept_type("n1-standard-4", 4, 15, &[]),
    ];
    let mut zone = serde_json::Map::new();
    zone.insert("readAt".to_owned(), Value::String(read_at));
    zone.insert("types".to_owned(), Value::Array(types));
    let mut zones = serde_json::Map::new();
    zones.insert(ZONE.to_owned(), Value::Object(zone));
    let mut file_map = serde_json::Map::new();
    file_map.insert("zones".to_owned(), Value::Object(zones));
    let dir: PathBuf = home.join(".cache").join("mvm").join("gcloud-machine-types");
    fs::create_dir_all(dir.as_path()).expect("the kept types folder must be creatable");
    let path: PathBuf = dir.join(format!("{}.shape-2.json", project_digest()));
    fs::write(path.as_path(), Value::Object(file_map).to_string())
        .expect("the kept types file must be writable");
}

/// Write the made-up dated price list.
fn write_price_list(home: &Path) {
    let dir: PathBuf = home.join(".cache").join("mvm").join("price-lists");
    fs::create_dir_all(dir.as_path()).expect("the price list folder must be creatable");
    let mut file_map = serde_json::Map::new();
    file_map.insert("version".to_owned(), Value::from(1));
    file_map.insert(
        "source".to_owned(),
        Value::String("https://example.test/skus".to_owned()),
    );
    file_map.insert("readOn".to_owned(), Value::String(PRICE_READ_ON.to_owned()));
    file_map.insert("savedAt".to_owned(), Value::String(iso_ago(0)));
    file_map.insert("entries".to_owned(), Value::Array(price_entries()));
    fs::write(
        dir.join("gcloud-compute.json").as_path(),
        Value::Object(file_map).to_string(),
    )
    .expect("the price list file must be writable");
}

/// Run one program with the case's arguments and environment.
fn run_sizes_program(
    program: &Path,
    pre_words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
) -> Output {
    let mut command = Command::new(program);
    command.args(pre_words);
    command.args(["--backend", "gcloud", "sizes"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_GCLOUD_PROJECT", PROJECT);
    command.env("MVM_GCLOUD_ZONES", ZONE);
    return file_sink_off::with_file_sink_off(command)
        .output()
        .expect("the program under test must start");
}

/// Remove the trap `node` marker between runs.
fn clear_marker(sandbox: &Sandbox) {
    if sandbox.node_marker.exists() {
        fs::remove_file(sandbox.node_marker.as_path()).expect("the old marker must be removable");
    }
}

/// Both programs leave out the type with cards built in,
/// answer alike,
/// and keep the N1 with its T4 when a card is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves out a machine type with cards built in unless a card is asked for', () => { ... });
/// ```
#[test]
fn both_programs_leave_out_the_a3_type_with_built_in_cards() {
    let sandbox: Sandbox = make_sandbox();
    write_kept_types(sandbox.home.as_path());
    write_price_list(sandbox.home.as_path());
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    for args in [&[][..], &["--needs-vm", "graphics-card"][..]] {
        clear_marker(&sandbox);
        let rust_output: Output = run_sizes_program(Path::new(BIN), &[], args, &sandbox);
        assert!(
            !sandbox.node_marker.exists(),
            "mvm must answer the {args:?} case without starting Node"
        );
        let ts_output: Output =
            run_sizes_program(node.as_path(), &[cli_text.as_str()], args, &sandbox);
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
            "the two programs must answer the {args:?} case alike"
        );
        assert!(
            !rust_stdout.contains("a3-highgpu-4g"),
            "the type with cards built in must be left out for {args:?}: {rust_stdout}"
        );
    }
    let default_output: Output = run_sizes_program(Path::new(BIN), &[], &[], &sandbox);
    let default_stdout: String =
        String::from_utf8_lossy(default_output.stdout.as_slice()).into_owned();
    assert!(
        default_stdout.contains("* e2-standard-4 in us-central1"),
        "the cheapest row must be e2-standard-4: {default_stdout}"
    );
    let card_output: Output = run_sizes_program(
        Path::new(BIN),
        &[],
        &["--needs-vm", "graphics-card"],
        &sandbox,
    );
    let card_stdout: String = String::from_utf8_lossy(card_output.stdout.as_slice()).into_owned();
    assert!(
        card_stdout.contains("n1-standard-4 in us-central1"),
        "a card need must keep the N1 row: {card_stdout}"
    );
    assert!(
        card_stdout.contains(T4),
        "a card need must name the attached T4 card: {card_stdout}"
    );
}
