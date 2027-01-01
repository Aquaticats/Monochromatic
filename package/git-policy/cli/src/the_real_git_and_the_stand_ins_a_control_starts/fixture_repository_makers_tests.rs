//! What:
//!  The control of the repository a fixture is given.
//! Why:
//!  Its commit must start no automatic maintenance,
//!  and the setting that says so comes from the shared file rather than from the repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('automatic maintenance is off and the repository says nothing of it', () => {});
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output;

#[test]
fn a_repository_fixture_reads_automatic_maintenance_off_and_holds_no_setting_of_its_own() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("repository-makers");
    let repo: std::path::PathBuf = repository(root.as_path(), "repo");
    let effective = git_output(repo.as_path(), &["config", "--get", "maintenance.auto"]);
    assert_eq!(
        String::from_utf8_lossy(effective.stdout.as_slice()),
        "false\n"
    );
    let own = git_output(
        repo.as_path(),
        &["config", "--local", "--get", "maintenance.auto"],
    );
    assert_eq!(
        own.status.code(),
        Some(1),
        "the repository's own configuration names no such setting: {:?}",
        String::from_utf8_lossy(own.stdout.as_slice())
    );
    let history = git_output(repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        String::from_utf8_lossy(history.stdout.as_slice()),
        "initial\n"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
