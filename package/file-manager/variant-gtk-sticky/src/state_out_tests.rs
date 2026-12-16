// Unit tests for `crate::state_out` error paths. Exempt from require-rustdoc/max-lines because the
// file name ends in `_tests.rs`.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

use super::publish_state;

/// Creates a fresh directory under the build directory's test scratch folder.
/// Why:
///  fixtures stay out of the system temporary directory (`AGENTS.md` rule `XTD`).
fn scratch_directory(tag: &str) -> PathBuf {
    let executable = std::env::current_exe().expect("current test executable");
    let target = executable
        .ancestors()
        .nth(3)
        .expect("target directory above the test executable")
        .to_path_buf();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let dir = target
        .join("test-scratch")
        .join(format!("state-out-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create state-out fixture");
    return dir;
}

/// Returns every entry name directly under `dir`,
///  sorted for stable comparison.
fn entry_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read fixture directory")
        .map(|entry| {
            return entry
                .expect("directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    names.sort();
    return names;
}

/// Builds the sibling temporary path the writer uses,
///  by concatenating the suffix onto the destination's bytes,
///  instead of treating the destination as a directory component.
fn temp_path_for(destination: &Path) -> PathBuf {
    let mut temp = destination.as_os_str().to_os_string();
    temp.push(".tmp");
    return PathBuf::from(temp);
}

#[test]
fn failed_rename_removes_the_temp_file() {
    let dir = scratch_directory("failed-rename");
    let destination = dir.join("state.json");
    fs::create_dir(&destination).expect("destination directory occupies state path");
    let temp = temp_path_for(&destination);

    publish_state(&destination, &temp, "{}\n");

    assert_eq!(entry_names(&dir), vec!["state.json".to_owned()]);
    fs::remove_dir_all(&dir).expect("remove fixture directory");
}

#[test]
fn successful_publish_leaves_only_the_destination() {
    let dir = scratch_directory("success");
    let destination = dir.join("state.json");
    let temp = temp_path_for(&destination);

    publish_state(&destination, &temp, "{}\n");

    assert_eq!(entry_names(&dir), vec!["state.json".to_owned()]);
    assert_eq!(
        fs::read_to_string(&destination).expect("read published state"),
        "{}\n"
    );
    fs::remove_dir_all(&dir).expect("remove fixture directory");
}
