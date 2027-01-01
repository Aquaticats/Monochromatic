//! What:
//!     Windows controls that removal clears a planted file or link under ProgramData safely.
//! Why:
//!     An ordinary user can create the data path,
//!     and removal must neither follow a link nor fail because one sits there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Tests for removeDataFolder cleanup behavior on Windows.
//! ```

/// What:
///     `std::os::windows::fs::MetadataExt` adds Windows-only file attribute bits to file metadata.
/// Why:
///     The controls read the reparse-point attribute that marks a planted junction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `fs.lstatSync(path).isSymbolicLink()` on Windows.
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `std::path::{ Path, PathBuf }` are borrowed and owned filesystem paths.
/// Why:
///     The controls build and compare filesystem paths for the planted folder and junction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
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
///     `remove_data_folder_in` is the removal cleanup under test on a disposable base folder.
/// Why:
///     The raised removal calls the same cleanup with ProgramData,
///     while these controls pass a folder of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeDataFolderIn } from './uninstall_files';
/// ```
use super::remove_data_folder_in;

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
///     `remove_data_folder_removes_a_planted_file` proves a user file blocks nothing.
/// Why:
///     Any user may create a file at ProgramData\wfwc,
///     and removal must not stop there and leave everything behind.
#[test]
fn remove_data_folder_removes_a_planted_file() {
    let base: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\{}-remove-planted-file",
        std::process::id()
    ));
    clear_path(base.as_path());
    std::fs::create_dir_all(base.as_path()).expect("create test base");
    let data_path: PathBuf = base.join("wfwc");
    std::fs::write(data_path.as_path(), b"planted file").expect("plant a file at data path");
    remove_data_folder_in(base.as_path()).expect("removal must clear a planted data file");
    let data_exists: bool = data_path.exists();
    clear_path(base.as_path());
    assert!(!data_exists, "the planted data file must be deleted");
}

/// What:
///     `remove_data_folder_removes_a_link_without_following_its_target` proves a junction cannot steer removal.
/// Why:
///     A junction named like the data folder must lose the link and leave its target alone.
#[test]
fn remove_data_folder_removes_a_link_without_following_its_target() {
    let base: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\{}-remove-link",
        std::process::id()
    ));
    clear_path(base.as_path());
    std::fs::create_dir_all(base.as_path()).expect("create test base");
    let data_path: PathBuf = base.join("wfwc");
    let target: PathBuf = base.join("link-target");
    let kept_file: PathBuf = target.join("keep.txt");
    std::fs::create_dir_all(target.as_path()).expect("create link target");
    std::fs::write(kept_file.as_path(), b"keep").expect("write link target file");
    make_junction(data_path.as_path(), target.as_path());
    remove_data_folder_in(base.as_path()).expect("removal must remove a planted junction");
    let data_exists: bool = std::fs::symlink_metadata(data_path.as_path()).is_ok();
    let kept_exists: bool = kept_file.exists();
    clear_path(data_path.as_path());
    clear_path(base.as_path());
    assert!(!data_exists, "the data path junction must be deleted");
    assert!(kept_exists, "a link target must never be deleted");
}
