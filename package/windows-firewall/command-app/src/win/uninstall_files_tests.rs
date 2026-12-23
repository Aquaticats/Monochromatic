//! What:
//!     Windows controls that removal clears a planted file or link under ProgramData safely.
//! Why:
//!     An ordinary user can create the data path or legacy wfwc names,
//!     and removal must neither follow a link nor fail because one sits there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Tests for removeDataFolder cleanup behavior on Windows.
//! ```

/// What:
///     `Path, PathBuf` hold the planted ProgramData paths and the link target folder.
/// Why:
///     The controls build and compare filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::os::windows::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT` identify folders and junctions.
/// Why:
///     The cleanup must delete a planted junction without touching its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Windows file attribute bit masks.
/// ```
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_REPARSE_POINT,
};

/// What:
///     `Command` runs Windows' own `mklink /J` to build a directory junction in the test.
/// Why:
///     The link target must be a real folder created the way an ordinary user could create it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     `remove_data_folder` is the removal cleanup under test.
/// Why:
///     The raised removal calls it to delete the data folder and old wfwc files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeDataFolder } from './uninstall_files';
/// ```
use super::remove_data_folder;

/// What:
///     `clear_path` removes a test folder,
///     file or link before and after a control.
/// Why:
///     Each control starts with no planted path and leaves the throwaway machine clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearPath(path: string): void
/// ```
fn clear_path(path: &Path) {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return;
    };
    let attributes = metadata.file_attributes();
    if (attributes & FILE_ATTRIBUTE_DIRECTORY.0) != 0 {
        if (attributes & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0 {
            let _ = std::fs::remove_dir(path);
        } else {
            let _ = std::fs::remove_dir_all(path);
        }
    } else {
        let _ = std::fs::remove_file(path);
    }
}

/// What:
///     `make_junction` makes a Windows directory junction from `link` to `target`.
/// Why:
///     A planted junction must be removed itself while the folder it names stays intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeJunction(link: string, target: string): void
/// ```
fn make_junction(
    link: &Path,
    target: &Path,
) {
    let output = Command::new("cmd")
        .args([
            "/C",
            "mklink",
            "/J",
            link.to_string_lossy().as_ref(),
            target.to_string_lossy().as_ref(),
        ])
        .output()
        .expect("run mklink");
    assert!(
        output.status.success(),
        "mklink /J must make the test junction: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// What:
///     `remove_data_folder_removes_a_planted_file_and_legacy_files` proves a user file blocks nothing.
/// Why:
///     Before the fix a file at ProgramData\wfwc made remove_data_folder fail and leave everything behind.
#[test]
fn remove_data_folder_removes_a_planted_file_and_legacy_files() {
    let data_path: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc");
    let legacy: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc-kept-answers.json");
    clear_path(data_path.as_path());
    clear_path(legacy.as_path());
    std::fs::write(data_path.as_path(), b"planted file").expect("plant a file at data path");
    std::fs::write(legacy.as_path(), b"planted legacy file").expect("plant a legacy file");
    remove_data_folder().expect("removal must clear a planted data file and legacy file");
    let data_exists: bool = data_path.exists();
    let legacy_exists: bool = legacy.exists();
    assert!(!data_exists, "the planted data file must be deleted");
    assert!(!legacy_exists, "the planted legacy file must be deleted");
}

/// What:
///     `remove_data_folder_removes_a_link_without_following_its_target` proves a junction cannot steer removal.
/// Why:
///     A junction named like the data folder or a legacy file must lose the link and leave its target alone.
#[test]
fn remove_data_folder_removes_a_link_without_following_its_target() {
    let data_path: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc");
    let legacy: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc-kept-answers.json");
    let target: PathBuf = PathBuf::from(r"C:\wfwc-review-tests\removal-link-target");
    let kept_file: PathBuf = target.join("keep.txt");
    clear_path(data_path.as_path());
    clear_path(legacy.as_path());
    clear_path(target.as_path());
    std::fs::create_dir_all(target.as_path()).expect("create link target");
    std::fs::write(kept_file.as_path(), b"keep").expect("write link target file");
    make_junction(data_path.as_path(), target.as_path());
    make_junction(legacy.as_path(), target.as_path());
    remove_data_folder().expect("removal must remove planted junctions");
    let data_exists: bool = std::fs::symlink_metadata(data_path.as_path()).is_ok();
    let legacy_exists: bool = std::fs::symlink_metadata(legacy.as_path()).is_ok();
    let kept_exists: bool = kept_file.exists();
    clear_path(data_path.as_path());
    clear_path(legacy.as_path());
    clear_path(target.as_path());
    assert!(!data_exists, "the data path junction must be deleted");
    assert!(!legacy_exists, "the legacy path junction must be deleted");
    assert!(kept_exists, "a link target must never be deleted");
}
