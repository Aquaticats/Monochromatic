//! What:
//!  The object name the host's own Git gives a byte string,
//!  through the one bounded query a control makes for its oracle.
//! Why:
//!  A control whose subject writes object names in process needs Git's own answer to prove the framed bytes and the
//!  hash agree,
//!  and a control of this test binary never waits on a Git query without a bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const oid = realGitWithin(REAL_GIT, { cwd: repo, args: ['hash-object', '--', scratch] }).stdout.trim();
//! ```

/// `OsString` is owned operating-system text of raw OS bytes,
/// the sibling of `String`,
/// which must be UTF-8.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path of raw OS bytes.
use std::path::Path;

/// The object name real Git gives `bytes`,
/// read from a scratch file the control writes beside its fixture.
/// Why:
///   `hash-object --stdin` would have to be fed through a pipe,
///  and a file the control owns keeps the query to one word and one bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(scratch, bytes); return realGitWithin(REAL_GIT, { cwd: repo, args: ['hash-object', '--', scratch] }).stdout.trim();
/// ```
pub(crate) fn blob_name_the_host_git_gives(
    repo: &Path,
    scratch: &Path,
    bytes: &[u8],
) -> String {
    std::fs::write(scratch, bytes).expect("the bytes to name");
    // The path as the one word Git reads, which a fixture's path always is.
    let written: &str = scratch.to_str().expect("a fixture path is UTF-8");
    // The arguments of the one query: the object the file's bytes name, and the file itself.
    let arguments: Vec<OsString> = vec![
        OsString::from("hash-object"),
        OsString::from("--"),
        OsString::from(written),
    ];
    // The answer of the bounded query, which `real_git_within` ends at the fixture's own bound.
    let answer = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within(
        Path::new(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
        Some(repo),
        &[],
        arguments.as_slice(),
        None,
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND,
    );
    assert_eq!(
        answer.ending,
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_ending::QueryEnding::Itself,
        "the Git query {arguments:?} did not answer within its bound: the bound ended it"
    );
    return String::from_utf8_lossy(answer.output.stdout.as_slice())
        .trim()
        .to_string();
}
