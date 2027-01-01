//! Windows tests for replacing the install marker without deleting it first.

use crate::takeover_rollback_files::restore_binaries;
use crate::win::takeover_files_windows::{
    mark_rollback_in_progress,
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

/// With a marker that cannot be written,
/// putting the older program back still happens.
#[test]
fn marker_write_failure_does_not_stop_the_older_program_returning() {
    let folder: PathBuf = test_folder("marker-blocked-restore");
    let blocked: PathBuf = folder.join(format!(
        "{}.new",
        wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE
    ));
    std::fs::create_dir(blocked.as_path()).expect("the marker temporary path is blocked");
    assert!(
        write_layout_marker(folder.as_path()).is_err(),
        "the blocked marker cannot be written"
    );
    std::fs::write(folder.join("wfwc-svc.exe"), b"new")
        .expect("the new service program is written");
    std::fs::write(folder.join("wfwc-svc.exe.older-wfwc"), b"old")
        .expect("the kept older service program is written");
    mark_rollback_in_progress(folder.as_path());
    restore_binaries(folder.as_path(), false, false, false)
        .expect("the older programs come back despite the blocked marker");
    assert_eq!(
        std::fs::read(folder.join("wfwc-svc.exe")).expect("the active service program is read"),
        b"old"
    );
    let _ = std::fs::remove_dir_all(folder);
}
