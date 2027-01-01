//! What:
//!  Controls of the device's folder:
//!  a folder a fresh boot does not have yet is made at its designed mode,
//!  a path another account owns is refused in words rather than taken,
//!  and the three names the design gives the folder are the ones it uses.
//! Why:
//!  The claim,
//! the mark and the budget share one folder,
//!  and the folder's proof is what stops a pass acting inside something another account made
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "The records",
//!  and veto entry V6).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = SweepsFolder.at(fixture, process.getuid()); folder.prepare();
//! ```

use super::{
    PASS_MARK_MODE,
    PASS_MARK_NAME,
    PASS_MARK_TEXT,
    RUN_CLAIM_PREFIX,
    SWEEPS_FOLDER,
    SWEEPS_FOLDER_MODE,
    SweepsFolder,
    WAITING_REQUEST_MARK_NAME,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};

/// The account this test runs as,
/// which is the owner a fixture folder has.
fn owner() -> u32 {
    return rustix::process::geteuid().as_raw();
}

/// The three names the design gives the folder are the ones this build uses.
#[test]
fn the_designed_names_are_the_ones_this_build_uses() {
    assert_eq!(SWEEPS_FOLDER, "/run/git-worktree-clone-mount-sweeps");
    assert_eq!(RUN_CLAIM_PREFIX, "run");
    assert_eq!(PASS_MARK_NAME, "another-pass-is-due");
    assert_eq!(WAITING_REQUEST_MARK_NAME, "a-waiting-request-is-due");
    assert_eq!(PASS_MARK_TEXT, "v1");
    assert_eq!(SWEEPS_FOLDER_MODE, 0o755);
    assert_eq!(PASS_MARK_MODE, 0o644);
}

/// A folder a fresh boot does not have is made at its designed mode.
#[test]
fn a_folder_a_fresh_boot_lacks_is_made_at_its_mode() {
    let root: std::path::PathBuf = fixture("sweeps-folder-fresh");
    let folder: SweepsFolder = SweepsFolder::at(root.join("run").join("sweeps"), owner());
    folder.prepare().expect("a folder this account may make");
    let facts: std::fs::Metadata =
        std::fs::metadata(folder.directory()).expect("the folder that was made");
    assert!(facts.is_dir(), "the folder is a directory");
    assert_eq!(facts.permissions().mode() & 0o7777, SWEEPS_FOLDER_MODE);
    assert_eq!(facts.uid(), owner());
    assert_eq!(
        folder.pass_mark_path(),
        folder.directory().join(PASS_MARK_NAME)
    );
    assert_eq!(
        folder.waiting_request_mark_path(),
        folder.directory().join(WAITING_REQUEST_MARK_NAME)
    );
    assert_eq!(
        folder.run_claim_file(3),
        folder.directory().join(format!("{RUN_CLAIM_PREFIX}.3"))
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A folder another account owns is refused in words,
/// and the refusal says what cannot be used and why.
#[test]
fn a_folder_another_account_owns_is_refused_in_words() {
    let root: std::path::PathBuf = fixture("sweeps-folder-owner");
    let directory: std::path::PathBuf = root.join("sweeps");
    std::fs::create_dir_all(directory.as_path()).expect("the fixture folder");
    // An inherited setgid bit and the process mask both affect a fresh directory.
    // Compare all the mode bits with the fixture before the refusal.
    let before: std::fs::Metadata =
        std::fs::metadata(directory.as_path()).expect("the newly created folder");
    // The proof is asked for an owner this account is not, which is the state a folder another account made leaves.
    let folder: SweepsFolder = SweepsFolder::at(directory.clone(), owner() + 1);
    let refusal: String = folder.prepare().expect_err("another account's folder");
    assert!(
        refusal.contains("is owned by user"),
        "the refusal names the owner it found: {refusal}"
    );
    assert!(
        refusal.contains(directory.to_string_lossy().as_ref()),
        "the refusal names the folder: {refusal}"
    );
    let after: std::fs::Metadata =
        std::fs::metadata(directory.as_path()).expect("the folder that was refused");
    assert_eq!(after.ino(), before.ino(), "the original directory remains");
    assert_eq!(after.uid(), before.uid(), "the owner stays the same");
    assert_eq!(
        after.mode(),
        before.mode(),
        "the refused folder keeps the mode it was made with"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
