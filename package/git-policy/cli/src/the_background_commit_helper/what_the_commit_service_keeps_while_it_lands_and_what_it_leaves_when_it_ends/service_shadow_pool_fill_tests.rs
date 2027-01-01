//! Controls for the fill the service runs ahead of a commit:
//!  the facts it reads are the ones the invocation's capture reads,
//! and the member it makes is one a commit then takes.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::{
    capture_invocation_base,
    capture_invocation_layout,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::{
    pool_root,
    take,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::path::{
    Path,
    PathBuf,
};

/// A repository with one commit on `main` and one tracked file.
fn repository_of(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
    return repo;
}

/// The facts a fill reads are the facts the invocation's own capture reads,
///  field by field.
/// Why:
///  A member is refused unless its config and alternates are what the claiming invocation would write,
///  and this is the control that keeps the service's reading of a repository equal to a commit's.
#[test]
fn the_facts_a_fill_reads_are_the_facts_a_capture_reads() {
    let root: PathBuf = fixture("service-pool-fill-facts");
    let repo: PathBuf = repository_of(root.as_path());
    let context: GitContext = git_context();
    let layout = capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    let expected: ShadowTemplate =
        ShadowTemplate::of(&context, &layout).expect("the client's facts");
    let filled: ShadowTemplate = template_of(
        &context,
        repo.join(".git").as_path(),
        repo.join(".git").as_path(),
        repo.as_path(),
    )
    .expect("the service's facts");
    assert_eq!(
        filled.common_dir, expected.common_dir,
        "the common directory"
    );
    assert_eq!(
        filled.git_dir, expected.git_dir,
        "the worktree's Git directory"
    );
    assert_eq!(filled.repository_root, repo, "the worktree root");
    assert_eq!(
        filled.object_directory, expected.object_directory,
        "the object directory"
    );
    assert_eq!(
        filled.object_format, expected.object_format,
        "the object format"
    );
    assert_eq!(filled.ref_format, expected.ref_format, "the ref backend");
    assert_eq!(filled.format, expected.format, "the format facts");
    remove(root.as_path());
}

/// A moved reftable store named by `extensions.refStorage` as a URI is read as the reftable backend.
/// Why:
///  Git 2.98 prints `reftable://<payload>` from `rev-parse --show-ref-format`,
///  where Git 2.56 printed only `reftable`,
///  and the service's reading of the facts must still name the reftable backend.
#[test]
fn a_moved_reftable_store_named_with_a_payload_is_read_as_reftable() {
    let root: PathBuf = fixture("service-pool-fill-moved-reftable");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("directory");
    git(
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--ref-format=reftable",
            "--initial-branch=main",
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    let store: PathBuf = root.join("store");
    std::fs::create_dir(&store).expect("store");
    std::fs::rename(repo.join(".git/reftable"), store.join("reftable")).expect("move tables");
    git(
        repo.as_path(),
        &[
            "config",
            "--local",
            "extensions.refstorage",
            format!("reftable://{}", store.display()).as_str(),
        ],
    );
    let filled: ShadowTemplate = template_of(
        &git_context(),
        repo.join(".git").as_path(),
        repo.join(".git").as_path(),
        repo.as_path(),
    )
    .expect("the service's facts");
    assert_eq!(filled.ref_format, RefFormat::Reftable);
    remove(root.as_path());
}

/// A fill from a request's facts makes a member a commit takes,
///  and the commit's own facts accept it.
#[test]
fn a_fill_from_a_request_makes_a_member_a_commit_takes() {
    let root: PathBuf = fixture("service-pool-fill-takes");
    let repo: PathBuf = repository_of(root.as_path());
    let context: GitContext = git_context();
    let made: Option<PathBuf> = fill_one(
        &context,
        repo.join(".git").as_path(),
        repo.join(".git").as_path(),
        repo.as_path(),
    )
    .expect("filled");
    assert!(made.is_some(), "a member was made");
    let layout = capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    let capture = capture_invocation_base(&context, repo.as_path(), layout).expect("capture");
    let template: ShadowTemplate = ShadowTemplate::of(&context, &capture.layout).expect("facts");
    let destination: PathBuf = root.join("shadow");
    assert!(
        take(&template, destination.as_path()),
        "the commit takes the member"
    );
    assert!(
        members(pool_root(&template).as_path()).is_empty(),
        "and the pool is empty"
    );
    remove(root.as_path());
}

/// A pool that already holds what a fill would make is left alone.
#[test]
fn a_full_pool_is_not_filled_again() {
    let root: PathBuf = fixture("service-pool-fill-full");
    let repo: PathBuf = repository_of(root.as_path());
    let context: GitContext = git_context();
    let common: PathBuf = repo.join(".git");
    let mut made: usize = 0;
    for _round in 0..POOL_LIMIT + 1 {
        if fill_one(&context, common.as_path(), common.as_path(), repo.as_path())
            .expect("filled")
            .is_some()
        {
            made += 1;
        }
    }
    assert_eq!(made, POOL_LIMIT, "a fill stops at the pool's limit");
    remove(root.as_path());
}
/// What:
///  A repository at `directory`,
/// with one commit behind it.
/// Why:
///   A fill asks Git the same questions a capture does,
///  and a capture needs a repository with a `HEAD`.
fn initialize(directory: PathBuf) -> PathBuf {
    std::fs::create_dir(directory.as_path()).expect("repository directory");
    git(
        directory.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        directory.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    return directory;
}

/// The facts the service's fill reads in `repo`.
fn template_of_fixture(repo: &Path) -> ShadowTemplate {
    return template_of(
        &git_context(),
        repo.join(".git").as_path(),
        repo.join(".git").as_path(),
        repo,
    )
    .expect("the service's facts");
}

/// The facts the invocation's own capture reads in `repo`.
fn capture_layout(repo: &Path) -> crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationLayout{
    return capture_invocation_layout(&git_context(), repo, false).expect("layout");
}

/// What:
///  The facts a fill reads of a repository whose directory name is not UTF-8 are the facts its capture reads.
/// Why:
///   The fill decoded Git's answer as text,
///  so the object directory it named held U+FFFD where the name held a byte,
/// and the member's alternates named a store that does not exist.
#[test]
fn the_facts_of_a_repository_whose_name_is_not_text_are_the_captures() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_pool_fill::tests::the_facts_of_a_repository_whose_name_is_not_text_are_the_captures",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt;
    let root: PathBuf = fixture("service-pool-fill-not-utf8");
    let repo: PathBuf = initialize(root.join(OsString::from_vec(b"rep\xefo".to_vec())));
    let filled: ShadowTemplate = template_of_fixture(repo.as_path());
    assert_eq!(
        filled.object_directory,
        capture_layout(repo.as_path()).object_directory,
        "the object directory is the bytes Git printed"
    );
    remove(root.as_path());
}

/// What:
///  The facts a fill reads of a repository whose directory name holds a line feed are the facts its capture reads.
/// Why:
///   The fill split Git's answer at every line feed,
///  and such a name puts one inside the first answer,
/// so the object directory it read was the part before the name's own line feed.
#[test]
fn the_facts_of_a_repository_whose_name_holds_a_line_feed_are_the_captures() {
    let root: PathBuf = fixture("service-pool-fill-line-feed");
    let repo: PathBuf = initialize(root.join("a\nb"));
    let filled: ShadowTemplate = template_of_fixture(repo.as_path());
    assert_eq!(
        filled.object_directory,
        capture_layout(repo.as_path()).object_directory,
        "one answer holds the whole pathname"
    );
    remove(root.as_path());
}
