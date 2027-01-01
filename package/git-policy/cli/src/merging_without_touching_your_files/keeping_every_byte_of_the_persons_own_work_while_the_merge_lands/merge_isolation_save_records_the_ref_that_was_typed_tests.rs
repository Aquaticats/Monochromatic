//! What:
//!  The ref a save keeps for the merge a later command makes again:
//!  a branch,
//!  a tag,
//!  and the names it must not keep.
//! Why:
//!  The owner's answer merges "whatever that name points at by then",
//!  so a name Git repoints behind the person's back,
//!  or one that is a commit rather than a ref,
//!  must be kept as nothing:
//!  the ending the tool already has is what a record without a name gets.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theRefThePersonTyped(session, 'feature')).toEqual('refs/heads/feature');
//! expect(theRefThePersonTyped(session, 'FETCH_HEAD')).toBeUndefined();
//! ```

/// The reading this file's controls hold to its answers.
use super::the_ref_the_person_typed;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
/// Real Git with the repository a control names,
/// as an attempt names it.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Owned operating-system text,
/// which a global option is.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path,
/// and `PathBuf` an owned one.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A session over the repository at `repo`,
///  the way an attempt makes one.
/// Why:
///   A session runs its Git in the process's own directory unless a global option names the repository,
///  and a control's repository is a fixture of its own:
///  the process's directory is shared by every control of a threaded run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sessionIn = (repo: string) => ({ context: { ...gitContext(), globalPrefix: ['-C', repo] } });
/// ```
fn session_in(repo: &Path) -> Session {
    let mut context: GitContext = git_context();
    context.global_prefix = vec![OsString::from("-C"), repo.as_os_str().to_owned()];
    return Session {
        context,
    };
}

/// What:
///  A repository with a branch `feature`,
///  a tag `v1` on it,
///  a `FETCH_HEAD` naming it,
///  and the commit both names resolve to.
/// Why:
///   Every arm of the reading needs one state,
///  and one repository makes the arms comparable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRepositoryWithABranchATagAndAFetchHead(name): { parent: string; repo: string; feature: string };
/// ```
fn a_repository_with_a_branch_a_tag_and_a_fetch_head(name: &str) -> (PathBuf, PathBuf, String) {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"a base\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("b.txt"), b"b feature\n").expect("file");
    git(repo.as_path(), &["add", "--", "b.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=feature"]);
    git(repo.as_path(), &["tag", "v1"]);
    let feature: String = git_text(repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    std::fs::write(
        repo.join(".git/FETCH_HEAD"),
        format!("{feature}\t\tbranch 'feature' of .\n"),
    )
    .expect("the file a fetch leaves");
    return (parent, repo, feature);
}

/// What:
///  A branch the merge asked for is kept as its full ref name.
/// Why:
///   That is the name the later command resolves again,
///  and `refs/heads/feature` is the form that cannot mean another ref by then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRefThePersonTyped(session, 'feature')).toEqual('refs/heads/feature');
/// ```
#[test]
fn a_branch_is_kept_as_its_full_ref_name() {
    let (parent, repo, _feature): (PathBuf, PathBuf, String) =
        a_repository_with_a_branch_a_tag_and_a_fetch_head("merge-save-typed-branch");
    let found: Option<String> = the_ref_the_person_typed(&session_in(repo.as_path()), "feature");
    assert_eq!(found.as_deref(), Some("refs/heads/feature"));
    remove(parent.as_path());
}

/// What:
///  A tag the merge asked for is kept as its full ref name.
/// Why:
///   A tag is a ref a later command can resolve again,
///  and the record keeps it the way it keeps a branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRefThePersonTyped(session, 'v1')).toEqual('refs/tags/v1');
/// ```
#[test]
fn a_tag_is_kept_as_its_full_ref_name() {
    let (parent, repo, _feature): (PathBuf, PathBuf, String) =
        a_repository_with_a_branch_a_tag_and_a_fetch_head("merge-save-typed-tag");
    let found: Option<String> = the_ref_the_person_typed(&session_in(repo.as_path()), "v1");
    assert_eq!(found.as_deref(), Some("refs/tags/v1"));
    remove(parent.as_path());
}

/// What:
///  `FETCH_HEAD` is kept as nothing,
///  because another fetch repoints that file.
/// Why:
///   The name a person's pull used means another branch after the next fetch,
///  and a later command that merged it would merge something nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRefThePersonTyped(session, 'FETCH_HEAD')).toBeUndefined();
/// ```
#[test]
fn fetch_head_is_kept_as_nothing() {
    let (parent, repo, _feature): (PathBuf, PathBuf, String) =
        a_repository_with_a_branch_a_tag_and_a_fetch_head("merge-save-typed-fetch-head");
    let found: Option<String> = the_ref_the_person_typed(&session_in(repo.as_path()), "FETCH_HEAD");
    assert_eq!(found, None);
    remove(parent.as_path());
}

/// What:
///  A commit the merge asked for is kept as nothing.
/// Why:
///   A commit cannot move,
///  so the name is no ref,
///  and the saved merge keeps the ending the tool already has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRefThePersonTyped(session, featureOid)).toBeUndefined();
/// ```
#[test]
fn a_commit_is_kept_as_nothing() {
    let (parent, repo, feature): (PathBuf, PathBuf, String) =
        a_repository_with_a_branch_a_tag_and_a_fetch_head("merge-save-typed-commit");
    let found: Option<String> =
        the_ref_the_person_typed(&session_in(repo.as_path()), feature.as_str());
    assert_eq!(found, None);
    remove(parent.as_path());
}

/// What:
///  A name that resolves to nothing is kept as nothing.
/// Why:
///   `git rev-parse` fails there,
///  and a save that kept the name would promise a merge no command can make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRefThePersonTyped(session, 'nosuchbranch')).toBeUndefined();
/// ```
#[test]
fn a_name_that_resolves_to_nothing_is_kept_as_nothing() {
    let (parent, repo, _feature): (PathBuf, PathBuf, String) =
        a_repository_with_a_branch_a_tag_and_a_fetch_head("merge-save-typed-absent");
    let found: Option<String> =
        the_ref_the_person_typed(&session_in(repo.as_path()), "nosuchbranch");
    assert_eq!(found, None);
    remove(parent.as_path());
}
