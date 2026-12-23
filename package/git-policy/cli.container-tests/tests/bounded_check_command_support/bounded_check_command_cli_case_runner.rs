//! Runs one captured verification-checks CLI case with native stand-ins.

use crate::bounded_check_command_fixture_support::{
    create_fixture_checkout,
    fixture_environment,
    install_stand_ins,
    normalize_replacements,
    normalize_units,
    normalize_value,
    read_argument_calls,
    read_json_lines,
    recorded_units,
    scratch_dir,
    prepare_base,
    string_list,
    string_map,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{
    self,
    File,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

const CLI_DEADLINE_MILLISECONDS: u64 = 120_000;

fn normalize_text(
    text: &str,
    units: &[String],
    replacements: &[(String, String)],
) -> String {
    let with_units: String = normalize_units(text, units);
    return normalize_replacements(with_units.as_str(), replacements);
}

fn sorted_json_value(values: &[Value]) -> Vec<String> {
    let mut texts: Vec<String> = values
        .iter()
        .map(|value| return serde_json::to_string(value).expect("JSON serializes"))
        .collect();
    texts.sort();
    return texts;
}

pub fn sorted_json_values(values: &[Value]) -> Vec<String> {
    return sorted_json_value(values);
}

fn run_binary(
    arguments: &[String],
    environment: &BTreeMap<String, String>,
    working_directory: &Path,
) -> (i32, bool, String, String) {
    let output_root = scratch_dir("cli-output-");
    let stdout_path: PathBuf = output_root.path().join("stdout.txt");
    let stderr_path: PathBuf = output_root.path().join("stderr.txt");
    let stdout_file: File = File::create(stdout_path.as_path()).expect("stdout file opens");
    let stderr_file: File = File::create(stderr_path.as_path()).expect("stderr file opens");
    let mut child = Command::new(env!("CARGO_BIN_EXE_run_verification_checks"))
        .args(arguments)
        .current_dir(working_directory)
        .env_clear()
        .envs(environment)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file))
        .spawn()
        .expect("verification checks binary starts");
    let deadline = Instant::now() + Duration::from_millis(CLI_DEADLINE_MILLISECONDS);
    let mut timed_out: bool = false;
    let mut status_code: i32 = -1;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                status_code = status.code().unwrap_or(-1);
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    let _killed = child.kill();
                    let _waited = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_error) => {
                let _killed = child.kill();
                let _waited = child.wait();
                break;
            }
        }
    }
    let stdout: String = fs::read_to_string(stdout_path.as_path()).unwrap_or_default();
    let stderr: String = fs::read_to_string(stderr_path.as_path()).unwrap_or_default();
    return (status_code, timed_out, stdout, stderr);
}

