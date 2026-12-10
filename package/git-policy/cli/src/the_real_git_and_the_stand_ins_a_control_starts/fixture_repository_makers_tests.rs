//! What:
//!  Controls for the two repository fixtures,
//!  the one whose configuration is exactly what a person's Git writes,
//!  and the one made with Git's automatic maintenance off.
//! Why:
//!  The second exists because a fixture's commit starts `git maintenance run --auto`,
//!  which takes `<object database>/maintenance.lock` after that commit has returned
//!  (`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`;
//!  issue 6351).
//!  A control must be able to say which of the two its own fixture is
//!  without resting that claim on a control of another module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const quiet = repositoryWithoutAutomaticMaintenance(root, 'quiet');
//! expect(readConfig(quiet, 'maintenance.auto')).toBe('false');
//! expect(readConfig(repository(root, 'persons'), 'maintenance.auto')).toBeUndefined();
//! ```

/// The repository fixture makers this file's controls ask about.
use super::{
    repository,
    repository_without_automatic_maintenance,
};
/// The text one command wrote to standard output,
/// for a comparison of a setting's value.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output;
/// `Path` is the borrowed path a test names a folder by.
use std::path::Path;

/// The text one command wrote to standard output,
/// without the newline it ends with,
/// because Git prints a setting's value and a newline.
fn written(
    repo: &Path,
    arguments: &[&str],
) -> String {
    let output = git_output(repo, arguments);
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    return text.trim_end_matches('\n').to_owned();
}

/// What:
///  The fixture made with automatic maintenance off says so in its own configuration,
///  and the fixture every other control takes carries no such setting.
/// Why:
///  A person's Git writes no `maintenance.auto`,
///  so a control that must not meet a maintenance run takes the quiet fixture,
///  and one whose subject is what such a run does keeps the person's fixture.
#[test]
fn the_quiet_fixture_says_automatic_maintenance_is_off_and_the_persons_fixture_says_nothing() {
    let root = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("repository-makers");
    let quiet: std::path::PathBuf =
        repository_without_automatic_maintenance(root.as_path(), "quiet");
    let persons: std::path::PathBuf = repository(root.as_path(), "persons");
    assert_eq!(
        written(quiet.as_path(), &["config", "--get", "maintenance.auto"]),
        "false",
        "the quiet fixture's own configuration turns automatic maintenance off"
    );
    let asked = git_output(persons.as_path(), &["config", "--get", "maintenance.auto"]);
    assert_eq!(
        asked.status.code(),
        Some(1),
        "the fixture a person's Git makes carries no such setting: {:?}",
        String::from_utf8_lossy(asked.stdout.as_slice())
    );
    // Both fixtures carry the one commit their maker makes,
    // so what tells them apart is the setting.
    for repo in [quiet.as_path(), persons.as_path()] {
        assert_eq!(
            written(repo, &["log", "--format=%s"]),
            "initial",
            "{} holds the one commit the fixture maker makes",
            repo.display()
        );
    }
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
