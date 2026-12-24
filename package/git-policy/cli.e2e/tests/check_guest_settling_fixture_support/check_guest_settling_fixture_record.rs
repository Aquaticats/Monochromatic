//! Recorded calls,
//! log entries and expected-record assembly for one settling-command fixture case.

use super::{
    case_environments,
    create_package_root,
    fresh_case,
    install_standins,
    materialize_text,
    write_answers,
    write_seed_files,
};
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_e2e::check_guest_settling_command::{
    check_guest_settling_options,
    default_log_directory,
    parse_check_guest_settling_command,
};
use git_policy_cli_e2e::check_guest_settling_entry::{
    CheckGuestSettlingFailure,
    run_check_guest_settling,
};
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// Replace every string in a JSON value through the normalization list.
fn normalize_value(
    value: &Value,
    replacements: &[(String, String)],
) -> Value {
    return match value {
        Value::String(text) => {
            let mut normalized: String = text.clone();
            for (from, to) in replacements {
                normalized = normalized.replace(from.as_str(), to.as_str());
            }
            Value::String(normalized)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, replacements))
                .collect(),
        ),
        Value::Object(members) => {
            let mut normalized: Map<String, Value> = Map::new();
            for (key, item) in members {
                normalized.insert(key.clone(), normalize_value(item, replacements));
            }
            return Value::Object(normalized);
        }
        _ => value.clone(),
    };
}

/// Normalize one text string through the replacement list.
fn normalize_text(
    text: &str,
    replacements: &[(String, String)],
) -> String {
    let mut normalized: String = text.to_owned();
    for (from, to) in replacements {
        normalized = normalized.replace(from.as_str(), to.as_str());
    }
    return normalized;
}

/// Read the recorded calls into a JSON array.
fn calls_value(case_dir: &Path) -> Value {
    let path: PathBuf = case_dir.join("calls.jsonl");
    let text: String = match fs::read_to_string(path.as_path()) {
        Ok(found) => found,
        Err(_) => return Value::Array(Vec::new()),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        calls.push(serde_json::from_str::<Value>(line).expect("a call line is JSON"));
    }
    return Value::Array(calls);
}

/// Walk one log directory and collect non-snapshot files in sorted order.
fn collect_log_files(
    directory: &Path,
    prefix: &str,
    entries: &mut Vec<(String, u32, String)>,
) {
    let mut names: Vec<String> = match fs::read_dir(directory) {
        Ok(read) => read
            .filter_map(|entry| return entry.ok())
            .filter_map(|entry| return entry.file_name().into_string().ok())
            .collect(),
        Err(_) => return,
    };
    names.sort();
    for name in names {
        if prefix.is_empty() && name == "snapshot" {
            continue;
        }
        let full: PathBuf = directory.join(&name);
        let relative: String = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let metadata = match fs::symlink_metadata(full.as_path()) {
            Ok(found) => found,
            Err(_) => continue,
        };
        if metadata.is_dir() {
            collect_log_files(full.as_path(), relative.as_str(), entries);
            continue;
        }
        if !metadata.is_file() {
            continue;
        }
        let mode: u32 = metadata.permissions().mode() & 0o777;
        let text: String = fs::read_to_string(full.as_path()).unwrap_or_default();
        entries.push((relative, mode, text));
    }
}

/// Build the log entries JSON array for one log folder.
fn log_entries_value(log_dir: &Path) -> Value {
    let mut entries: Vec<(String, u32, String)> = Vec::new();
    collect_log_files(log_dir, "", &mut entries);
    let mut values: Vec<Value> = Vec::new();
    for (path, mode, text) in entries {
        let mut record: Map<String, Value> = Map::new();
        record.insert(String::from("path"), Value::String(path));
        record.insert(String::from("mode"), Value::from(mode));
        record.insert(String::from("text"), Value::String(text));
        values.push(Value::Object(record));
    }
    return Value::Array(values);
}

/// A reporter that records the exact lines the terminal reporter prints.
#[derive(Default)]
struct RecordingReporter {
    /// Lines the production reporter prints on standard output.
    stdout: String,
    /// Lines the production reporter prints on standard error.
    stderr: String,
}

impl GuestRunReporter for RecordingReporter {
    /// Record the kept-guest line.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stdout.push_str(
            format!(
                "{label}: --keep-guest kept '{}' to inspect and destroy\n",
                chosen.name
            )
            .as_str(),
        );
    }

    /// Record the no-guest-destroyed line.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stderr.push_str(
            format!(
                "{label}: no guest was destroyed, because this run did not create '{}'\n",
                chosen.name
            )
            .as_str(),
        );
    }

    /// Record the destruction-also-failed line.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        self.stderr.push_str(
            format!(
                "git-policy guest run: destroying '{}' also failed: {}: {}\n",
                chosen.name,
                destruction.name(),
                destruction.message()
            )
            .as_str(),
        );
    }
}

