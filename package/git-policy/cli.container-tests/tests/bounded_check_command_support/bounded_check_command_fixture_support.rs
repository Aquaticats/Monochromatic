//! Shared fixture loading,
//! disposable scratch folders and native stand-ins
//! for the bounded check command corpus tests.

/// Import environment map type.
use std::collections::BTreeMap;
/// Import filesystem operations for fixture trees.
use std::fs;
/// Import Unix permissions for executable stand-ins.
use std::os::unix::fs::PermissionsExt;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import child process running.
use std::process::Command;

/// Import JSON values.
use serde_json::Value;
/// Import disposable directory type.
use tempfile::TempDir;

/// The crate manifest folder.
pub fn manifest_directory() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// The committed bounded check command fixture folder.
pub fn fixture_directory() -> PathBuf {
    return manifest_directory().join("fixtures/bounded-check-command");
}

/// Read one fixture JSON file.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_directory().join(name);
    let text: String = fs::read_to_string(path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Create one disposable scratch folder under `${HOME}/temp/agent`.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let home: PathBuf = match std::env::var_os("HOME") {
        Some(value) => PathBuf::from(value),
        None => panic!("HOME names the account home for fixture scratch"),
    };
    let parent: PathBuf = home.join("temp").join("agent");
    fs::create_dir_all(parent.as_path()).expect("scratch parent exists");
    let mut bits = fs::metadata(parent.as_path())
        .expect("scratch metadata reads")
        .permissions();
    bits.set_mode(0o700);
    fs::set_permissions(parent.as_path(), bits).expect("scratch parent is owner only");
    let base: PathBuf = parent.join("bounded-check-command-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch directory is made");
}

/// Create the home,
/// temporary and runtime folders of one fixture root.
pub fn prepare_base(root: &Path) {
    for name in ["home", "tmp", "runtime"] {
        fs::create_dir_all(root.join(name)).expect("fixture base folder is made");
    }
    let mut bits = fs::metadata(root.join("runtime"))
        .expect("runtime metadata reads")
        .permissions();
    bits.set_mode(0o700);
    fs::set_permissions(root.join("runtime"), bits).expect("runtime is owner only");
}

/// Build a complete child environment for one fixture root.
pub fn fixture_environment(
    root: &Path,
    path_value: &str,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("PATH"), path_value.to_string());
    environment.insert(
        String::from("HOME"),
        root.join("home").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("TMPDIR"),
        root.join("tmp").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("TMP"),
        root.join("tmp").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        root.join("runtime").to_string_lossy().into_owned(),
    );
    environment.insert(String::from("LANG"), String::from("C"));
    environment.insert(String::from("LC_ALL"), String::from("C"));
    environment.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    environment.insert(String::from("GIT_CONFIG_GLOBAL"), String::from(git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG));
    return environment;
}

/// Convert one JSON string array into owned strings.
pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is an array");
    return items
        .iter()
        .map(|item| return item.as_str().expect("array item is text").to_string())
        .collect();
}

/// Convert one JSON object of text values into an ordered map.
pub fn string_map(value: &Value) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    if let Some(object) = value.as_object() {
        for (name, entry) in object {
            map.insert(
                name.clone(),
                entry.as_str().unwrap_or_default().to_string(),
            );
        }
    }
    return map;
}

/// Copy the native stand-in binary under one role name in one folder.
pub fn install_stand_in_role(
    directory: &Path,
    role: &str,
) -> PathBuf {
    fs::create_dir_all(directory).expect("stand-in directory is made");
    let source: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_bounded_check_command_stand_in"));
    let target: PathBuf = directory.join(role);
    fs::copy(source.as_path(), target.as_path()).expect("stand-in binary is copied");
    let mut bits = fs::metadata(target.as_path())
        .expect("stand-in metadata reads")
        .permissions();
    bits.set_mode(0o755);
    fs::set_permissions(target.as_path(), bits).expect("stand-in is executable");
    return target;
}

/// Install the named stand-in roles into the fixture's `path` folder.
pub fn install_stand_ins(
    stand_in_directory: &Path,
    roles: &[&str],
) -> PathBuf {
    let bin_directory: PathBuf = stand_in_directory.join("path");
    for role in roles {
        let _installed = install_stand_in_role(bin_directory.as_path(), role);
    }
    return bin_directory;
}