pub fn run_case(case: &Value) -> Value {
    let input: &Value = &case["input"];
    let base_temp = scratch_dir("cli-base-");
    let base: &Path = base_temp.path();
    prepare_base(base);
    let worktree_temp = scratch_dir("cli-worktree-");
    let worktree_root: &Path = worktree_temp.path();
    let stand_in_directory: PathBuf = base.join("stand-in");
    let bin_directory: PathBuf = install_stand_ins(
        stand_in_directory.as_path(),
        &["systemd-run", "systemctl", "pants"],
    );
    if let Some(files) = input["files"].as_object() {
        for (relative, text) in files {
            let path: PathBuf = worktree_root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("case file parent exists");
            }
            fs::write(path, text.as_str().unwrap_or_default()).expect("case file writes");
        }
    }
    let setup_checkout: Option<&str> = input["setupCheckout"].as_str();
    let git_mode: Option<&str> = input["gitMode"].as_str();
    let no_git_on_path: bool = input["noGitOnPath"].as_bool() == Some(true);
    let mut head: String = String::new();
    let mut worktree: PathBuf = worktree_root.to_path_buf();
    if setup_checkout == Some("commit") {
        head = create_fixture_checkout(base, worktree_root);
    } else if setup_checkout == Some("stand-in-git-root-refusal") {
        fs::create_dir_all(worktree_root.join(".git")).expect(".git marker exists");
        worktree = worktree_root.join("package").join("a");
        fs::create_dir_all(worktree.as_path()).expect("package folder exists");
        let _installed = install_stand_ins(stand_in_directory.as_path(), &["git"]);
    } else if setup_checkout.is_none() && git_mode.is_some() {
        fs::create_dir_all(worktree_root.join(".git")).expect(".git marker exists");
        let _installed = install_stand_ins(stand_in_directory.as_path(), &["git"]);
    } else if no_git_on_path {
        fs::create_dir_all(worktree_root.join(".git")).expect(".git marker exists");
    }
    let path_value: String = if no_git_on_path {
        bin_directory.to_string_lossy().into_owned()
    } else {
        format!("{}:/usr/bin:/bin", bin_directory.to_string_lossy())
    };
    let mut environment: BTreeMap<String, String> =
        fixture_environment(base, path_value.as_str());
    environment.insert(
        String::from("CHECK_STAND_IN_DIR"),
        stand_in_directory.to_string_lossy().into_owned(),
    );
    for (name, value) in string_map(&input["extraEnvironment"]) {
        environment.insert(name, value);
    }
    if setup_checkout == Some("stand-in-git-root-refusal") {
        let canonical_root: String = fs::canonicalize(worktree_root)
            .expect("root canonicalizes")
            .to_string_lossy()
            .into_owned();
        environment.insert(
            String::from("BOUNDED_CHECK_COMMAND_GIT_ROOT"),
            canonical_root,
        );
        environment.insert(
            String::from("BOUNDED_CHECK_COMMAND_GIT_MODE"),
            String::from("root-refusal"),
        );
    }
    if let Some(mode) = git_mode {
        environment.insert(
            String::from("BOUNDED_CHECK_COMMAND_GIT_MODE"),
            mode.to_string(),
        );
    }
    let answers_directory: PathBuf = worktree_root.join("answers");
    let results_directory: bool = input["resultsDirectory"].as_bool() == Some(true);
    let mut arguments: Vec<String> = vec![
        String::from("--worktree"),
        worktree.to_string_lossy().into_owned(),
    ];
    if results_directory {
        arguments.push(String::from("--results-directory"));
        arguments.push(answers_directory.to_string_lossy().into_owned());
    }
    arguments.extend(string_list(&input["args"]));
    let (status, timed_out, stdout_raw, stderr_raw) =
        run_binary(arguments.as_slice(), &environment, worktree_root);
    let starts: Vec<Vec<String>> = read_argument_calls(
        stand_in_directory.join("systemd-run.jsonl").as_path(),
    );
    let units: Vec<String> = recorded_units(&starts);
    let raw_worktree: String = worktree.to_string_lossy().into_owned();
    let canonical_worktree: String = fs::canonicalize(worktree.as_path())
        .expect("worktree canonicalizes")
        .to_string_lossy()
        .into_owned();
    let raw_root: String = worktree_root.to_string_lossy().into_owned();
    let canonical_root: String = fs::canonicalize(worktree_root)
        .expect("root canonicalizes")
        .to_string_lossy()
        .into_owned();
    let mut replacements: Vec<(String, String)> = vec![
        (raw_worktree, String::from("<worktree>")),
        (canonical_worktree, String::from("<worktree>")),
        (raw_root, String::from("<scratch>")),
        (canonical_root, String::from("<scratch>")),
    ];
    if !head.is_empty() {
        replacements.push((head.clone(), String::from("<head>")));
    }
    let stdout: String = normalize_text(stdout_raw.as_str(), &units, &replacements);
    let stderr: String = normalize_text(stderr_raw.as_str(), &units, &replacements);
    let actual_starts: Value = Value::Array(
        starts
            .iter()
            .map(|call| {
                return Value::Array(
                    call.iter()
                        .map(|word| {
                            return Value::String(normalize_text(
                                word.as_str(),
                                &units,
                                &replacements,
                            ));
                        })
                        .collect(),
                );
            })
            .collect(),
    );
    let mut pants_values: Vec<Value> =
        read_json_lines(stand_in_directory.join("pants.jsonl").as_path());
    for value in &mut pants_values {
        normalize_value(value, &units, &replacements);
    }
    let mut git_values: Vec<Value> =
        read_json_lines(stand_in_directory.join("git.jsonl").as_path());
    for value in &mut git_values {
        normalize_value(value, &units, &replacements);
    }
    let mut systemctl_values: Vec<Value> =
        read_json_lines(stand_in_directory.join("systemctl.jsonl").as_path());
    for value in &mut systemctl_values {
        normalize_value(value, &units, &replacements);
    }
    let answers: Value = if results_directory {
        let mut entries = serde_json::Map::new();
        let mut status_value: Value = Value::Null;
        let mut names: Vec<String> = Vec::new();
        if let Ok(read_dir) = fs::read_dir(answers_directory.as_path()) {
            for entry_result in read_dir {
                let entry = entry_result.expect("answer entry reads");
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        for name in &names {
            let text: String = fs::read_to_string(answers_directory.join(name))
                .expect("answer file reads");
            let normalized: String = normalize_text(text.as_str(), &units, &replacements);
            let parsed: Value = serde_json::from_str(normalized.as_str())
                .expect("answer JSON parses");
            if name == "ended.json" {
                status_value = parsed["status"].clone();
            }
            entries.insert(name.clone(), parsed);
        }
        let mut object = serde_json::Map::new();
        object.insert(String::from("exists"), Value::Bool(true));
        object.insert(String::from("entries"), Value::Object(entries));
        object.insert(String::from("status"), status_value);
        Value::Object(object)
    } else {
        Value::Null
    };
    let mut scratch_names: Vec<String> = Vec::new();
    for entry_result in fs::read_dir(worktree_root).expect("scratch lists") {
        let entry = entry_result.expect("scratch entry reads");
        scratch_names.push(entry.file_name().to_string_lossy().into_owned());
    }
    scratch_names.sort();
    let scratch_entries: Value = Value::Array(
        scratch_names
            .into_iter()
            .map(Value::String)
            .collect(),
    );
    let mut object = serde_json::Map::new();
    object.insert(String::from("status"), Value::from(status));
    object.insert(String::from("timedOut"), Value::Bool(timed_out));
    object.insert(String::from("stdout"), Value::String(stdout));
    object.insert(String::from("stderr"), Value::String(stderr));
    object.insert(String::from("starts"), actual_starts);
    object.insert(String::from("pantsCalls"), Value::Array(pants_values));
    object.insert(String::from("gitCalls"), Value::Array(git_values));
    object.insert(String::from("systemctlCalls"), Value::Array(systemctl_values));
    object.insert(String::from("answers"), answers);
    object.insert(String::from("scratchEntries"), scratch_entries);
    return Value::Object(object);
}

pub fn sorted_array_strings(value: &Value) -> Vec<String> {
    let items: Vec<Value> = value.as_array().expect("array value").to_vec();
    return sorted_json_value(items.as_slice());
}
