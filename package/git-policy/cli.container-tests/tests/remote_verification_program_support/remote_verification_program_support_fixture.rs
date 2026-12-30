//! Fixture repository,
//! scratch folder,
//! corpus loading and normalization helpers for the remote verification program reference tests.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::container_image_gate_limits::{
    GATE_SUITE_MEMORY,
    gate_suite_memory_for_test_threads,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::remote_verdict_program_bounds::rented_machine_processor_count;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::CPU_PERIOD_MICROSECONDS;
use serde_json::Value;
use tempfile::TempDir;

/// The processor count the captured TypeScript build cases were recorded at.
const CAPTURED_BUILD_CASE_CPUS: u32 = 4;

/// What:
///     `expected_calls_with_this_machines_build_bounds` rewrites the captured podman build bounds to this machine's processor count.
/// Why:
///     The captured build cases were recorded at four processors,
///     while the rented gate's image builds now take the machine's own count,
///     including the suite memory bound the derived base build shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedCallsWithThisMachinesBuildBounds(calls, captured, current) {
///   return calls.map((call) => ({ ...call, args: call.args.map((arg) => captured.get(arg) ?? arg) }));
/// }
/// ```
pub fn expected_calls_with_this_machines_build_bounds(expected_calls: &Value) -> Value {
    let processors: u32 = rented_machine_processor_count();
    let captured_quota: String = format!(
        "--cpu-quota={}",
        u64::from(CAPTURED_BUILD_CASE_CPUS) * CPU_PERIOD_MICROSECONDS
    );
    let current_quota: String = format!(
        "--cpu-quota={}",
        u64::from(processors) * CPU_PERIOD_MICROSECONDS
    );
    let captured_memory: String = format!("--memory={GATE_SUITE_MEMORY}");
    let current_memory: String = format!(
        "--memory={}",
        gate_suite_memory_for_test_threads(f64::from(processors))
    );
    let mut rewritten: Value = expected_calls.clone();
    if let Value::Array(call_records) = &mut rewritten {
        for record in call_records.iter_mut() {
            if let Value::Object(fields) = record
                && let Some(Value::Array(args)) = fields.get_mut("args")
            {
                for argument in args.iter_mut() {
                    let replacement: Option<String> = {
                        if let Value::String(text) = argument {
                            if text == &captured_quota {
                                Some(current_quota.clone())
                            } else if text == &captured_memory {
                                Some(current_memory.clone())
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(new_text) = replacement {
                        *argument = Value::String(new_text);
                    }
                }
            }
        }
    }
    return rewritten;
}

/// Root folder of the committed remote verification program fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/remote-verification-program");
}

/// Folder holding the immutable fixture inputs.
pub fn fixture_inputs() -> PathBuf {
    return fixture_root().join("inputs");
}

/// Read and parse the committed reference corpus.
pub fn load_corpus() -> Value {
    let path: PathBuf = fixture_root().join("cases.json");
    // Only the source file a refusal points at is translated.
    // The recorded text stays as the TypeScript printed it.
    let text: String = fs::read_to_string(path)
        .expect("corpus is readable")
        .replace(
            "bin/native-gate-syscall-profile.ts",
            "package/git-policy/cli.container-tests/src/gate_profile_syscall_profile.rs",
        );
    return serde_json::from_str(text.as_str()).expect("corpus is JSON");
}

/// Make one disposable folder under the crate target folder.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/remote-verification-program-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base is made");
    let safe: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe.as_str())
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}

/// Copy one file,
/// making its destination parent folder.
pub fn copy_file(
    from: &Path,
    to: &Path,
) {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).expect("destination parent is made");
    }
    fs::copy(from, to).expect("fixture file is copied");
}

