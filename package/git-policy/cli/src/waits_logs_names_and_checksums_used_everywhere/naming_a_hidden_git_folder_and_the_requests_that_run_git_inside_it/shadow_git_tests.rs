//! Controls for shadow requests and removal.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;

/// The shadow path derives from the common directory and the transaction ID.
#[test]
fn shadow_paths_derive_from_the_id() {
    assert_eq!(
        shadow_repository_path(Path::new("/repo/.git"), "0b6c"),
        PathBuf::from("/repo/.git/monochromatic-git-policy-cli/shadow/0b6c")
    );
}

/// Shadow requests select the shadow,
///  disable hooks and remove redirecting variables.
#[test]
fn shadow_requests_select_only_the_shadow() {
    let request: GitRequest =
        shadow_request(Path::new("/s"), Path::new("/cwd"), &["rev-parse", "HEAD"]);
    assert_eq!(
        request.arguments,
        vec![
            OsString::from("--git-dir=/s"),
            OsString::from("-c"),
            OsString::from("core.hooksPath=/s/no-hooks"),
            OsString::from("rev-parse"),
            OsString::from("HEAD"),
        ]
    );
    assert!(request.without_prefix);
    assert_eq!(request.cwd, PathBuf::from("/cwd"));
    assert_eq!(
        request.unset,
        vec![
            OsString::from("GIT_DIR"),
            OsString::from("GIT_WORK_TREE"),
            OsString::from("GIT_COMMON_DIR"),
            OsString::from("GIT_OBJECT_DIRECTORY"),
            OsString::from("GIT_INDEX_FILE"),
        ]
    );
}

/// What:
///  The `--git-dir=` option keeps the shadow path's own bytes.
/// Why:
///   A shadow lives under the repository's Git directory,
///  whose name may hold bytes that are not UTF-8;
///  a spelling of it names a directory that does not exist,
///  and Git answers "not a git repository".
#[test]
fn the_git_directory_option_keeps_a_path_that_is_not_text() {
    use std::os::unix::ffi::OsStrExt;
    let shadow: &Path = Path::new(std::ffi::OsStr::from_bytes(b"/repos/na\xefve/.git/shadow"));
    let mut expected: Vec<u8> = b"--git-dir=".to_vec();
    expected.extend_from_slice(b"/repos/na\xefve/.git/shadow");
    let option: OsString = git_dir_option(shadow);
    assert_eq!(
        option.as_os_str().as_bytes(),
        expected.as_slice(),
        "the option is the prefix and the path's bytes"
    );
}

/// A redirecting variable in the overlay does not reach a shadow command.
#[test]
fn shadow_commands_ignore_redirects() {
    let root: PathBuf = fixture("shadow-git-redirect");
    let real: PathBuf = repository(root.as_path(), "real");
    let shadow_parent: PathBuf = repository(root.as_path(), "shadow-work");
    git(
        shadow_parent.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=shadow only",
        ],
    );
    let shadow: PathBuf = shadow_parent.join(".git");
    let mut context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext::for_a_control_fixture();
    context.overlay.push((
        OsString::from("GIT_DIR"),
        real.join(".git").into_os_string(),
    ));
    let output: GitOutput = run_git_checked(
        &context,
        &shadow_request(
            shadow.as_path(),
            shadow.as_path(),
            &["log", "-1", "--format=%s"],
        ),
    )
    .expect("shadow log");
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        "shadow only\n"
    );
    remove(root.as_path());
}

/// Removal deletes the whole shadow and tolerates an absent one.
#[test]
fn shadows_are_removed_whole() {
    let root: PathBuf = fixture("shadow-git-remove");
    let shadow: PathBuf = root
        .join("monochromatic-git-policy-cli")
        .join("shadow")
        .join("0b6c");
    std::fs::create_dir_all(shadow.join("objects")).expect("shadow");
    std::fs::write(shadow.join("objects").join("x"), b"x").expect("object");
    remove_shadow_repository(shadow.as_path()).expect("removed");
    assert!(!shadow.exists());
    remove_shadow_repository(shadow.as_path()).expect("absent");
    let file: PathBuf = root.join("file");
    std::fs::write(&file, b"x").expect("file");
    assert!(
        remove_shadow_repository(file.join("child").as_path())
            .expect_err("under a file")
            .0
            .starts_with("removing the shadow repository ")
    );
    remove(root.as_path());
}
