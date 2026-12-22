//! Disposable case directories,
//! native stand-in links and tiny snapshot package root.

use super::{
    SAMPLE_LIBRARY,
    SAMPLE_MANIFEST,
    object_of,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};

/// Create a directory tree and set its final mode to owner-only.
pub fn make_owner_only_directory(path: &Path) {
    fs::create_dir_all(path).expect("the owner-only folder is created");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("the owner-only folder mode is set");
}

/// Install one symlink to the native stand-in under a program name.
pub fn install_stand_in_link(
    bin_directory: &Path,
    program: &str,
) {
    let link_path: PathBuf = bin_directory.join(program);
    let stand_in: &str = env!("CARGO_BIN_EXE_check_guest_doctor_stand_in");
    symlink(stand_in, link_path.as_path())
        .expect("the native stand-in link is created");
}

/// Install the three program names in one case folder.
pub fn install_stand_ins(case_directory: &Path) {
    let bin_directory: PathBuf = case_directory.join("bin");
    fs::create_dir_all(bin_directory.as_path()).expect("the stand-in bin folder exists");
    for program in ["mvm", "node", "tar"] {
        install_stand_in_link(bin_directory.as_path(), program);
    }
}

/// Write one case's scripted stand-in answers.
pub fn write_stand_in_config(
    case_directory: &Path,
    answers: &Value,
) {
    let config: Value = object_of(vec![("answers", answers.clone())]);
    let text: String = format!(
        "{}\n",
        serde_json::to_string(&config).expect("the stand-in config serializes")
    );
    fs::write(case_directory.join("standin.json"), text)
        .expect("the stand-in config is written");
}

/// Prepare the home,
/// runtime,
/// temporary and bin folders of one case.
pub fn prepare_case_directories(case_directory: &Path) {
    fs::create_dir_all(case_directory.join("home")).expect("the case home exists");
    make_owner_only_directory(case_directory.join("runtime").as_path());
    fs::create_dir_all(case_directory.join("tmp")).expect("the case temporary folder exists");
    install_stand_ins(case_directory);
}

/// Build the fixed child environment for one case.
pub fn case_environment(case_directory: &Path) -> Vec<(String, String)> {
    let bin_text: String = case_directory.join("bin").to_string_lossy().into_owned();
    let case_text: String = case_directory.to_string_lossy().into_owned();
    return vec![
        (String::from("PATH"), bin_text),
        (
            String::from("HOME"),
            case_directory.join("home").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_RUNTIME_DIR"),
            case_directory.join("runtime").to_string_lossy().into_owned(),
        ),
        (
            String::from("TMPDIR"),
            case_directory.join("tmp").to_string_lossy().into_owned(),
        ),
        (String::from("LANG"), String::from("C")),
        (String::from("LC_ALL"), String::from("C")),
        (
            String::from("CHECK_GUEST_DOCTOR_STAND_IN_DIR"),
            case_text,
        ),
    ];
}

/// Write the optional virtual provider record of one case.
pub fn write_provider_record(
    case_directory: &Path,
    record: &Value,
) {
    if record.is_null() {
        return;
    }
    let name: &str = record["name"].as_str().expect("provider record name");
    let text: &str = record["text"].as_str().expect("provider record text");
    let location: &str = record["location"].as_str().expect("provider record location");
    let folder: PathBuf = if location == "override" {
        case_directory.join("provider-records")
    } else {
        case_directory
            .join("home")
            .join(".local")
            .join("share")
            .join("mvm")
            .join("provider-records")
    };
    fs::create_dir_all(folder.as_path()).expect("the provider records folder exists");
    fs::write(folder.join(format!("{name}.json")), text)
        .expect("the provider record is written");
}

/// Materialize a tiny package root holding every snapshot entry.
pub fn tiny_package_root(case_directory: &Path) -> PathBuf {
    let root: PathBuf = case_directory.join("package-root");
    for crate_entry in CRATE_ENTRIES {
        for name in crate_entry.names {
            let entry_path: PathBuf = root.join(crate_entry.crate_folder).join(name);
            if crate_entry.crate_folder == "git-policy/cli" && *name == "Cargo.toml" {
                fs::create_dir_all(root.join("git-policy/cli"))
                    .expect("the wrapper crate folder exists");
                fs::write(entry_path.as_path(), SAMPLE_MANIFEST.as_bytes())
                    .expect("the sample manifest is written");
            } else if crate_entry.crate_folder == "git-policy/cli" && *name == "src" {
                fs::create_dir_all(entry_path.as_path())
                    .expect("the wrapper source folder exists");
                fs::write(entry_path.join("lib.rs"), SAMPLE_LIBRARY.as_bytes())
                    .expect("the sample library is written");
            } else {
                if let Some(parent) = entry_path.parent() {
                    fs::create_dir_all(parent).expect("the snapshot entry parent exists");
                }
                fs::write(entry_path.as_path(), b"source\n")
                    .expect("the placeholder snapshot entry is written");
            }
        }
    }
    return root;
}
