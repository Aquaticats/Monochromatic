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
//! spawnSync(REAL_GIT, args, { cwd, env: { PATH: '/usr/bin:/bin', GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/nonexistent-global-config' } })
//! ```

/// The one path of the host's Git that the binary tests share.
use crate::testing::test_support::REAL_GIT;
/// The bound and the bounded query every fixture Git run here goes through:
/// the query ends a Git that never answers,
/// and answers what a descendant of it still holds.
use crate::testing::test_support::fixture_git_commands::bounded_query::real_git_within;
use crate::testing::test_support::fixture_git_commands::query_answer::QueryAnswer;
use crate::testing::test_support::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::testing::test_support::fixture_git_commands::query_ending::QueryEnding;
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
        ("GIT_CONFIG_GLOBAL", "/nonexistent-global-config"),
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
pub(crate) fn git<S: AsRef<OsStr>>(
    directory: &Path,
    arguments: &[S],
) -> Output {
    let output: Output = git_output(directory, arguments);
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        arguments.iter().map(AsRef::as_ref).collect::<Vec<&OsStr>>(),
        String::from_utf8_lossy(&output.stderr)
    );
    return output;
}
