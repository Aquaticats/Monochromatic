//! What:
//!  The two ways a fixture starts real Git:
//! one that answers its output,
//! and one that requires it to have succeeded.
//! Why:
//!  Every control that needs a repository or a commit starts Git the same way,
//! with no system or global configuration and a fixed identity,
//! so nothing of the account's own configuration reaches a fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! spawnSync(REAL_GIT, args, { cwd, env: { PATH: '/usr/bin:/bin', GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: FIXTURE_GLOBAL_CONFIG } })
//! ```

/// The one path of the host's Git that the binary tests share.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
/// The bound and the bounded query every fixture Git run here goes through:
/// the query ends a Git that never answers,
/// and answers what a descendant of it still holds.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_answer::QueryAnswer;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_ending::QueryEnding;
/// `OsStr` is borrowed operating-system text (siblings:
/// `OsString`,
/// which owns its bytes,
/// and `&str`/`String`,
/// which must be UTF-8).
use std::ffi::{
    OsStr,
    OsString,
};
/// `Path` is a borrowed filesystem path of raw OS bytes.
use std::path::Path;
/// The finished child every fixture Git run is.
use std::process::Output;

/// Run real Git in a fixture with no system or global configuration and a fixed identity.
/// The wait is the bounded one of `real_git_within`,
/// so a Git that never answers costs this control its bound instead of the whole run.
pub(crate) fn git_output<S: AsRef<OsStr>>(
    directory: &Path,
    arguments: &[S],
) -> Output {
    // The environment every fixture Git run gets, as the pairs the bounded query takes.
    let environment: Vec<(OsString, OsString)> = [
        ("PATH", "/usr/bin:/bin"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ("GIT_AUTHOR_NAME", "Fixture"),
        ("GIT_AUTHOR_EMAIL", "fixture@example.invalid"),
        ("GIT_COMMITTER_NAME", "Fixture"),
        ("GIT_COMMITTER_EMAIL", "fixture@example.invalid"),
    ]
    .map(|(name, value)| return (OsString::from(name), OsString::from(value)))
    .to_vec();
    // The arguments as the words a command line is given.
    let words: Vec<OsString> = arguments
        .iter()
        .map(|argument| {
            let word: &OsStr = argument.as_ref();
            return OsString::from(word);
        })
        .collect();
    let answer: QueryAnswer = real_git_within(
        Path::new(REAL_GIT),
        Some(directory),
        environment.as_slice(),
        words.as_slice(),
        None,
        FIXTURE_GIT_BOUND,
    );
    assert_eq!(
        answer.ending,
        QueryEnding::Itself,
        "the Git query {words:?} did not answer within {FIXTURE_GIT_BOUND:?}: the bound ended it"
    );
    // The unbounded wait read the pipes to their end, so a pipe a descendant still holds truncates the answer this
    // control reads: that is a failure here and not a shorter answer.
    assert!(
        !answer.held_open,
        "the Git query {words:?} ended, and a descendant of it still holds its output"
    );
    return answer.output;
}

/// Run real Git in a fixture and require success.
///
/// What a failure says:
///  the words the command was given,
///  the exit status it ended with,
///  and its standard error quoted,
///  so an empty standard error reads as the empty text it is rather than as a line that stops after its colon.
/// Why:
///  A red of `extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_target_tree_skip::tests::a_target_tree_that_changes_a_link_is_skipped_before_any_copy`
///  was met with `git ["commit", ...] failed:` and nothing after it,
///  which names neither the status that failed nor whether the command said anything,
///  and every control that starts Git through this function reads the same sentence.
pub(crate) fn git<S: AsRef<OsStr>>(
    directory: &Path,
    arguments: &[S],
) -> Output {
    let output: Output = git_output(directory, arguments);
    // What: the command's standard error as text, with the replacement character where a byte is not text.
    // Why:  a fixture's Git should say text, and a byte that is not text must still be shown rather than dropped.
    let standard_error: std::borrow::Cow<'_, str> =
        String::from_utf8_lossy(output.stderr.as_slice());
    assert!(
        output.status.success(),
        "git {:?} failed: its status was {}, and its standard error was {standard_error:?}",
        arguments.iter().map(AsRef::as_ref).collect::<Vec<&OsStr>>(),
        output.status
    );
    return output;
}