/// Read one file's JSON lines,
/// empty when the file is absent.
pub fn read_json_lines(path: &Path) -> Vec<Value> {
    let text: String = match fs::read_to_string(path) {
        Ok(found) => found,
        Err(_error) => return Vec::new(),
    };
    let mut values: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        values.push(serde_json::from_str(line).expect("recorded line is JSON"));
    }
    return values;
}

/// Read one recorded argument array file into owned rows.
pub fn read_argument_calls(path: &Path) -> Vec<Vec<String>> {
    let mut calls: Vec<Vec<String>> = Vec::new();
    for value in read_json_lines(path) {
        calls.push(string_list(&value));
    }
    return calls;
}

/// The placeholder one actual scope name normalizes to.
pub fn placeholder_for_unit(unit: &str) -> String {
    let prefix: &str = "gpc-check-";
    let suffix_length: usize = 54;
    if unit.starts_with(prefix) && unit.len() > prefix.len() + suffix_length {
        let label: &str = &unit[prefix.len()..unit.len() - suffix_length];
        return format!("gpc-check-{label}-<stamp>-<token>");
    }
    return unit.to_string();
}

/// Every scope unit named by recorded systemd-run arguments.
pub fn recorded_units(systemd_run_calls: &[Vec<String>]) -> Vec<String> {
    let mut units: Vec<String> = Vec::new();
    for call in systemd_run_calls {
        for argument in call {
            if let Some(unit) = argument.strip_prefix("--unit=")
                && !units.iter().any(|known| return known == unit)
            {
                units.push(unit.to_string());
            }
        }
    }
    return units;
}

/// Normalize actual scope names in text to the fixture placeholders.
pub fn normalize_units(
    text: &str,
    units: &[String],
) -> String {
    let mut value: String = text.to_string();
    for unit in units {
        let placeholder: String = placeholder_for_unit(unit.as_str());
        value = value.replace(unit.as_str(), placeholder.as_str());
    }
    return value;
}

/// Normalize known paths in text to placeholders.
pub fn normalize_replacements(
    text: &str,
    replacements: &[(String, String)],
) -> String {
    let mut value: String = text.to_string();
    for (from, to) in replacements {
        if !from.is_empty() {
            value = value.replace(from.as_str(), to.as_str());
        }
    }
    return value;
}

/// Normalize both units and paths in one JSON-shaped value.
pub fn normalize_value(
    value: &mut Value,
    units: &[String],
    replacements: &[(String, String)],
) {
    match value {
        Value::String(text) => {
            let with_units: String = normalize_units(text.as_str(), units);
            *text = normalize_replacements(with_units.as_str(), replacements);
        }
        Value::Array(items) => {
            for item in items {
                normalize_value(item, units, replacements);
            }
        }
        Value::Object(map) => {
            for item in map.values_mut() {
                normalize_value(item, units, replacements);
            }
        }
        _other => {}
    }
}

/// Create a disposable checkout with one commit using plain `git`.
pub fn create_fixture_checkout(
    root: &Path,
    checkout: &Path,
) -> String {
    fs::create_dir_all(checkout).expect("checkout folder exists");
    let environment: BTreeMap<String, String> = fixture_environment(root, "/usr/bin:/bin");
    let _init = run_git(
        &environment,
        checkout,
        &["init", "--quiet", "--initial-branch=main", "."],
    );
    fs::write(checkout.join("tracked.txt"), "tracked\n").expect("tracked file writes");
    let _added = run_git(&environment, checkout, &["add", "tracked.txt"]);
    let _commit = run_git(
        &environment,
        checkout,
        &[
            "-c",
            "user.email=checks-test@example.invalid",
            "-c",
            "user.name=Checks Test",
            "commit",
            "--quiet",
            "-m",
            "first",
            "tracked.txt",
        ],
    );
    let head: String = run_git(
        &environment,
        checkout,
        &["rev-parse", "--short=10", "HEAD"],
    );
    return head.trim().to_string();
}

/// Run one plain Git command in one disposable checkout.
fn run_git(
    environment: &BTreeMap<String, String>,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(directory)
        .args(arguments)
        .env_clear()
        .envs(environment)
        .output()
        .expect("plain git starts");
    if !output.status.success() {
        panic!(
            "git failed: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}
