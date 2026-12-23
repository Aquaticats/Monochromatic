//! Windows tests for replacing the install marker without deleting it first.

use crate::win::takeover_files_windows::{
    read_layout_marker,
    write_final_layout_marker,
    write_layout_marker,
};
use std::path::{
    Path,
    PathBuf,
};

/// Makes an empty test folder beside the test program,
/// never in the system temporary folder.
fn test_folder(name: &str) -> PathBuf {
    let program: PathBuf = std::env::current_exe().expect("the test program has a path");
    let parent: &Path = program.parent().expect("a program is inside a folder");
    let folder: PathBuf = parent
        .join("test-files")
        .join("service-app-takeover-files")
        .join(name);
    if folder.exists() {
        std::fs::remove_dir_all(&folder).expect("the old test folder is removed");
    }
    std::fs::create_dir_all(&folder).expect("the test folder is made");
    return folder;
}

#[test]
fn marker_replacement_keeps_one_marker_and_no_temporary_file() {
    let folder: PathBuf = test_folder("replace-marker");
    write_layout_marker(folder.as_path()).expect("take-over marker written");
    assert_eq!(
        read_layout_marker(folder.as_path()),
        wfwc_rule_core::InstallMarker::TakingOver
    );
    write_final_layout_marker(folder.as_path())
        .expect("final marker replaces the take-over marker");
    assert_eq!(
        read_layout_marker(folder.as_path()),
        wfwc_rule_core::InstallMarker::Final
    );
    assert!(
        folder
            .join(wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE)
            .is_file()
    );
    assert!(
        !folder
            .join(format!(
                "{}.new",
                wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE
            ))
            .exists()
    );
    write_layout_marker(folder.as_path()).expect("take-over marker replaces the final marker");
    assert_eq!(
        read_layout_marker(folder.as_path()),
        wfwc_rule_core::InstallMarker::TakingOver
    );
    let _ = std::fs::remove_dir_all(folder);
}
