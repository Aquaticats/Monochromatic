//! Shared fixture loading,
//! disposable folders,
//! normalization and Git fixture setup for the gate scope corpus tests.

/// Import filesystem and permission operations.
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use serde_json::Value;
use tempfile::TempDir;

/// The repository root of this crate.
pub fn manifest_directory() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// The committed gate scope fixture folder.
pub fn fixture_directory() -> PathBuf {
    return manifest_directory().join("fixtures/gate-scope");
}

/// Read one fixture JSON file from the gate scope folder.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_directory().join(name);
    let text: String = fs::read_to_string(path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// The cases array of one fixture.
pub fn fixture_cases(fixture: &Value) -> &Vec<Value> {
    return fixture["cases"].as_array().expect("fixture has cases");
}

/// One case's name.
pub fn case_name(case: &Value) -> &str {
    return case["name"].as_str().expect("case has a name");
}

/// Replace `<root>` placeholders in one input string.
pub fn replace_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace("<root>", root_text.as_str());
}

/// Create one disposable directory under `${HOME}/temp/agent` so no fixture sits inside a Git repository.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let home: PathBuf = match std::env::var_os("HOME") {
        Some(value) => PathBuf::from(value),
        None => panic!("HOME names the account home for fixture scratch"),
    };
    let parent: PathBuf = home.join("temp").join("agent");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is made");
    let mode = fs::metadata(parent.as_path())
        .expect("fixture scratch parent metadata reads")
        .permissions();
    let mut changed = mode;
    changed.set_mode(0o700);
    fs::set_permissions(parent.as_path(), changed).expect("fixture scratch parent is owner only");
    let base: PathBuf = parent.join("gate-scope-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made");
}

/// Prepare the home,
/// temporary and runtime folders a child fixture expects.
pub fn prepare_base(root: &Path) {
    for name in ["home", "tmp", "runtime"] {
        fs::create_dir_all(root.join(name)).expect("fixture base folder is made");
    }
    let runtime: PathBuf = root.join("runtime");
    let mode = fs::metadata(runtime.as_path())
        .expect("runtime metadata reads")
        .permissions();
    let mut changed = mode;
    changed.set_mode(0o700);
    fs::set_permissions(runtime.as_path(), changed).expect("runtime is owner only");
}

/// Materialize a fixture input's directories and files under one root.
pub fn materialize_input(
    root: &Path,
    input: &Value,
) {
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories {
            let relative: &str = directory.as_str().expect("directory is text");
            fs::create_dir_all(root.join(relative)).expect("input directory is made");
        }
    }
    if let Some(files) = input["files"].as_object() {
        for (relative, text_value) in files {
            let text: &str = text_value.as_str().expect("file text is text");
            let path: PathBuf = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("input file parent is made");
            }
            fs::write(path, text).expect("input file is written");
        }
    }
}

/// Convert one JSON string array into owned Rust strings.
pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is an array");
    return items
        .iter()
        .map(|item| return item.as_str().expect("array item is text").to_string())
        .collect();
}

/// Convert a JSON string object into an ordered string map.
pub fn string_map(value: &Value) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    if let Some(object) = value.as_object() {
        for (name, entry) in object {
            map.insert(name.clone(), entry.as_str().unwrap_or_default().to_string());
        }
    }
    return map;
}

/// Build a complete disposable child environment for one fixture root.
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
    environment.insert(
        String::from("GIT_CONFIG_GLOBAL"),
        String::from(
            git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG,
        ),
    );
    return environment;
}

/// Copy the native stand-in executable under one role name.
pub fn install_stand_in(
    directory: &Path,
    role: &str,
) -> PathBuf {
    fs::create_dir_all(directory).expect("stand-in directory is made");
    let source: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_gate_scope_stand_in"));
    let target: PathBuf = directory.join(role);
    fs::copy(source.as_path(), target.as_path()).expect("stand-in binary is copied");
    let mode = fs::metadata(target.as_path())
        .expect("stand-in metadata reads")
        .permissions();
    let mut changed = mode;
    changed.set_mode(0o755);
    fs::set_permissions(target.as_path(), changed).expect("stand-in is executable");
    return target;
}

/// Run one program with a complete environment and working directory.
pub fn run_program(
    binary: &str,
    arguments: &[String],
    environment: &BTreeMap<String, String>,
    working_directory: &Path,
) -> Output {
    return Command::new(binary)
        .args(arguments)
        .current_dir(working_directory)
        .env_clear()
        .envs(environment)
        .output()
        .expect("program starts");
}

pub use crate::gate_scope_git_fixture_support::{
    GateRepository,
    ThrowawayCheckout,
    create_gate_repository,
    create_throwaway_checkout,
    create_throwaway_checkout_with_environment,
    default_git_environment,
    git_output_with_environment,
    git_run,
    git_run_with_environment,
};
pub use crate::gate_scope_normalize_support::{
    NormalizeContext,
    normalize_text,
    normalize_value,
};

/// Names one folder holds,
/// sorted,
/// or none when the folder is absent.
pub fn entries_if_exists(directory: &Path) -> Vec<String> {
    if !directory.exists() {
        return Vec::new();
    }
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(directory).expect("directory is readable") {
        let item = entry.expect("directory entry reads");
        names.push(item.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    return names;
}

/// Read a file's text,
/// or none when it is absent.
pub fn read_if_exists(path: &Path) -> Option<String> {
    if !path.exists() {
        return None;
    }
    return Some(fs::read_to_string(path).expect("fixture file is readable"));
}

/// Read JSON lines from one recording file.
pub fn read_json_lines(path: &Path) -> Vec<Value> {
    return read_if_exists(path)
        .unwrap_or_default()
        .split('\n')
        .filter(|line| return !line.is_empty())
        .map(|line| return serde_json::from_str(line).expect("recorded JSON line parses"))
        .collect();
}