/// Materialize the minimal repository tree the Rust layer functions read.
pub fn prepare_fixture_repository(root: &Path) {
    let inputs: PathBuf = fixture_inputs();
    copy_file(
        &inputs.join("browserslist-data.lock.json"),
        &root.join("browserslist-data.lock.json"),
    );
    copy_file(
        &inputs.join("chromapm.lock.json"),
        &root.join("chromapm.lock.json"),
    );
    copy_file(&inputs.join("clippy.toml"), &root.join("clippy.toml"));
    copy_file(
        &inputs.join("monochromatic-git-policy-cli.config.jsonc"),
        &root.join("monochromatic-git-policy-cli.config.jsonc"),
    );
    copy_file(
        &inputs.join("cli-git-source-layout-groups.json"),
        &root.join("doc/planning/cli-git-source-layout-groups.json"),
    );
    let cli: PathBuf = root.join("package/git-policy/cli");
    copy_file(
        &inputs.join("native-test-base.Containerfile"),
        &cli.join("native-test-base.Containerfile"),
    );
    copy_file(
        &inputs.join("browserslist-data-download.py"),
        &cli.join("native-test-base/browserslist-data-download.py"),
    );
    let sample_manifest: PathBuf = inputs.join("sample-crate/Cargo.toml.fixture");
    let sample_lock: PathBuf = inputs.join("sample-crate/Cargo.lock.fixture");
    let sample_lib: PathBuf = inputs.join("sample-crate/src/lib.rs.fixture");
    for crate_entries in CRATE_ENTRIES {
        let crate_dir: PathBuf = root.join("package").join(crate_entries.crate_folder);
        fs::create_dir_all(crate_dir.as_path()).expect("crate folder is made");
        for name in crate_entries.names {
            let entry: PathBuf = crate_dir.join(name);
            if *name == "Cargo.toml" {
                copy_file(&sample_manifest, &entry);
                if crate_entries.crate_folder == "git-policy/cli" {
                    name_the_recorded_crates_in(&entry);
                }
            } else if *name == "Cargo.lock" {
                copy_file(&sample_lock, &entry);
            } else if *name == "README.md"
                || *name == "SPEC.md"
                || *name == "clippy.toml"
                || *name == "build.rs"
            {
                fs::write(entry.as_path(), "fixture\n").expect("marker file is written");
            } else {
                fs::create_dir_all(entry.as_path()).expect("entry folder is made");
                if *name == "src" {
                    copy_file(&sample_lib, &entry.join("lib.rs"));
                } else {
                    fs::write(entry.join(".keep"), "").expect("placeholder is written");
                }
            }
        }
    }
}

/// Add every recorded crate to the wrapper's made-up manifest as a path dependency,
/// which is what the gate reads its crates from.
fn name_the_recorded_crates_in(manifest: &Path) {
    let mut text: String = fs::read_to_string(manifest).expect("sample manifest reads");
    text.push_str("\n[target.'cfg(unix)'.dependencies]\n");
    for (index, row) in CRATE_ENTRIES.iter().enumerate().skip(1) {
        text.push_str(&format!(
            "recorded-{index} = {{ path = \"../../{}\" }}\n",
            row.crate_folder
        ));
    }
    fs::write(manifest, text).expect("sample manifest is written");
}

/// Copy one fixture input into a case folder under the name the case reads.
pub fn copy_input(
    input_name: &str,
    destination: &Path,
) {
    copy_file(&fixture_inputs().join(input_name), destination);
}

/// Build one JSON object from named entries.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    for (key, value) in entries {
        object.insert(key.to_string(), value);
    }
    return Value::Object(object);
}

/// Replace disposable path strings,
/// stage timing,
/// JSON parser details and derived build contexts.
pub fn normalize_string(
    text: &str,
    roots: &[(PathBuf, &str)],
) -> String {
    let mut out: String = text.to_string();
    for (path, token) in roots {
        let path_text: String = path.to_string_lossy().into_owned();
        out = out.replace(path_text.as_str(), token);
    }
    out = normalize_stage_times(out.as_str());
    out = normalize_json_details(out.as_str());
    return out;
}

/// Replace each stage line's elapsed seconds with the `<seconds>` wildcard.
fn normalize_stage_times(text: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if line.starts_with("stage ")
            && let Some(colon) = line.find(": ")
            && let after_colon = colon + 2
            && let Some(status_at) = line[after_colon..].find(" s, status ")
        {
            let suffix_start: usize = after_colon + status_at;
            let mut rebuilt: String = String::new();
            rebuilt.push_str(&line[..after_colon]);
            rebuilt.push_str("<seconds>");
            rebuilt.push_str(&line[suffix_start..]);
            lines.push(rebuilt);
            continue;
        }
        lines.push(line.to_string());
    }
    return lines.join("\n");
}

/// Replace parser messages after the fixed refusal prefixes with `<json-error>`.
fn normalize_json_details(text: &str) -> String {
    let marker = "not JSON this gate can read: ";
    if let Some(at) = text.find(marker) {
        let cut: usize = at + marker.len();
        return format!("{}<json-error>", &text[..cut]);
    }
    let report_marker = "cannot read: not json (";
    if let Some(at) = text.find(report_marker) {
        let open_end: usize = at + report_marker.len();
        if let Some(close_at) = text[open_end..].find(')') {
            let close: usize = open_end + close_at;
            return format!("{}<json-error>{}", &text[..open_end], &text[close..]);
        }
    }
    return text.to_string();
}

