//! The status a typed removal ends with when something of the worktree stays.

/// The module under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subject from './aTypedRemoval';
/// ```
use super::*;
/// The fixture folder of one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './gitFixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The removal of that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remove } from './disposableTestFolders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

#[test]
fn a_removal_that_leaves_something_fails_although_git_succeeded() {
    let root: PathBuf = fixture("typed-removal-status");
    let common: PathBuf = root.join("repo/.git");
    let target: PathBuf = root.join("linked");
    let registration: PathBuf = common.join("worktrees/linked");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::create_dir(target.as_path()).expect("the worktree's folder");
    std::fs::write(
        registration.join("gitdir"),
        format!("{}\n", target.join(".git").display()),
    )
    .expect("its back-link");
    std::fs::write(
        target.join(".git"),
        format!("gitdir: {}\n", registration.display()),
    )
    .expect("the pointer");
    let removal: Option<TypedRemoval> =
        before_a_typed_removal(Some(common.as_path()), Some(target.as_path()));
    assert!(removal.is_some(), "the record is written");
    // Git ends the registration; the folder that holds the worktree then refuses the last `rmdir`.
    std::fs::remove_dir_all(registration.as_path()).expect("Git ends the registration");
    std::fs::set_permissions(
        root.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o555),
    )
    .expect("a parent without the write bit");
    let ended: ForwardedRun = after_a_typed_removal(removal, ForwardedRun::Ran(0));
    std::fs::set_permissions(
        root.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("writable again");
    assert!(target.exists(), "something stays");
    assert!(
        matches!(ended, ForwardedRun::Ran(code) if code != 0),
        "so the command fails"
    );
    remove(root.as_path());
}
