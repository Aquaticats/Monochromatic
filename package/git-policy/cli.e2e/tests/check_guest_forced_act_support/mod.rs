//! Fixture loading,
//! disposable setup and normalization for forced-act tests.
//!
//! What:
//!  Reads the committed reference fixtures,
//!  materializes one disposable case
//!  folder with native stand-in links and compares normalized results.
//! Why:
//!  The captured TypeScript cases and the Rust driver run on the same inputs
//!  with a fixed PATH and one disposable folder per case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = JSON.parse(readFileSync('fixtures/guest-forced-act/...'));
//! ```

use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;

/// Read one committed fixture file as JSON.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/guest-forced-act")
        .join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("the fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("the fixture is JSON");
}

/// Read the committed arm-script cases.
pub fn arm_script_cases() -> Vec<Value> {
    let document: Value = read_fixture("arm-scripts.cases.json");
    return document["cases"]
        .as_array()
        .expect("arm-script cases are an array")
        .clone();
}

/// Read the committed libtest artifact cases.
pub fn artifact_cases() -> Vec<Value> {
    let document: Value = read_fixture("libtest-artifact.cases.json");
    return document["cases"]
        .as_array()
        .expect("artifact cases are an array")
        .clone();
}

/// Read the committed driver CLI cases.
pub fn cli_cases() -> Vec<Value> {
    let document: Value = read_fixture("driver-cli.cases.json");
    return document["cases"]
        .as_array()
        .expect("CLI cases are an array")
        .clone();
}

/// Make one disposable case folder under the package target tmp folder.
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base.as_path()).expect("the test scratch root is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("the disposable case folder is made");
}

/// Replace the disposable case path and recipe path with fixture placeholders.
pub fn normalize_text(
    text: &str,
    case_dir: &Path,
) -> String {
    let case_text: String = case_dir.to_string_lossy().into_owned();
    let recipe_text: String = guest_recipe_path().to_string_lossy().into_owned();
    return text
        .replace(case_text.as_str(), "<case>")
        .replace(recipe_text.as_str(), "<recipe-driver>");
}

/// Normalize every string inside one JSON value.
pub fn normalize_value(
    value: &Value,
    case_dir: &Path,
) -> Value {
    match value {
        Value::String(text) => {
            return Value::String(normalize_text(text.as_str(), case_dir));
        }
        Value::Array(items) => {
            let mut mapped: Vec<Value> = Vec::new();
            for item in items {
                mapped.push(normalize_value(item, case_dir));
            }
            return Value::Array(mapped);
        }
        Value::Object(object) => {
            let mut mapped: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in object {
                mapped.insert(
                    normalize_text(key.as_str(), case_dir),
                    normalize_value(item, case_dir),
                );
            }
            return Value::Object(mapped);
        }
        other => return other.clone(),
    }
}

/// List every file under one log folder,
/// skipping the snapshot folder.
pub fn list_log_files(
    log_dir: &Path,
    base: &Path,
    case_dir: &Path,
    result: &mut BTreeMap<String, String>,
) {
    let entries = match fs::read_dir(log_dir) {
        Ok(found) => found,
        Err(_) => return,
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for name in names {
        let full: PathBuf = log_dir.join(name.as_str());
        let relative: String = full
            .strip_prefix(base)
            .map(|path| return path.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| return name.clone());
        if relative == "snapshot" || relative.starts_with("snapshot/") {
            continue;
        }
        let metadata = match fs::metadata(full.as_path()) {
            Ok(found) => found,
            Err(_) => continue,
        };
        if metadata.is_dir() {
            list_log_files(full.as_path(), base, case_dir, result);
        } else if metadata.is_file() {
            let bytes: Vec<u8> = fs::read(full.as_path()).unwrap_or_default();
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            result.insert(relative, normalize_text(text.as_str(), case_dir));
        }
    }
}

/// Create the five stand-in links inside a case folder's bin directory.
pub fn make_standin_links(case_dir: &Path) -> PathBuf {
    let bin: PathBuf = case_dir.join("bin");
    fs::create_dir_all(bin.as_path()).expect("the stand-in folder is made");
    let helper: &str = env!("CARGO_BIN_EXE_check_guest_forced_act_stand_in");
    for name in ["mvm", "podman", "tar", "node", "cp"] {
        let link: PathBuf = bin.join(name);
        symlink(helper, link.as_path()).expect("the stand-in link is made");
    }
    return bin;
}

/// Run the forced-act CLI for one captured case.
pub fn run_cli_case(case: &Value) -> (Output, tempfile::TempDir) {
    let name: &str = case["name"].as_str().expect("the case has a name");
    let scratch: tempfile::TempDir = fresh_case("forced-act-cli-");
    let case_dir: &Path = scratch.path();
    // Materialize files that must exist before the driver starts.
    if let Some(pre_files) = case["preFiles"].as_object() {
        for (relative, content) in pre_files {
            let path: PathBuf = case_dir.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("the pre-file folder is made");
            }
            fs::write(
                path.as_path(),
                content.as_str().expect("the pre-file is text"),
            )
            .expect("the pre-file is written");
        }
    }
    let bin: PathBuf = make_standin_links(case_dir);
    let home: PathBuf = case_dir.join("home");
    let temporary: PathBuf = case_dir.join("tmp");
    fs::create_dir_all(home.as_path()).expect("the home folder is made");
    fs::create_dir_all(temporary.as_path()).expect("the tmp folder is made");
    let config_text: String =
        serde_json::to_string(&case["config"]).expect("the config serializes");
    fs::write(case_dir.join("config.json"), config_text.as_bytes())
        .expect("the config is written");
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_forced_act"));
    command.env_clear();
    command.env("PATH", bin.as_os_str());
    command.env("HOME", home.as_os_str());
    command.env("TMPDIR", temporary.as_os_str());
    command.env("CAPTURE_CASE_DIR", case_dir.as_os_str());
    command.env("CONTAINER_LIMIT_DISK_WEIGHT", "off");
    command.env("MVM_BACKEND", "libvirt");
    if let Some(environment) = case["env"].as_object() {
        for (key, value) in environment {
            if value.is_null() {
                command.env_remove(key.as_str());
            } else if let Some(text) = value.as_str() {
                let replaced: String = text.replace(
                    "<case>",
                    case_dir.to_string_lossy().as_ref(),
                );
                command.env(key.as_str(), replaced);
            }
        }
    }
    let argv = case["argv"].as_array().expect("the case has argv");
    for word in argv {
        let text: &str = word.as_str().expect("an argv word is text");
        let replaced: String = text.replace(
            "<case>",
            case_dir.to_string_lossy().as_ref(),
        );
        command.arg(replaced);
    }
    command.current_dir(case_dir);
    let output: Output = command.output().expect("the driver starts");
    let _ = name;
    return (output, scratch);
}

/// Read the calls the stand-ins recorded for one case.
pub fn recorded_calls(case_dir: &Path) -> Vec<Value> {
    let path: PathBuf = case_dir.join("calls.jsonl");
    let text: String = match fs::read_to_string(path.as_path()) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("the call record is JSON");
        calls.push(normalize_value(&parsed, case_dir));
    }
    return calls;
}
