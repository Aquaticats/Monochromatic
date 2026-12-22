//! Replay one captured ZFS doctor case through the library or the built binary.

/// The machine records a driver called as a library reads.
#[path = "../machine_records_of_a_case/a_library_call_reads_this_cases_machine_records.rs"]
mod machine_records;

use super::case_setup::write_provider_record;
use super::cli_runner::{
    CliOutcome,
    run_cli_binary,
};
use super::{
    SAMPLE_LIBRARY,
    SAMPLE_MANIFEST,
    case_environment,
    file_record,
    fresh_case,
    list_log_entries,
    list_tree,
    make_owner_only_directory,
    materialize_value,
    normalize_value,
    prepare_case_directories,
    read_calls,
    string_list,
    tiny_package_root,
    write_stand_in_config,
};
use git_policy_cli_e2e::check_guest_doctor_environment::CheckGuestDoctorEnvironment;
use git_policy_cli_e2e::check_guest_doctor_options::default_check_guest_doctor_log_directory;
use git_policy_cli_e2e::check_guest_doctor_run::run_check_guest_doctor;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// Every value a replay needs after the disposable case is prepared.
struct PreparedCase {
    _scratch: tempfile::TempDir,
    case_directory: PathBuf,
    argv: Vec<String>,
    env_pairs: Vec<(String, String)>,
    env_word: Option<String>,
    provider_override: Option<String>,
    uses_default_log_directory: bool,
    pre_stale: bool,
}

/// Materialize one case input into its disposable folder.
fn prepare_case(test_case: &Value) -> PreparedCase {
    let input: &Value = &test_case["input"];
    let scratch: tempfile::TempDir = fresh_case("guest-zfs-doctor-");
    let case_directory: PathBuf = scratch.path().to_path_buf();
    prepare_case_directories(case_directory.as_path());
    let pre_stale: bool = input["preStale"].as_bool() == Some(true);
    if pre_stale {
        let logs_directory: PathBuf = case_directory.join("logs");
        let snapshot_directory: PathBuf = logs_directory.join("snapshot");
        make_owner_only_directory(logs_directory.as_path());
        make_owner_only_directory(snapshot_directory.as_path());
        fs::write(snapshot_directory.join("stale.txt"), b"stale\n")
            .expect("the stale snapshot file is written");
    }
    write_provider_record(case_directory.as_path(), &input["providerRecord"]);
    let answers: Value = materialize_value(&input["answers"], case_directory.as_path());
    write_stand_in_config(case_directory.as_path(), &answers);
    let raw_argv: Vec<String> = string_list(&input["argv"]);
    let mut argv: Vec<String> = Vec::new();
    for word in &raw_argv {
        argv.push(
            word.replace("<case>", case_directory.to_string_lossy().as_ref()),
        );
    }
    let mut environment_map: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in case_environment(case_directory.as_path()) {
        environment_map.insert(name, value);
    }
    let mut env_word: Option<String> = None;
    let mut provider_override: Option<String> = None;
    if let Some(members) = input["env"].as_object() {
        for (key, value) in members {
            let text: &str = value.as_str().expect("environment value is a string");
            let materialized: String =
                text.replace("<case>", case_directory.to_string_lossy().as_ref());
            if key == "MVM_BACKEND" {
                env_word = Some(materialized.clone());
            }
            if key == "MVM_PROVIDER_RECORDS_DIR" {
                provider_override = Some(materialized.clone());
            }
            environment_map.insert(key.clone(), materialized);
        }
    }
    let home: String = environment_map
        .get("HOME")
        .cloned()
        .expect("the case names a home");
    machine_records::a_library_call_reads_this_cases_machine_records(
        Path::new(home.as_str()),
        provider_override.as_deref(),
    );
    let env_pairs: Vec<(String, String)> = environment_map.into_iter().collect();
    return PreparedCase {
        _scratch: scratch,
        case_directory,
        argv,
        env_pairs,
        env_word,
        provider_override,
        uses_default_log_directory: input["defaultLogDirectory"].as_bool() == Some(true),
        pre_stale,
    };
}

/// Read a snapshot sample file and assert its bytes survived the copy.
fn assert_sample_bytes(snapshot_directory: &Path) {
    let copied_manifest: String = fs::read_to_string(
        snapshot_directory
            .join("package/git-policy/cli/Cargo.toml"),
    )
    .expect("the copied sample manifest is readable");
    assert_eq!(copied_manifest, SAMPLE_MANIFEST, "sample manifest");
    let copied_library: String = fs::read_to_string(
        snapshot_directory
            .join("package/git-policy/cli/src/lib.rs"),
    )
    .expect("the copied sample library is readable");
    assert_eq!(copied_library, SAMPLE_LIBRARY, "sample library");
}