/// The observed record one fixture case produced.
fn expected_record(
    case_dir: &Path,
    log_dir: &Path,
    outcome: Result<(), CheckGuestSettlingFailure>,
    reporter: &RecordingReporter,
    replacements: &[(String, String)],
) -> Value {
    let (exit_code, error_line): (i32, Option<String>) = match outcome {
        Ok(()) => (0, None),
        Err(failure) => (1, Some(failure.error_line())),
    };
    let mut stderr: String = reporter.stderr.clone();
    if let Some(line) = error_line {
        stderr.push_str(line.as_str());
        stderr.push('\n');
    }
    let log_dir_exists: bool = log_dir.is_dir();
    let log_dir_mode: Value = match fs::metadata(log_dir) {
        Ok(metadata) if metadata.is_dir() => Value::from(metadata.permissions().mode() & 0o777),
        _ => Value::Null,
    };
    let snapshot_exists: bool = log_dir.join("snapshot").is_dir();
    let snapshot_stale_exists: bool = log_dir.join("snapshot/stale.txt").exists();
    let mut record: Map<String, Value> = Map::new();
    record.insert(String::from("exitCode"), Value::from(exit_code));
    record.insert(
        String::from("stdout"),
        Value::String(normalize_text(reporter.stdout.as_str(), replacements)),
    );
    record.insert(
        String::from("stderr"),
        Value::String(normalize_text(stderr.as_str(), replacements)),
    );
    record.insert(
        String::from("calls"),
        normalize_value(&calls_value(case_dir), replacements),
    );
    record.insert(
        String::from("logDir"),
        Value::String(normalize_text(
            log_dir.to_string_lossy().as_ref(),
            replacements,
        )),
    );
    record.insert(String::from("logDirExists"), Value::Bool(log_dir_exists));
    record.insert(String::from("logDirMode"), log_dir_mode);
    record.insert(String::from("snapshotExists"), Value::Bool(snapshot_exists));
    record.insert(
        String::from("snapshotStaleExists"),
        Value::Bool(snapshot_stale_exists),
    );
    record.insert(
        String::from("logEntries"),
        normalize_value(&log_entries_value(log_dir), replacements),
    );
    return Value::Object(record);
}

/// Run one captured case and return its normalized observed record.
pub fn run_fixture_case(case: &Value) -> Value {
    let input: &Value = &case["input"];
    let scratch: tempfile::TempDir = fresh_case("check-guest-settling-case-");
    let case_dir: PathBuf = scratch.path().to_path_buf();
    for sub in ["home", "runtime", "tmp"] {
        let path: PathBuf = case_dir.join(sub);
        fs::create_dir_all(path.as_path()).expect("the case subfolder is made");
        fs::set_permissions(path.as_path(), fs::Permissions::from_mode(0o700))
            .expect("the case subfolder mode is set");
    }
    let bin: PathBuf = install_standins(case_dir.as_path());
    let package_root: PathBuf = create_package_root(case_dir.as_path());
    write_seed_files(case_dir.as_path(), &input["files"]);
    write_answers(case_dir.as_path(), &input["answers"]);
    let argv: Vec<String> = input["argv"]
        .as_array()
        .expect("input argv is an array")
        .iter()
        .map(|word| {
            return materialize_text(
                word.as_str().expect("argv word is a string"),
                case_dir.as_path(),
            );
        })
        .collect();
    let command = parse_check_guest_settling_command(argv.as_slice())
        .expect("the captured clap command parses");
    let default_log_dir: PathBuf = default_log_directory(package_root.as_path());
    let options = check_guest_settling_options(&command, default_log_dir.as_path());
    let log_dir: PathBuf = PathBuf::from(options.driver.log_dir.as_str());
    let (environment, child_environment) =
        case_environments(case_dir.as_path(), bin.as_path(), &input["env"]);
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(child_environment);
    let mut reporter: RecordingReporter = RecordingReporter::default();
    let outcome = run_check_guest_settling(
        &command,
        &environment,
        package_root.as_path(),
        &mut runner,
        &mut reporter,
    );
    let recipe_text: String = guest_recipe_path().to_string_lossy().into_owned();
    let replacements: Vec<(String, String)> = vec![
        (recipe_text, String::from("<recipe-driver>")),
        (
            case_dir.join("repo").to_string_lossy().into_owned(),
            String::from("<repo>"),
        ),
        (
            bin.to_string_lossy().into_owned(),
            String::from("<standin-bin>"),
        ),
        (
            case_dir.join("home").to_string_lossy().into_owned(),
            String::from("<home>"),
        ),
        (
            case_dir.join("runtime").to_string_lossy().into_owned(),
            String::from("<runtime>"),
        ),
        (
            case_dir.join("tmp").to_string_lossy().into_owned(),
            String::from("<tmp>"),
        ),
        (
            case_dir.to_string_lossy().into_owned(),
            String::from("<case>"),
        ),
    ];
    let result: Value = expected_record(
        case_dir.as_path(),
        log_dir.as_path(),
        outcome,
        &reporter,
        replacements.as_slice(),
    );
    return result;
}
