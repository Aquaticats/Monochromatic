//! What:
//!  Check the deletion record at the executable on the normal and direct routes.
//! Why:
//!  Git can take a file ignored only by an option on the command line.
//!  A query without that option sees ordinary untracked work and omits its name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = runWrapped(fixture, repo, ['-c', excludes, 'worktree', 'remove', '../topic']);
//! expect(result.code).toBe(0);
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use std::path::PathBuf;

/// What:
///  Observe one removal of a disposable linked worktree with an ignored note.
/// Why:
///  Only a command which actually removed the note establishes what the record must name.
///  The repo rule is the control for a file ignored only by the caller's configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordedRemoval(name, ['--no-worktree-copy'], true);
/// ```
fn recorded_removal(
    name: &str,
    prefix: &[&str],
    caller_supplied: bool,
) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    let rules: PathBuf = fixture.root.join("the caller excludes");
    let ignored: &str = "a local note";
    std::fs::write(&rules, format!("{ignored}\n")).expect("the caller's own ignore rule");
    let tracked_rules: &str = if caller_supplied { "" } else { ignored };
    std::fs::write(repo.join(".gitignore"), format!("{tracked_rules}\n"))
        .expect("the repository's ignore file");
    git(&fixture, &repo, &["add", "--", ".gitignore"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=rules"]);
    git(
        &fixture,
        &repo,
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    let worktree: PathBuf = fixture.root.join("topic");
    std::fs::write(worktree.join(ignored), b"local draft\n").expect("the ignored note");
    let mut command: Vec<&str> = prefix.to_vec();
    let setting: String = format!("core.excludesFile={}", rules.display());
    if caller_supplied {
        command.extend(["-c", setting.as_str()]);
    }
    command.extend(["worktree", "remove", "../topic"]);
    let observed: Observed = run_wrapped(&fixture, &repo, &command);
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{command:?}: {said}");
    assert!(
        !worktree.exists(),
        "Git did not remove the worktree: {said}"
    );
    let log: PathBuf = repo.join(".git/monochromatic-git-policy-cli-worktree-deletions.jsonl");
    let text: String =
        std::fs::read_to_string(&log).expect("the deletion record after Git took the note");
    let expected: String = format!("\"takes\":\"{ignored}\"");
    assert_eq!(
        text.matches(expected.as_str()).count(),
        1,
        "{command:?} removed {ignored:?} and must record it exactly once in {}: {text:?}. {said}",
        log.display()
    );
    remove(&fixture);
}

/// The copy skip still writes the repository's ignored path before plain Git takes it.
#[test]
fn a_direct_removal_records_the_repository_ignore_rule() {
    recorded_removal("direct-repo-rule", &["--no-worktree-copy"], false);
}

/// The copy skip must keep an ignore file supplied with a global option.
#[test]
fn a_direct_removal_records_the_callers_ignore_rule() {
    recorded_removal("direct-callers-rule", &["--no-worktree-copy"], true);
}

/// The regular route must read the same ignore file as real Git.
#[test]
fn a_delegated_removal_records_the_callers_ignore_rule() {
    recorded_removal("delegated-callers-rule", &[], true);
}

/// Git passes a shell alias's arguments to the nested command.
/// The setting belongs to that invocation even when the outer command only names an alias.
#[test]
fn a_shell_alias_for_git_records_the_callers_ignore_rule() {
    recorded_removal(
        "shell-alias-callers-rule",
        &["-c", "alias.delegate=!git", "delegate"],
        true,
    );
}

/// Changing directories to reach the repository must not move the target a second time.
#[test]
fn a_repository_selector_does_not_move_the_ignored_file_query() {
    recorded_removal("changed-directory-callers-rule", &["-C", "../repo"], true);
}
