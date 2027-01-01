//! Controls for the commit facts:
//! rules read the real repository,
//! candidates read the private index.

use super::*;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::git_facts;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::path::PathBuf;

/// The names of the candidates a request lists.
fn names(
    facts: &mut PrivateIndexFacts<crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts>,
    scope: &str,
) -> Vec<String> {
    let request: CandidateRequest = CandidateRequest::StagedAtBase {
        base: None,
        paths: vec![scope.as_bytes().to_vec()],
    };
    let prepared = facts.candidates(&request).expect("candidates");
    return prepared
        .version
        .candidates()
        .iter()
        .map(|candidate| {
            return String::from_utf8_lossy(candidate.path.as_slice()).into_owned();
        })
        .collect();
}

/// Candidates come from the named private index;
/// naming another index changes them;
/// the real index is not read.
#[test]
fn candidates_come_from_the_private_index_and_follow_a_replacement() {
    let root: PathBuf = fixture("commit-facts");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("one.txt"), b"one\n").expect("one");
    std::fs::write(repo.join("two.txt"), b"two\n").expect("two");
    // Private index A holds one.txt; private index B holds two.txt; the real index holds neither.
    for (index, file) in [("a.index", "one.txt"), ("b.index", "two.txt")] {
        // What: `Command::new` builds the fixture Git with the private index and no global configuration.
        // Why:  the index is the fact under test, and the account's own configuration must not reach the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = commandOf(REAL_GIT).cwd(repo).env('GIT_INDEX_FILE', join(repo, '.git', index));
        // ```
        let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
        command
            .current_dir(&repo)
            .env("GIT_INDEX_FILE", repo.join(".git").join(index))
            .args(["add", "--", file])
            .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
            .stdin(std::process::Stdio::null());
        // What: `output_of_within_bound` runs the command and ends it at `FIXTURE_GIT_BOUND`.
        // Why:  a Git that never answers must fail this control at a stated ceiling instead of holding the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ended = outputOfWithinBound(command, FIXTURE_GIT_BOUND);   // throws at the ceiling
        // ```
        let ended: std::process::Output = output_of_within_bound(&mut command, FIXTURE_GIT_BOUND)
            .expect("the fixture Git adds the file");
        // What: `ended.status.success()` is true when the fixture Git exited zero.
        // Why:  the index the candidate facts read is only built if this add landed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(ended.status.success, `add ${file}`);
        // ```
        assert!(ended.status.success(), "the fixture Git adds {file}");
    }
    git(repo.as_path(), &["status", "--short"]);
    let inner = git_facts(
        Path::new(REAL_GIT),
        &[OsString::from("-C"), repo.as_os_str().to_os_string()],
        &[],
    );
    let mut facts = PrivateIndexFacts::new(
        inner,
        repo.join(".git/a.index").as_path(),
        repo.join(".git/objects").as_path(),
    );
    assert_eq!(names(&mut facts, "one.txt"), vec!["one.txt"]);
    assert_eq!(names(&mut facts, "two.txt"), Vec::<String>::new());
    facts.use_index(
        repo.join(".git/b.index").as_path(),
        repo.join(".git/objects").as_path(),
    );
    assert_eq!(names(&mut facts, "one.txt"), Vec::<String>::new());
    assert_eq!(names(&mut facts, "two.txt"), vec!["two.txt"]);
    remove(root.as_path());
}

/// The rule facts answer from the wrapped provider:
/// the location is asked once and remembered.
#[test]
fn rule_facts_are_the_wrapped_providers() {
    let root: PathBuf = fixture("commit-facts-rules");
    let repo: PathBuf = repository(root.as_path(), "repo");
    // A remote that has a branch the local repository lacks: checking out its name would create the branch.
    let upstream: PathBuf = repository(root.as_path(), "upstream");
    git(upstream.as_path(), &["branch", "feature"]);
    git(
        repo.as_path(),
        &["remote", "add", "origin", upstream.to_str().expect("path")],
    );
    git(repo.as_path(), &["fetch", "--quiet", "origin"]);
    let inner = git_facts(
        Path::new(REAL_GIT),
        &[OsString::from("-C"), repo.as_os_str().to_os_string()],
        &[],
    );
    let mut facts = PrivateIndexFacts::new(
        inner,
        repo.join(".git/index").as_path(),
        repo.join(".git/objects").as_path(),
    );
    assert!(facts.asked_location().is_none());
    let location = facts.location().expect("location");
    assert!(facts.asked_location().is_some());
    assert_eq!(facts.location().expect("again"), location);
    assert!(facts.index_vs_head().is_ok());
    assert!(facts.sequencer_state().is_ok());
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("feature")),
        Ok(true)
    );
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("nothing")),
        Ok(false)
    );
    assert_eq!(
        facts.no_branch_or_tag_reaches_commit(OsStr::new("main")),
        Ok(false)
    );
    assert_eq!(
        facts.transaction_context().real_git,
        PathBuf::from(REAL_GIT)
    );
    // A mutable borrow answers like the provider it borrows; the trait is named so that the impl for the borrow runs.
    let mut borrowed = &mut facts;
    assert_eq!(
        RepositoryFacts::location(&mut borrowed).expect("borrowed"),
        location
    );
    assert!(RepositoryFacts::asked_location(&borrowed).is_some());
    assert_eq!(
        RepositoryFacts::transaction_context(&borrowed).real_git,
        PathBuf::from(REAL_GIT)
    );
    assert!(RepositoryFacts::index_vs_head(&mut borrowed).is_ok());
    assert!(RepositoryFacts::sequencer_state(&mut borrowed).is_ok());
    assert_eq!(
        RepositoryFacts::remote_guess_creates_branch(&mut borrowed, OsStr::new("feature")),
        Ok(true)
    );
    assert_eq!(
        RepositoryFacts::remote_guess_creates_branch(&mut borrowed, OsStr::new("nothing")),
        Ok(false)
    );
    assert_eq!(
        RepositoryFacts::no_branch_or_tag_reaches_commit(&mut borrowed, OsStr::new("main")),
        Ok(false)
    );
    let request: CandidateRequest = CandidateRequest::StagedAtBase {
        base: None,
        paths: Vec::new(),
    };
    assert!(RepositoryFacts::candidates(&mut borrowed, &request).is_ok());
    remove(root.as_path());
}
