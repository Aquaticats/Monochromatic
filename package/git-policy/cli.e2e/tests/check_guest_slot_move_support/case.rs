//! What:
//!  Disposable case folders,
//!  stand-ins,
//!  answers and wrapper snapshot trees.
//! Why:
//!  Every captured case needs its own isolated work area with inert programs on a fixed PATH,
//!  and only the captured paths may appear in a normalized result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const caseDir = mkdtemp(...);
//! writeStandInMvm(caseDir); writeAnswers(caseDir, answers);
//! ```

/// The machine records a driver called as a library reads.
#[path = "../machine_records_of_a_case/a_library_call_reads_this_cases_machine_records.rs"]
mod machine_records;

use super::fixture_io::{
    materialize,
    object_of,
};
use git_policy_cli_e2e::check_guest_slot_move_backend::CheckGuestSlotMoveEnvironment;
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use serde_json::Value;
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
    write,
};
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};

/// The sample Rust source stored as a fixture so its bytes stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('sample_crate_source.rs.fixture', 'utf8');
/// ```
pub const SAMPLE_RUST_FIXTURE: &str = include_str!("sample_crate_source.rs.fixture");

/// The sample manifest source stored as a fixture so its bytes stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('Cargo.toml.fixture', 'utf8');
/// ```
pub const SAMPLE_MANIFEST_FIXTURE: &str = include_str!("Cargo.toml.fixture");

