//! Negative controls for the query seam and a failed program start.

use git_policy_cli_container_tests::rented_commit_error::RentedMachineError;
use git_policy_cli_container_tests::rented_commit_git_query::GitQueries;
use git_policy_cli_container_tests::rented_commit_git_query::GitQueryOutcome;
use git_policy_cli_container_tests::rented_commit_git_query::PlainGit;
use git_policy_cli_container_tests::rented_commit_published::head_commit_of;
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;
use git_policy_cli_container_tests::rented_commit_source::commit_source_of;

struct TimedOutGit;

impl GitQueries for TimedOutGit {
    fn query(
        &self,
        _root: &str,
        _args: &[&str],
    ) -> GitQueryOutcome {
        return GitQueryOutcome {
            status: -1,
            stdout: String::new(),
        };
    }
}

#[test]
fn failed_program_start_answers_minus_one_with_empty_stdout() {
    let git = PlainGit::with_environment(
        "rented-commit-test-program-that-does-not-exist",
        Vec::new(),
        Vec::new(),
    );
    let outcome: GitQueryOutcome = git.query("/work/repo", &["rev-parse", "HEAD"]);
    assert_eq!(outcome.status, -1);
    assert!(outcome.stdout.is_empty());
}

#[test]
fn timed_out_head_commit_reports_status_minus_one() {
    let git = TimedOutGit;
    let error: RentedMachineError =
        head_commit_of(&git, "/work/repo").expect_err("a timed-out query names no commit");
    assert_eq!(error.name(), "RentedMachineError");
    assert_eq!(
        error.message(),
        "the worktree at '/work/repo' names no commit that can be fetched: git rev-parse HEAD exited -1"
    );
}

#[test]
fn timed_out_head_commit_propagates_through_source_planning() {
    let git = TimedOutGit;
    let result: Result<RentedCommitSource, RentedMachineError> =
        commit_source_of(&git, "/work/repo");
    let error: RentedMachineError = result.expect_err("a timed-out head fails planning");
    assert!(error.message().contains("exited -1"));
}