/// Normalize one argument array,
/// replacing a derived base build context with its wildcard.
pub fn normalize_argument(
    argument: &str,
    roots: &[(PathBuf, &str)],
) -> String {
    for marker in ["base-context-", "monochromatic-git-policy-cli-base-"] {
        if let Some(position) = argument.find(marker) {
            let suffix_start: usize = position + marker.len();
            let suffix_length: usize = argument[suffix_start..]
                .bytes()
                .take_while(|byte| return byte.is_ascii_alphanumeric())
                .count();
            let suffix_end: usize = suffix_start + suffix_length;
            return format!("<base-context>{}", &argument[suffix_end..]);
        }
    }
    if argument.contains("remote-prepare-gate-base-context") {
        return String::from("<base-context>");
    }
    return normalize_string(argument, roots);
}

/// Normalize a JSON value recursively.
pub fn normalize_value(
    value: &Value,
    roots: &[(PathBuf, &str)],
) -> Value {
    if let Some(text) = value.as_str() {
        return Value::String(normalize_string(text, roots));
    }
    if let Some(items) = value.as_array() {
        let mut output: Vec<Value> = Vec::new();
        for item in items {
            output.push(normalize_value(item, roots));
        }
        return Value::Array(output);
    }
    if let Some(object) = value.as_object() {
        let mut output: serde_json::Map<String, Value> = serde_json::Map::new();
        for (key, item) in object {
            output.insert(key.clone(), normalize_value(item, roots));
        }
        return Value::Object(output);
    }
    return value.clone();
}

/// Read a JSONL call log into a normalized value array,
/// sorting concurrent metadata calls when asked.
pub fn normalized_calls(
    calls_path: &Path,
    roots: &[(PathBuf, &str)],
    sort_metadata: bool,
) -> Value {
    let text: String = fs::read_to_string(calls_path).expect("call log is readable");
    let mut calls: Vec<Value> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let mut call: Value = serde_json::from_str(line).expect("call line is JSON");
        if let Some(object) = call.as_object_mut() {
            if let Some(Value::Array(args)) = object.get("args").cloned() {
                let mut normalized_args: Vec<Value> = Vec::new();
                for argument in &args {
                    normalized_args.push(Value::String(normalize_argument(
                        argument.as_str().unwrap_or_default(),
                        roots,
                    )));
                }
                object.insert(String::from("args"), Value::Array(normalized_args));
            }
            if let Some(Value::String(program)) = object.get("program").cloned() {
                object.insert(
                    String::from("program"),
                    Value::String(normalize_string(program.as_str(), roots)),
                );
            }
            if let Some(Value::String(cwd)) = object.get("cwd").cloned() {
                object.insert(
                    String::from("cwd"),
                    Value::String(normalize_string(cwd.as_str(), roots)),
                );
            }
        }
        calls.push(call);
    }
    if sort_metadata {
        sort_metadata_calls(calls.as_mut_slice());
    }
    return Value::Array(calls);
}

/// Sort only the cargo metadata calls by their manifest path,
/// keeping other call positions.
fn sort_metadata_calls(calls: &mut [Value]) {
    let mut metadata_indices: Vec<usize> = Vec::new();
    let mut metadata: Vec<Value> = Vec::new();
    for (index, call) in calls.iter().enumerate() {
        let program: &str = call["program"].as_str().unwrap_or_default();
        let first: &str = call["args"][0].as_str().unwrap_or_default();
        if program == "cargo" && first == "metadata" {
            metadata_indices.push(index);
            metadata.push(call.clone());
        }
    }
    metadata.sort_by(|left, right| {
        let left_path: String = manifest_path_of(left);
        let right_path: String = manifest_path_of(right);
        return left_path.cmp(&right_path);
    });
    for (position, index) in metadata_indices.iter().enumerate() {
        if let Some(found) = metadata.get(position) {
            calls[*index] = found.clone();
        }
    }
}

/// Read the `--manifest-path` value of one recorded call.
fn manifest_path_of(call: &Value) -> String {
    let Some(args) = call["args"].as_array() else {
        return String::new();
    };
    for (index, argument) in args.iter().enumerate() {
        if argument.as_str() == Some("--manifest-path")
            && let Some(value) = args.get(index + 1)
        {
            return value.as_str().unwrap_or_default().to_string();
        }
    }
    return String::new();
}
