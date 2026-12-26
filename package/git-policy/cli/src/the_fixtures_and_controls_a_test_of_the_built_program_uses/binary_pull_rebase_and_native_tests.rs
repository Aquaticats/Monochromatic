//! What:
//!  A pull whose rebase setting Git reads as false,
//!  and a pull the wrapper leaves to native Git.
//! Why:
//!  The pull controls are split by what they cover so each file stays inside the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pull_isolation split by part.
//! ```

use super::super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::super::merge_isolation::{
    copy_of,
    stage_unrelated_work,
};
use super::{
    commit_shape,
    diverged_with_remote,
    head_shape,
    native,
    run,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::git;
use std::path::PathBuf;

/// A pull whose `pull.rebase` is written more than once,
/// or as a number Git reads as zero,
/// merges the way Git's own reading of that setting says,
/// so it is completed over another session's staged work.
/// Why:
///   The wrapper read the first of several values and a short list of spellings,
/// so a valid setting Git reads as false kept the pull native,
/// where native Git's merge refused over staged work:
/// the setting then decided the refusal,
/// not the person's staged bytes.
#[test]
fn a_pull_whose_rebase_setting_is_written_twice_or_as_a_number_is_completed() {
    let cases: [(&str, &[(&str, &str)]); 3] = [
        (
            "duplicate",
            &[("pull.rebase", "true"), ("pull.rebase", "false")],
        ),
        ("numeric-zero", &[("pull.rebase", "00")]),
        (
            "branch-duplicate",
            &[
                ("branch.main.rebase", "true"),
                ("branch.main.rebase", "false"),
            ],
        ),
    ];
    for (name, entries) in cases {
        let fixture: Fixture = fixture(format!("pull-rebase-{name}").as_str());
        let ours_repo: PathBuf = diverged_with_remote(&fixture);
        for (key, value) in entries {
            git(
                &fixture,
                ours_repo.as_path(),
                &["config", "--add", key, value],
            );
        }
        // Git's own reading of the setting, which is what the wrapped pull must follow.
        assert_eq!(
            git_text(
                &fixture,
                ours_repo.as_path(),
                &["config", "--bool", "--get", entries[0].0]
            )
            .trim(),
            "false",
            "{name}: the setting this control writes"
        );
        let clean_repo: PathBuf = copy_of(&fixture, ours_repo.as_path(), "clean");
        stage_unrelated_work(&fixture, ours_repo.as_path());
        let staged: Vec<String> = git_text(
            &fixture,
            ours_repo.as_path(),
            &["diff", "--cached", "--name-status"],
        )
        .lines()
        .map(String::from)
        .collect();
        let arguments: [&str; 2] = ["pull", "--no-edit"];
        let theirs: Observed = native(&fixture, clean_repo.as_path(), &arguments);
        assert_eq!(
            theirs.code,
            Some(0),
            "{name}: native Git merges into the clean copy: {}",
            String::from_utf8_lossy(theirs.stderr.as_slice())
        );
        let ours: Observed = run(&fixture, ours_repo.as_path(), &arguments);
        assert_eq!(
            ours.code,
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(ours.stderr.as_slice())
        );
        assert_eq!(
            commit_shape(&fixture, ours_repo.as_path()),
            commit_shape(&fixture, clean_repo.as_path()),
            "{name}: the merge equals native Git's"
        );
        let after: Vec<String> = git_text(
            &fixture,
            ours_repo.as_path(),
            &["diff", "--cached", "--name-status", "HEAD"],
        )
        .lines()
        .map(String::from)
        .collect();
        assert_eq!(
            after, staged,
            "{name}: the other session's staged work is still staged and nothing else is"
        );
        remove_settled(&fixture);
    }
}

/// A pull the wrapper does not read exactly,
/// or that Git refuses by its own advice,
/// is native Git's whole,
/// in words and status.
#[test]
fn a_pull_native_git_refuses_or_the_wrapper_does_not_read_is_native_gits() {
    let cases: [(&str, &[&str]); 4] = [
        ("advice", &["pull", "--no-edit"]),
        ("ff-only", &["pull", "--ff-only"]),
        ("rebase", &["pull", "--rebase"]),
        ("abbreviation", &["pull", "--no-reb", "--no-edit"]),
    ];
    for (name, arguments) in cases {
        let fixture: Fixture = fixture(format!("pull-native-{name}").as_str());
        let ours_repo: PathBuf = diverged_with_remote(&fixture);
        let theirs_repo: PathBuf = copy_of(&fixture, ours_repo.as_path(), "clean");
        let theirs: Observed = native(&fixture, theirs_repo.as_path(), arguments);
        let ours: Observed = run(&fixture, ours_repo.as_path(), arguments);
        assert_eq!(
            ours.code,
            theirs.code,
            "{name}: {}",
            String::from_utf8_lossy(&ours.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&ours.stdout),
            String::from_utf8_lossy(&theirs.stdout),
            "{name}: output"
        );
        assert_eq!(
            String::from_utf8_lossy(&ours.stderr),
            String::from_utf8_lossy(&theirs.stderr),
            "{name}: diagnostics"
        );
        // The two runs are made one after the other and Git stamps a commit it makes with the second it is made in, so their commit names
        //  differ whenever the runs straddle a second boundary: what must be equal is the commit's content, not its name.
        assert_eq!(
            head_shape(&fixture, ours_repo.as_path()),
            head_shape(&fixture, theirs_repo.as_path()),
            "{name}: head"
        );
        remove_settled(&fixture);
    }
}
