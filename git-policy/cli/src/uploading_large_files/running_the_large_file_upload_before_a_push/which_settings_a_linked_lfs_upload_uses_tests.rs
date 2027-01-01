//! A private copy readable by the wrapper can be refused to Git.
//! Check both upload paths before allowing a child to leave the linked checkout.

use super::{
    PushGit,
    RepoLayout,
    SETTINGS,
    pin_upload,
    pin_upload_awaiting,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use std::ffi::OsString;
use std::path::PathBuf;

/// Both applications see the same file.
/// Only the executable used by the Git child changes.
/// A refused read or a failed start keeps the original checkout.
fn check_reader(
    executable: &str,
    can_read: bool,
) {
    let root = fixture("private-lfs-reader");
    let worktree_root = root.join("linked");
    std::fs::create_dir(&worktree_root).expect("linked folder");
    git(&root, &["init", "--quiet", "--initial-branch=main"]);
    let common_dir = root.join(".git");
    let location = RepoLayout {
        git_dir: common_dir.join("worktrees/linked"),
        common_dir: common_dir.clone(),
        worktree_root: worktree_root.clone(),
        prefix: Vec::new(),
        object_format: ObjectFormat::Sha1,
    };
    let linked = PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from(executable),
        cwd: worktree_root,
        lfs: true,
        environment: vec![
            (OsString::from("HOME"), root.join("home").into_os_string()),
            (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
            (
                OsString::from("GIT_CONFIG_GLOBAL"),
                OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
            ),
        ],
    };
    let mut candidate = linked.clone();
    candidate.cwd = common_dir;
    const CONTENT: &[u8] = b"[lfs]\nurl = https://example.invalid/fixed\n";
    for folder in [&root, &linked.cwd] {
        std::fs::write(folder.join(SETTINGS), CONTENT).expect("fixture settings");
    }

    let direct = pin_upload(&linked, Some(&candidate), Some(&location));
    let service = run_on_runtime(pin_upload_awaiting(
        &linked,
        Some(&candidate),
        Some(&location),
    ))
    .expect("the service can run");
    let choices = [direct.is_some(), service.is_some()];
    for copy in [direct, service].into_iter().flatten() {
        let private = copy._directory.path().to_path_buf();
        assert_eq!(
            std::fs::read(private.join(SETTINGS)).expect("private file"),
            CONTENT
        );
        drop(copy);
        assert!(!private.exists(), "release the scratch checkout after use");
    }
    assert_eq!(
        std::fs::read(linked.cwd.join(SETTINGS)).expect("linked file"),
        CONTENT
    );
    remove(&root);
    assert_eq!(
        choices,
        [can_read, can_read],
        "direct and service with {executable}"
    );
}

#[test]
fn a_readable_copy_lets_the_upload_release_the_linked_checkout() {
    check_reader("/usr/bin/git", true);
}

#[test]
fn a_refused_git_read_keeps_the_upload_in_the_linked_checkout() {
    check_reader("/usr/bin/false", false);
}

#[test]
fn an_unstarted_reader_keeps_the_upload_in_the_linked_checkout() {
    check_reader("/no-such-program/fixture-git", false);
}
