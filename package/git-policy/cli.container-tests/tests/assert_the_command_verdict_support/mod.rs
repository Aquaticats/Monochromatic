//! What:
//!  Shared readers,
//!  disposable scratch folders and inert process starters for the controls of
//!  `tests/assert_the_command_verdict.rs`.
//! Why:
//!  The controls compare captured TypeScript command output and prove gate checks and gate proof cases
//!  without starting a service,
//!  a container or a host program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // readFile(join(fixtureRoot, name), 'utf8'), mkdtemp(...), spawnSync(binary, args)
//! ```

/// Import reading and writing fixture and scratch files.
use std::fs;
/// Import `Future` for the delayed check layer.
use std::future::Future;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import `Pin` and `Box` for the boxed futures the gate checks trait requires.
use std::pin::Pin;
/// Import the command builder for the gate verdict binary.
use std::process::Command;
/// Import the child process output type.
use std::process::Output;
/// Import `Duration` for the delayed rejection wait.
use std::time::Duration;

/// Import JSON values for fixture documents and command inputs.
use serde_json::{
    Map,
    Value,
};
/// Import temporary directories that clean themselves up.
use tempfile::TempDir;

/// Import the pair-runner types the delayed rejection layer implements.
use git_policy_cli_container_tests::gate_checks_pair::{
    CaughtCheckValue,
    CommandOutcome,
    GateCheckRunLayers,
};
/// Import the gate proof record builder for evidence fixture files.
use git_policy_cli_container_tests::gate_proof::gate_passed_record;

/// Absolute path of the fixtures this suite reads.
pub(crate) fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assert-the-command-verdict");
}

/// Read one JSON fixture document from this suite's fixture folder.
pub(crate) fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_root().join(name);
    let text: String = fs::read_to_string(path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Make one disposable scratch directory under Cargo's test scratch folder.
pub(crate) fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("assert-the-command-verdict");
    fs::create_dir_all(base.as_path()).expect("scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("scratch directory is made");
}

/// Write the text files of a JSON fixture map below one root.
pub(crate) fn materialize_files(
    root: &Path,
    files: &Value,
) {
    let entries: &Map<String, Value> = match files.as_object() {
        Some(object) => object,
        None => panic!("fixture files must be a JSON object"),
    };
    for (relative, text_value) in entries {
        let text: &str = text_value.as_str().expect("fixture file text is a string");
        write_file(root.join(relative).as_path(), text);
    }
}

/// Write one text file,
/// creating its parent folders.
pub(crate) fn write_file(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent folder exists");
    }
    fs::write(path, text).expect("fixture file is written");
}

/// Build the absolute path of one materialized file.
pub(crate) fn absolute_path(
    root: &Path,
    relative: &str,
) -> String {
    return root.join(relative).to_string_lossy().into_owned();
}

/// Replace one scratch root path with the documented `<root>` placeholder.
pub(crate) fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// Build a gate manifest JSON value carrying an image ID and container limits.
pub(crate) fn manifest_with_limits(
    image: &str,
    limits: &[String],
) -> Value {
    let mut map: Map<String, Value> = Map::new();
    map.insert(String::from("image"), Value::String(image.to_string()));
    let limit_values: Vec<Value> = limits
        .iter()
        .map(|argument| return Value::String(argument.clone()))
        .collect();
    map.insert(String::from("limits"), Value::Array(limit_values));
    return Value::Object(map);
}

/// Write one passing gate evidence directory with a manifest and passed record.
pub(crate) fn write_gate_evidence(
    evidence_root: &Path,
    directory_name: &str,
    image: &str,
    limits: &[String],
) {
    let directory: PathBuf = evidence_root.join(directory_name);
    fs::create_dir_all(directory.as_path()).expect("gate evidence directory is made");
    let manifest: Value = manifest_with_limits(image, limits);
    write_file(
        directory.join("manifest.json").as_path(),
        serde_json::to_string(&manifest)
            .expect("manifest serializes")
            .as_str(),
    );
    let passed = gate_passed_record(image);
    write_file(
        directory.join("passed.json").as_path(),
        serde_json::to_string(&passed)
            .expect("passed record serializes")
            .as_str(),
    );
}

/// Run the gate verdict binary with a sealed,
/// empty search path and its own fixture folders.
pub(crate) fn run_verdict_cli(
    root: &Path,
    arguments: &[String],
) -> Output {
    let inert_bin: PathBuf = root.join("inert-bin");
    let runtime_directory: PathBuf = root.join("runtime");
    fs::create_dir_all(inert_bin.as_path()).expect("inert bin directory is made");
    fs::create_dir_all(runtime_directory.as_path()).expect("runtime directory is made");
    return Command::new(env!("CARGO_BIN_EXE_gate_verdict"))
        .args(arguments)
        .current_dir(root)
        .env_clear()
        .env("PATH", inert_bin)
        .env("HOME", root)
        .env("XDG_RUNTIME_DIR", runtime_directory)
        .output()
        .expect("gate verdict binary starts");
}

/// Replace `@LOG@` in a fixture argument list with the materialized log path.
pub(crate) fn expand_log_argument(
    arguments: &Value,
    log_path: &str,
) -> Vec<String> {
    let entries: &Vec<Value> = arguments.as_array().expect("args is a JSON array");
    let mut expanded: Vec<String> = Vec::new();
    for entry in entries {
        let argument: &str = entry.as_str().expect("argument is a string");
        if argument == "@LOG@" {
            expanded.push(log_path.to_string());
        } else {
            expanded.push(argument.to_string());
        }
    }
    return expanded;
}

/// Scripted gate checks whose Clippy layer rejects only after the check deadline.
pub(crate) struct DelayedRejectionLayers {
    /// Milliseconds the Clippy layer waits before it rejects.
    pub reject_after_milliseconds: u64,
    /// The message the Clippy layer throws.
    pub message: String,
}

/// The pair runner calls these two layers together.
impl GateCheckRunLayers for DelayedRejectionLayers {
    /// Answer the test run immediately so only the delayed Clippy rejection is exercised.
    fn test_run<'a>(
        &'a self,
        _deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'a>> {
        return Box::pin(async move {
            return Ok(());
        });
    }

    /// Wait past the deadline and then reject with the check's own message.
    fn clippy_run<'a>(
        &'a self,
        _deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<CommandOutcome, CaughtCheckValue>> + 'a>> {
        let delay: Duration = Duration::from_millis(self.reject_after_milliseconds);
        let message: String = self.message.clone();
        return Box::pin(async move {
            tokio::time::sleep(delay).await;
            return Err(CaughtCheckValue::error(message));
        });
    }
}
