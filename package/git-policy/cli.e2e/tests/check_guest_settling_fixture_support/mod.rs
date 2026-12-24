//! Shared support for replaying the captured settling-command cases.
//!
//! Each case gets its own disposable mirror,
//! package root,
//! stand-in links,
//! answers and clean environment;
//! the real library entry runs with the shared supervisor and the native stand-in binary.

/// The machine records a driver called as a library reads.
#[path = "../machine_records_of_a_case/a_library_call_reads_this_cases_machine_records.rs"]
mod machine_records;

use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_e2e::check_guest_settling_environment::CheckGuestSettlingEnvironment;
use serde_json::Value;
use std::fs::{
    self,
    OpenOptions,
};
use std::io::Write;
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};

/// The fixture file holding the captured cases.
pub fn fixture_path() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/guest-settling-command/cases.json");
}

/// Read the captured cases as JSON objects.
pub fn fixture_cases() -> Vec<Value> {
    let text: String = fs::read_to_string(fixture_path()).expect("fixture cases are readable");
    let document: Value = serde_json::from_str(text.as_str()).expect("fixture cases are JSON");
    return document["cases"]
        .as_array()
        .expect("fixture cases are an array")
        .clone();
}

/// Make one disposable scratch directory under the package's target folder.
fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/check-guest-settling-cases");
    fs::create_dir_all(base.as_path()).expect("the case scratch root is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("the case scratch directory is made");
}

/// Write one file with an explicit mode,
/// creating mode-700 parents.
fn write_file_mode(
    case_dir: &Path,
    path: &Path,
    text: &str,
    mode: u32,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the parent directory is made");
        let mut current: PathBuf = parent.to_path_buf();
        while current != case_dir {
            if current.is_dir() {
                fs::set_permissions(current.as_path(), fs::Permissions::from_mode(0o700))
                    .expect("the parent directory mode is set");
            }
            match current.parent() {
                Some(next) => current = next.to_path_buf(),
                None => break,
            }
        }
    }
    let mut file: fs::File = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(mode)
        .open(path)
        .expect("the case file opens");
    file.write_all(text.as_bytes())
        .expect("the case file is written");
}

/// Replace the `<case>` placeholder in one input string.
fn materialize_text(
    text: &str,
    case_dir: &Path,
) -> String {
    return text.replace("<case>", case_dir.to_string_lossy().as_ref());
}

/// Install the native stand-in links named `node`,
/// `mvm` and `tar`.
fn install_standins(case_dir: &Path) -> PathBuf {
    let bin: PathBuf = case_dir.join("bin");
    fs::create_dir_all(bin.as_path()).expect("the stand-in folder is made");
    fs::set_permissions(bin.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the stand-in folder mode is set");
    let target: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_check_guest_settling_stand_in"));
    for name in ["node", "mvm", "tar"] {
        symlink(target.as_path(), bin.join(name)).expect("the stand-in link is made");
    }
    return bin;
}

/// Whether one snapshot entry name is a directory.
fn is_directory_entry(name: &str) -> bool {
    return matches!(
        name,
        ".config" | "e2e" | "layout-allow-list" | "layout-placement" | "src" | "fixtures" | "data"
    );
}

/// Make the disposable package root with placeholder snapshot entries.
fn create_package_root(case_dir: &Path) -> PathBuf {
    let package_root: PathBuf = case_dir.join("repo/package");
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry: PathBuf = package_root.join(crate_entries.crate_folder).join(name);
            if is_directory_entry(name) {
                fs::create_dir_all(entry.as_path()).expect("the snapshot directory is made");
                continue;
            }
            if let Some(parent) = entry.parent() {
                fs::create_dir_all(parent).expect("the snapshot parent is made");
            }
            fs::write(entry.as_path(), "placeholder\n").expect("the snapshot file is written");
        }
    }
    return package_root;
}

/// Write the case's seed files with owner-only modes.
fn write_seed_files(
    case_dir: &Path,
    files: &Value,
) {
    let Some(members) = files.as_object() else {
        return;
    };
    for (relative, content) in members {
        let Some(text) = content.as_str() else {
            continue;
        };
        write_file_mode(case_dir, &case_dir.join(relative), text, 0o600);
    }
}

/// Write the case's scripted answers.
fn write_answers(
    case_dir: &Path,
    answers: &Value,
) {
    let text: String = serde_json::to_string(answers).expect("answers serialize");
    write_file_mode(
        case_dir,
        &case_dir.join("answers.json"),
        text.as_str(),
        0o600,
    );
}

/// Build the child environment and typed driver environment for one case.
fn case_environments(
    case_dir: &Path,
    bin: &Path,
    env_value: &Value,
) -> (CheckGuestSettlingEnvironment, Vec<(String, String)>) {
    let mut child: Vec<(String, String)> = vec![
        (String::from("PATH"), bin.to_string_lossy().into_owned()),
        (
            String::from("HOME"),
            case_dir.join("home").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_RUNTIME_DIR"),
            case_dir.join("runtime").to_string_lossy().into_owned(),
        ),
        (
            String::from("TMPDIR"),
            case_dir.join("tmp").to_string_lossy().into_owned(),
        ),
        (String::from("LANG"), String::from("C")),
        (String::from("LC_ALL"), String::from("C")),
        (
            String::from("CHECK_GUEST_SETTLING_CASE"),
            case_dir.to_string_lossy().into_owned(),
        ),
    ];
    let mut backend_word: Option<String> = None;
    let mut provider_records_dir: Option<String> = None;
    if let Some(members) = env_value.as_object() {
        for (key, value) in members {
            let Some(text) = value.as_str() else {
                continue;
            };
            let materialized: String = materialize_text(text, case_dir);
            child.push((key.clone(), materialized.clone()));
            if key == "MVM_BACKEND" {
                backend_word = Some(materialized.clone());
            }
            if key == "MVM_PROVIDER_RECORDS_DIR" {
                provider_records_dir = Some(materialized);
            }
        }
    }
    machine_records::a_library_call_reads_this_cases_machine_records(
        case_dir.join("home").as_path(),
        provider_records_dir.as_deref(),
    );
    let environment: CheckGuestSettlingEnvironment = CheckGuestSettlingEnvironment {
        backend_word,
        provider_records_dir,
        home: Some(case_dir.join("home")),
    };
    return (environment, child);
}

mod check_guest_settling_fixture_record;
pub use check_guest_settling_fixture_record::run_fixture_case;