/// Observe the files and calls one replay left in its disposable case.
fn observe_case(
    prepared: &PreparedCase,
    exit_status: i32,
    stdout: String,
    stderr: String,
    default_log_directory: &str,
) -> Value {
    let case_directory: &Path = prepared.case_directory.as_path();
    let log_root: PathBuf = if prepared.uses_default_log_directory {
        PathBuf::from(default_log_directory)
    } else {
        case_directory.join("logs")
    };
    let display_log_root: &str = if prepared.uses_default_log_directory {
        "<default-log-dir>"
    } else {
        "<case>/logs"
    };
    let log_directory_record: Value =
        file_record(log_root.as_path(), display_log_root);
    let files: Value = list_log_entries(log_root.as_path());
    let snapshot_directory: PathBuf = log_root.join("snapshot");
    let snapshot_exists: bool = snapshot_directory.exists();
    if snapshot_exists {
        assert_sample_bytes(snapshot_directory.as_path());
    }
    let stale_removed: Value = if prepared.pre_stale {
        Value::Bool(!snapshot_directory.join("stale.txt").exists())
    } else {
        Value::Null
    };
    let home_tree: Value = list_tree(case_directory.join("home").as_path());
    let check_home_tree: Value = check_home_tree_of(prepared);
    let raw: Value = super::object_of(vec![
        ("exitStatus", Value::from(exit_status)),
        ("stdout", Value::String(stdout)),
        ("stderr", Value::String(stderr)),
        ("calls", read_calls(case_directory)),
        ("logDirectory", log_directory_record),
        ("files", files),
        ("snapshotExists", Value::Bool(snapshot_exists)),
        ("staleRemoved", stale_removed),
        ("homeTree", home_tree),
        ("checkHomeTree", check_home_tree),
    ]);
    return normalize_value(&raw, case_directory, default_log_directory);
}

/// List the check-home tree when the case named `CHECK_HOME`.
fn check_home_tree_of(prepared: &PreparedCase) -> Value {
    for (name, value) in &prepared.env_pairs {
        if name == "CHECK_HOME" && !value.is_empty() {
            let check_root: PathBuf = PathBuf::from(value);
            return list_tree(check_root.as_path());
        }
    }
    return Value::Null;
}

/// Run one captured case through the reusable library entry.
pub fn replay_case(test_case: &Value) -> Value {
    let prepared: PreparedCase = prepare_case(test_case);
    let cli_package_directory: PathBuf = prepared
        .case_directory
        .join("repo/package/git-policy/cli");
    let default_log_directory: String =
        default_check_guest_doctor_log_directory(cli_package_directory.as_path());
    let package_root: PathBuf = tiny_package_root(prepared.case_directory.as_path());
    let environment: CheckGuestDoctorEnvironment =
        CheckGuestDoctorEnvironment::with_values(
            prepared.case_directory.join("home"),
            prepared.provider_override.clone(),
        );
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let outcome = run_check_guest_doctor(
        prepared.argv.as_slice(),
        prepared.env_word.as_deref(),
        cli_package_directory.as_path(),
        package_root.as_path(),
        &environment,
        prepared.env_pairs.as_slice(),
        &mut stdout,
        &mut stderr,
    );
    let exit_status: i32 = match outcome {
        Ok(()) => 0,
        Err(failure) => {
            writeln!(&mut stderr, "{failure}").expect("the failure line is written");
            1
        }
    };
    return observe_case(
        &prepared,
        exit_status,
        String::from_utf8_lossy(stdout.as_slice()).into_owned(),
        String::from_utf8_lossy(stderr.as_slice()).into_owned(),
        default_log_directory.as_str(),
    );
}

/// Run one captured case through the built executable.
pub fn replay_case_through_binary(test_case: &Value) -> Value {
    let prepared: PreparedCase = prepare_case(test_case);
    assert!(
        !prepared.uses_default_log_directory,
        "binary replay uses an explicit case log folder"
    );
    let cli_package_directory: PathBuf = prepared
        .case_directory
        .join("repo/package/git-policy/cli");
    let default_log_directory: String =
        default_check_guest_doctor_log_directory(cli_package_directory.as_path());
    let outcome: CliOutcome = run_cli_binary(
        prepared.case_directory.as_path(),
        prepared.argv.as_slice(),
        prepared.env_pairs.as_slice(),
    );
    return observe_case(
        &prepared,
        outcome.status,
        outcome.stdout,
        outcome.stderr,
        default_log_directory.as_str(),
    );
}