/// Make one disposable case folder under this crate's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtempSync(join(packageTarget, 'slot-state-case-'));
/// ```
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("check-guest-slot-move-tests");
    create_dir_all(base.as_path()).expect("scratch base is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}

/// Make one owner-only folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(path, { recursive: true, mode: 0o700 });
/// ```
pub fn make_private_folder(path: &Path) {
    create_dir_all(path).expect("private folder is made");
    set_permissions(path, Permissions::from_mode(0o700)).expect("private folder mode is set");
}

/// Materialize one input string with its placeholders replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceStrings(replaceStrings(text, '<case>', caseDir), '<repo>', repoRoot);
/// ```
pub fn materialized_text(
    value: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> String {
    let replaced: Value = materialize(value, case_dir, repo_root);
    return replaced.as_str().unwrap_or("").to_owned();
}

/// Materialize the package snapshot tree with the sample Rust and manifest sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const crate of CRATE_ENTRIES) for (const name of crate.names) { ... }
/// ```
fn materialize_package_root(case_dir: &Path) {
    let package_root: PathBuf = case_dir.join("package-root");
    for crate_entries in CRATE_ENTRIES {
        let crate_root: PathBuf = package_root.join(crate_entries.crate_folder);
        for name in crate_entries.names {
            let target: PathBuf = crate_root.join(name);
            let is_subject_manifest: bool =
                crate_entries.crate_folder == "git-policy/cli" && *name == "Cargo.toml";
            let is_subject_source: bool =
                crate_entries.crate_folder == "git-policy/cli" && *name == "src";
            if is_subject_manifest {
                create_dir_all(crate_root.as_path()).expect("crate folder is made");
                write(target.as_path(), SAMPLE_MANIFEST_FIXTURE.as_bytes())
                    .expect("sample manifest is written");
                set_permissions(target, Permissions::from_mode(0o644))
                    .expect("sample manifest mode is set");
                continue;
            }
            if is_subject_source {
                create_dir_all(target.as_path()).expect("source folder is made");
                let library: PathBuf = target.join("lib.rs");
                write(library.as_path(), SAMPLE_RUST_FIXTURE.as_bytes())
                    .expect("sample Rust source is written");
                set_permissions(library, Permissions::from_mode(0o644))
                    .expect("sample Rust source mode is set");
                let link: PathBuf = target.join("relative-link.rs");
                symlink("lib.rs", link.as_path()).expect("relative source link is made");
                continue;
            }
            create_dir_all(target.as_path()).expect("snapshot entry folder is made");
        }
    }
}

/// Prepare one case folder with directories,
/// stand-ins,
/// answers,
/// records and snapshot tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(caseDir, 'bin')); writeStandIns(caseDir); writeAnswers(caseDir, input.answers);
/// if (input.precreateLogs) mkdirSync(join(caseDir, 'logs'), { mode: 0o700 });
/// ```
pub fn prepare_case(
    input: &Value,
    case_dir: &Path,
    repo_root: &Path,
) {
    for folder in ["bin", "standins", "home", "runtime", "tmp"] {
        make_private_folder(case_dir.join(folder).as_path());
    }
    let stand_in: &str = env!("CARGO_BIN_EXE_check_guest_slot_move_stand_in");
    for program in ["mvm", "node", "tar"] {
        let link: PathBuf = case_dir.join("bin").join(program);
        symlink(stand_in, link.as_path()).expect("stand-in link is made");
        let answers: Value = match input["answers"].get(program) {
            Some(found) => materialize(found, case_dir, repo_root),
            None => Value::Array(Vec::new()),
        };
        let answers_path: PathBuf = case_dir
            .join("standins")
            .join(format!("{program}.json"));
        let text: String = format!(
            "{}\n",
            serde_json::to_string(&answers).expect("answers serialize")
        );
        write(answers_path.as_path(), text.as_bytes()).expect("answers are written");
    }
    if let Some(records) = input.get("providerRecords").and_then(Value::as_object) {
        let records_folder: PathBuf = case_dir.join("provider-records");
        make_private_folder(records_folder.as_path());
        for (record_name, provider) in records {
            let content: Value = object_of(vec![("provider", provider.clone())]);
            let path: PathBuf = records_folder.join(format!("{record_name}.json"));
            let text: String = format!(
                "{}\n",
                serde_json::to_string(&content).expect("provider record serializes")
            );
            write(path.as_path(), text.as_bytes()).expect("provider record is written");
        }
    }
    materialize_package_root(case_dir);
    if input
        .get("precreateLogs")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        make_private_folder(case_dir.join("logs").as_path());
    }
}

/// Build the complete child environment one case's commands receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { PATH: caseBin, HOME, XDG_RUNTIME_DIR, TMPDIR, CHECK_GUEST_SLOT_MOVE_STANDIN_DIR: caseDir, ...input.env };
/// ```
pub fn environment_variables(
    input: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Vec<(String, String)> {
    let mut variables: Vec<(String, String)> = vec![
        (
            String::from("PATH"),
            case_dir.join("bin").to_string_lossy().into_owned(),
        ),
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
        (
            String::from("CHECK_GUEST_SLOT_MOVE_STANDIN_DIR"),
            case_dir.to_string_lossy().into_owned(),
        ),
    ];
    if let Some(given) = input.get("env").and_then(Value::as_object) {
        for (key, value) in given {
            variables.push((
                key.clone(),
                materialized_text(value, case_dir, repo_root),
            ));
        }
    }
    return variables;
}

/// Read one named value from the case's captured environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input.env[key];
/// ```
fn environment_value(
    input: &Value,
    key: &str,
    case_dir: &Path,
    repo_root: &Path,
) -> Option<String> {
    let value: &Value = input.get("env")?.get(key)?;
    return Some(materialized_text(value, case_dir, repo_root));
}

/// Build the driver environment record for one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { home, backendEnvWord, providerRecordsOverride, packageRoot };
/// ```
pub fn driver_environment(
    input: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> CheckGuestSlotMoveEnvironment {
    let records: Option<String> =
        environment_value(input, "MVM_PROVIDER_RECORDS_DIR", case_dir, repo_root);
    machine_records::a_library_call_reads_this_cases_machine_records(
        case_dir.join("home").as_path(),
        records.as_deref(),
    );
    return CheckGuestSlotMoveEnvironment {
        home: case_dir.join("home"),
        backend_env_word: environment_value(input, "MVM_BACKEND", case_dir, repo_root),
        provider_records_override: records,
        package_root: case_dir.join("package-root"),
    };
}
