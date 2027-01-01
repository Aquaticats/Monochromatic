//! Controls for the pool of finished shadow repositories:
//!  a fill makes one,
//! a claim takes it once,
//!  a member that is not what a creation would make is refused,
//! and the commits two members build are the same commit.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::{
    InvocationCapture,
    capture_invocation_base,
    capture_invocation_layout,
};
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::BuildPartClock;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::initialize_commit_index;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_preparation::{
    PreparationRequest,
    read_prepared_commit,
    run_native_commit,
};
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::SCRATCH_STALE_AFTER;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::prepare_repository_scratch;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::{
    REPOSITORY_SCRATCH,
    SERVICE_SCRATCH_PREFIX,
    SHADOW_POOL_FOLDER,
};
use crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::take_or_create_shadow;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_the_commit_free_parts::create_shadow_template;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::FILLING_STALE_AFTER;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::sweep_gone_worktrees;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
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
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// Captures the invocation of a repository's working directory,
/// as the transaction does.
fn capture_of(repo: &Path) -> InvocationCapture {
    let context: GitContext = git_context();
    let layout = capture_invocation_layout(&context, repo, false).expect("layout");
    return capture_invocation_base(&context, repo, layout).expect("capture");
}

/// The facts one invocation's shadow is made from.
fn template_of(repo: &Path) -> ShadowTemplate {
    return ShadowTemplate::of(&git_context(), &capture_of(repo).layout).expect("template");
}

/// Everything a shadow holds,
/// by name,
/// with what a link points at,
/// sorted so two shadows compare entry for entry.
fn shape_of(directory: &Path) -> Vec<String> {
    let mut shape: Vec<String> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![PathBuf::from("")];
    while let Some(relative) = pending.pop() {
        let reading: PathBuf = directory.join(&relative);
        let Ok(entries) = std::fs::read_dir(reading.as_path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let child: PathBuf = relative.join(&name);
            let metadata = std::fs::symlink_metadata(entry.path()).expect("metadata");
            if metadata.file_type().is_symlink() {
                let target = std::fs::read_link(entry.path()).expect("target");
                shape.push(format!("link {name}: {}", target.display()));
                continue;
            }
            if metadata.is_dir() {
                shape.push(format!("dir  {name}"));
                pending.push(child);
                continue;
            }
            let bytes = std::fs::read(entry.path()).expect("bytes");
            shape.push(format!(
                "file {name}: {} bytes {:x}",
                bytes.len(),
                bytes.len()
            ));
        }
    }
    shape.sort();
    return shape;
}

/// The member a fill makes for a repository.
fn a_member(repo: &Path) -> (ShadowTemplate, PathBuf) {
    let template: ShadowTemplate = template_of(repo);
    let member: Option<PathBuf> = fill(&git_context(), &template).expect("fill");
    return (template, member.expect("a member"));
}

/// A repository with one commit on `main`.
fn one_commit_repository(
    root: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
    return repo;
}

/// A filled member is what a creation makes,
/// a claim takes it,
/// and the pool is empty afterwards.
#[test]
fn a_fill_makes_what_a_creation_makes_and_a_claim_takes_it() {
    let root: PathBuf = fixture("shadow-pool-take");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    assert_eq!(
        members(pool_root(&template).as_path()),
        vec![member.clone()],
        "one member"
    );
    let same_creation: PathBuf = root.join("created");
    let mut clock: BuildPartClock = BuildPartClock::begin("test");
    create_shadow_template(
        &git_context(),
        &template,
        same_creation.as_path(),
        &mut clock,
    )
    .expect("creation");
    assert_eq!(
        shape_of(member.as_path()),
        shape_of(same_creation.as_path()),
        "a member is a creation's tree"
    );
    assert_eq!(
        std::fs::read_to_string(member.join("config").as_path()).expect("config"),
        std::fs::read_to_string(same_creation.join("config").as_path()).expect("config"),
        "the same config"
    );
    let destination: PathBuf = root.join("claimed");
    assert!(
        take(&template, destination.as_path()),
        "the member is taken"
    );
    assert!(
        members(pool_root(&template).as_path()).is_empty(),
        "the pool gave it up"
    );
    assert_eq!(
        shape_of(destination.as_path()),
        shape_of(same_creation.as_path()),
        "the claim is the same tree"
    );
    remove(root.as_path());
}

/// A pool with no member leaves the commit to make its own creation,
/// and says so by answering nothing.
#[test]
fn an_empty_pool_leaves_the_creation_to_the_commit() {
    let root: PathBuf = fixture("shadow-pool-empty");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    let destination: PathBuf = root.join("shadow");
    assert!(!take(&template, destination.as_path()), "nothing to take");
    assert!(
        std::fs::symlink_metadata(destination.as_path()).is_err(),
        "and nothing is made"
    );
    remove(root.as_path());
}

/// What:
///  A pool folder that is a link is left alone:
///  nothing is filled into it,
/// nothing is taken from it,
/// and the sweep of a killed fill removes nothing through it.
/// Why:
///   Every name below the pool folder is the wrapper's own,
///  so a link there puts a creation,
/// a claim and a removal inside whatever tree somebody else chose.
/// The sweep is the one that loses data:
/// it removes a whole tree for each name that looks like a half-made member.
#[test]
fn a_pool_folder_that_is_a_link_is_left_alone() {
    let root: PathBuf = fixture("shadow-pool-linked-folder");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    let pool: PathBuf = pool_root(&template);
    // A tree a process that is not the wrapper made, holding the names a fill, a claim and a sweep use.
    let elsewhere: PathBuf = root.join("elsewhere");
    let outside_member: PathBuf = elsewhere.join("main");
    let half_made: PathBuf = outside_member.join(format!("{FILLING_PREFIX}abandoned"));
    std::fs::create_dir_all(half_made.as_path()).expect("a half-made member elsewhere");
    std::fs::write(half_made.join("kept").as_path(), b"x\n").expect("what the sweep would remove");
    let member: PathBuf = outside_member.join(format!("{MEMBER_PREFIX}elsewhere"));
    std::fs::create_dir(member.as_path()).expect("a member elsewhere");
    let folder: &Path = pool.parent().expect("the pool folder's parent");
    std::os::unix::fs::symlink(elsewhere.as_path(), folder).expect("the pool folder is a link");
    assert_eq!(
        fill(&git_context(), &template).expect("fill"),
        None,
        "a linked pool folder is not filled"
    );
    sweep_abandoned(
        pool.as_path(),
        SystemTime::now() + FILLING_STALE_AFTER + Duration::from_secs(60),
    );
    assert!(
        std::fs::symlink_metadata(half_made.join("kept").as_path()).is_ok(),
        "the sweep removes nothing inside the tree the link named"
    );
    assert!(
        !take(&template, root.join("shadow").as_path()),
        "and nothing is taken from it"
    );
    assert!(
        std::fs::symlink_metadata(member.as_path()).is_ok(),
        "the tree the link named keeps its own entries"
    );
    remove(root.as_path());
}

/// What:
///  A worktree's pool folder that is a link is left alone for the same reason,
///  since the pool's path has that name as well as the pool folder's.
/// Why:
///   A link at either name sends the creation,
/// the claim and the sweep into the tree it names.
#[test]
fn a_pool_directory_that_is_a_link_is_left_alone() {
    let root: PathBuf = fixture("shadow-pool-linked-directory");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    let pool: PathBuf = pool_root(&template);
    std::fs::create_dir_all(pool.parent().expect("the folder's parent"))
        .expect("the folder's parent");
    let elsewhere: PathBuf = root.join("elsewhere");
    let half_made: PathBuf = elsewhere.join(format!("{FILLING_PREFIX}abandoned"));
    std::fs::create_dir_all(half_made.as_path()).expect("a half-made member elsewhere");
    std::fs::write(half_made.join("kept").as_path(), b"x\n").expect("what the sweep would remove");
    std::os::unix::fs::symlink(elsewhere.as_path(), pool.as_path())
        .expect("the worktree's pool folder is a link");
    assert_eq!(
        fill(&git_context(), &template).expect("fill"),
        None,
        "a linked pool directory is not filled"
    );
    sweep_abandoned(
        pool.as_path(),
        SystemTime::now() + FILLING_STALE_AFTER + Duration::from_secs(60),
    );
    assert!(
        std::fs::symlink_metadata(half_made.join("kept").as_path()).is_ok(),
        "the sweep removes nothing inside the tree the link named"
    );
    assert!(
        !take(&template, root.join("shadow").as_path()),
        "and nothing is taken from it"
    );
    remove(root.as_path());
}

/// A link at a member's name is refused and removed,
/// and the commit then makes its own creation where the claim was,
/// as a real directory.
/// Why:
///   Reading a member follows a link,
/// so the claim accepted a tree this invocation never made:
/// the commit's own writes landed in the tree the link named,
/// where they are lost once its owner claims it,
/// and where a write that fails ends the commit real Git would have completed.
#[test]
fn a_link_at_a_members_name_is_refused_and_removed() {
    let root: PathBuf = fixture("shadow-pool-member-link-claim");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    // Another process leaves a link where a member belongs,
    // naming the member a fill published.
    let moved: PathBuf = root.join("member-outside-the-pool");
    std::fs::rename(member.as_path(), moved.as_path()).expect("the member out of the pool");
    let link: PathBuf = pool_root(&template).join(format!("{MEMBER_PREFIX}link"));
    std::os::unix::fs::symlink(moved.as_path(), link.as_path()).expect("a link at a member's name");
    let destination: PathBuf = root.join("shadow");
    assert!(
        !take(&template, destination.as_path()),
        "a link is not a member"
    );
    assert!(
        std::fs::symlink_metadata(link.as_path()).is_err(),
        "the refused claim is removed from the pool"
    );
    assert!(
        std::fs::symlink_metadata(destination.as_path()).is_err(),
        "and is not left where the creation runs"
    );
    assert!(
        std::fs::symlink_metadata(moved.join("config").as_path()).is_ok(),
        "the tree the link named is untouched"
    );
    let capture: InvocationCapture = capture_of(repo.as_path());
    let scratch: PathBuf = root.join("scratch");
    std::fs::create_dir(scratch.as_path()).expect("scratch");
    let mut clock: BuildPartClock = BuildPartClock::begin("test");
    // A socket nothing listens on is no service, so this control makes the commit's own shadow rather than asking for one.
    let nowhere: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(
            root.join("no-service-here.sock"),
        );
    take_or_create_shadow(
        &git_context(),
        repo.as_path(),
        &capture,
        destination.as_path(),
        scratch.as_path(),
        false,
        &mut clock,
        &nowhere,
    )
    .expect("the commit's own shadow");
    assert!(
        std::fs::symlink_metadata(destination.as_path())
            .expect("the claim's path")
            .is_dir(),
        "the commit's own creation is a real directory, never a link another claim would take with it"
    );
    remove(root.as_path());
}

/// A file at a member's name is refused and removed,
/// so the creation that follows a refused claim never runs at a path another entry holds.
/// Why:
///   The pool's names are the wrapper's to repair and not to trust:
/// a file left at one is refused by the member check,
///  and a claim that is not removed is a path the creation cannot use,
/// which ends every later commit of the worktree where real Git would have committed.
#[test]
fn a_file_at_a_members_name_is_refused_and_removed() {
    let root: PathBuf = fixture("shadow-pool-member-file-claim");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    let pool: PathBuf = pool_root(&template);
    std::fs::create_dir_all(pool.as_path()).expect("pool");
    let file: PathBuf = pool.join(format!("{MEMBER_PREFIX}file"));
    std::fs::write(file.as_path(), b"not a member\n").expect("a file at a member's name");
    let destination: PathBuf = root.join("shadow");
    assert!(
        !take(&template, destination.as_path()),
        "a file is not a member"
    );
    assert!(
        std::fs::symlink_metadata(destination.as_path()).is_err(),
        "the refused claim is removed rather than left where the creation runs"
    );
    remove(root.as_path());
}

/// A member that holds something a creation never makes is refused and removed,
/// so the next claim does not trust it either.
#[test]
fn a_member_the_creation_would_not_make_is_refused_and_removed() {
    let root: PathBuf = fixture("shadow-pool-refused");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    std::fs::write(
        member.join("MERGE_HEAD").as_path(),
        b"0123456789012345678901234567890123456789\n",
    )
    .expect("state");
    let destination: PathBuf = root.join("shadow");
    assert!(
        !take(&template, destination.as_path()),
        "a member with state is refused"
    );
    assert!(
        std::fs::symlink_metadata(member.as_path()).is_err(),
        "the refused member is removed"
    );
    assert!(
        std::fs::symlink_metadata(destination.as_path()).is_err(),
        "and is not left at the claim's path"
    );
    remove(root.as_path());
}

/// Two claims of one member take it once,
/// and the loser makes its own creation.
#[test]
fn a_member_is_claimed_once() {
    let root: PathBuf = fixture("shadow-pool-once");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, _member) = a_member(repo.as_path());
    assert!(
        take(&template, root.join("first").as_path()),
        "the first claim takes it"
    );
    assert!(
        !take(&template, root.join("second").as_path()),
        "the second finds nothing"
    );
    remove(root.as_path());
}

/// A member made for another worktree root is refused,
/// because its config names the worktree the commit runs in.
#[test]
fn a_member_of_another_worktree_root_is_refused() {
    let root: PathBuf = fixture("shadow-pool-other-worktree");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (mut template, member) = a_member(repo.as_path());
    // A worktree at another path is another root, and the same pool, because the key is the worktree's Git directory.
    template.repository_root = root.join("elsewhere");
    assert!(
        !take(&template, member.as_path()),
        "its config names another worktree"
    );
    assert!(
        std::fs::symlink_metadata(member.as_path()).is_err(),
        "and it is removed"
    );
    remove(root.as_path());
}

/// A fill keeps the pool at its limit and makes nothing more.
#[test]
fn a_fill_keeps_the_pool_at_its_limit() {
    let root: PathBuf = fixture("shadow-pool-limit");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    for _round in 0..POOL_LIMIT + 2 {
        let _ = fill(&git_context(), &template).expect("fill");
    }
    assert_eq!(
        members(pool_root(&template).as_path()).len(),
        POOL_LIMIT,
        "the pool's limit holds"
    );
    remove(root.as_path());
}

/// A fill that was killed leaves a name no claim takes,
/// and the next fill removes it once it is old.
#[test]
fn an_abandoned_fill_is_removed_by_a_later_fill() {
    let root: PathBuf = fixture("shadow-pool-abandoned");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    let pool: PathBuf = pool_root(&template);
    std::fs::create_dir_all(pool.as_path()).expect("pool");
    let abandoned: PathBuf = pool.join(format!("{FILLING_PREFIX}abandoned"));
    std::fs::create_dir(abandoned.as_path()).expect("half a member");
    assert!(
        !take(&template, root.join("shadow").as_path()),
        "a fill is not a member"
    );
    sweep_abandoned(
        pool.as_path(),
        SystemTime::now() + Duration::from_secs(3600),
    );
    assert!(
        std::fs::symlink_metadata(abandoned.as_path()).is_err(),
        "the abandoned fill is removed"
    );
    remove(root.as_path());
}

/// A reftable repository is never pooled:
/// its shadow is Git's own tables,
/// which no member holds.
#[test]
fn a_reftable_repository_is_never_pooled() {
    let root: PathBuf = fixture("shadow-pool-reftable");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repo");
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
    let template: ShadowTemplate = template_of(repo.as_path());
    assert_eq!(
        fill(&git_context(), &template).expect("fill"),
        None,
        "nothing is filled"
    );
    assert!(
        !take(&template, root.join("shadow").as_path()),
        "and nothing is taken"
    );
    remove(root.as_path());
}

/// What:
///  The commit a member builds is the commit a creation builds:
///  the same object name and the same stored bytes,
///  from the same private index and the same message.
/// Why:
///  A commit that takes a finished shadow must produce what a commit that makes one produces,
///  which is what the owner's "a member is exactly what a creation makes,
/// or it is refused" asks for.
///  The identities and the dates are fixed,
/// so the two commits are the same bytes rather than only the same tree.
#[test]
fn the_commit_a_member_builds_is_the_commit_a_creation_builds() {
    let root: PathBuf = fixture("shadow-pool-parity");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change");
    let mut context: GitContext = git_context();
    for (name, value) in [
        ("GIT_AUTHOR_DATE", "1700000000 +0000"),
        ("GIT_COMMITTER_DATE", "1700000000 +0000"),
    ] {
        context.overlay.push((
            std::ffi::OsString::from(name),
            std::ffi::OsString::from(value),
        ));
    }
    let capture: InvocationCapture = capture_invocation_base(
        &context,
        repo.as_path(),
        capture_invocation_layout(&context, repo.as_path(), false).expect("layout"),
    )
    .expect("capture");
    let common: PathBuf = root.join("transaction");
    std::fs::create_dir(common.as_path()).expect("transaction");
    let private: PathBuf = common.join("commit.index");
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: common.join("captured.index"),
        commit_index: private.clone(),
        object_directory: repo.join(".git").join("objects"),
    };
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let pathspecs: Vec<OsString> = vec![OsString::from("a.txt")];
    let selection: IndexSelection = IndexSelection {
        mode: TransactionMode::ExplicitPath,
        pathspecs: pathspecs.as_slice(),
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base.as_str(),
    };
    initialize_commit_index(
        &context,
        repo.as_path(),
        capture.layout.repository_root.as_path(),
        capture.layout.real_index_path.as_path(),
        &indexes,
        &selection,
    )
    .expect("private index");
    let built: Vec<(Vec<u8>, String)> = ["created", "pooled"]
        .iter()
        .map(|arm| {
            let scratch: PathBuf = root.join(arm);
            std::fs::create_dir(scratch.as_path()).expect("scratch");
            let index: PathBuf = scratch.join("commit.index");
            std::fs::copy(private.as_path(), index.as_path()).expect("index copy");
            let template: ShadowTemplate =
                ShadowTemplate::of(&context, &capture.layout).expect("template");
            let pooled: bool = *arm == "pooled";
            if pooled {
                fill(&context, &template).expect("fill");
                assert_eq!(
                    members(pool_root(&template).as_path()).len(),
                    1,
                    "one member waits"
                );
            }
            let shadow: PathBuf = scratch.join("shadow");
            let mut clock: BuildPartClock = BuildPartClock::begin("test");
            // A socket nothing listens on is no service, so these controls take the pool's member and make their own
            //  creation exactly as they did before the service could draw one ahead.
            let nowhere: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(
                    root.join("no-service-here.sock"),
                );
            take_or_create_shadow(
                &context,
                repo.as_path(),
                &capture,
                shadow.as_path(),
                scratch.as_path(),
                false,
                &mut clock,
                &nowhere,
            )
            .expect("shadow");
            if pooled {
                assert!(
                    members(pool_root(&template).as_path()).is_empty(),
                    "the pooled arm took the member rather than making a creation"
                );
            }
            let request: PreparationRequest = PreparationRequest {
                capture: &capture,
                shadow: shadow.as_path(),
                commit_index: index.as_path(),
                scratch: scratch.as_path(),
                global_args: &[],
                commit_args: &[OsString::from("-m"), OsString::from("message")],
                object_directory: None,
            };
            let code: i32 =
                run_native_commit(&context, repo.as_path(), &request).expect("git commit");
            assert_eq!(code, 0, "{arm} commit");
            let prepared = read_prepared_commit(&context, shadow.as_path()).expect("prepared");
            return (prepared.raw, prepared.oid);
        })
        .collect();
    assert_eq!(built[0].1, built[1].1, "the same commit object");
    assert_eq!(built[0].0, built[1].0, "the same stored bytes");
    remove(root.as_path());
}

/// What:
///  The pool is its own folder beside the repository scratch directory,
///  and never an entry of it.
/// Why:
///  A commit's scratch directory is emptied once its landing is over,
///  and the check that it is empty is the one that catches leaked scratch
///  (`binary_service_scratch_tests.rs`,
///  `binary_markdown_tests.rs`).
///  A member is standing state the owner asked for,
///  so it stays where a scratch sweep,
/// a release of a commit's tree and a reclamation of a removed worktree cannot call it a leftover.
#[test]
fn the_pool_is_its_own_folder_beside_the_scratch_directory() {
    let root: PathBuf = fixture("shadow-pool-place");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    let scratch: PathBuf = common.join(REPOSITORY_SCRATCH.current);
    let (template, member) = a_member(repo.as_path());
    let pool: PathBuf = pool_root(&template);
    assert_eq!(
        pool,
        common.join(SHADOW_POOL_FOLDER).join("main"),
        "the pool's own folder, named after the worktree"
    );
    assert_eq!(
        member.parent(),
        Some(pool.as_path()),
        "a member is inside the pool"
    );
    assert!(
        !pool.starts_with(scratch.as_path()),
        "the pool is not inside the scratch directory"
    );
    assert!(
        !member.starts_with(scratch.as_path()),
        "and neither is a member"
    );
    assert!(
        pool.starts_with(common.as_path()),
        "the pool is the repository's own state, on its device"
    );
    remove(root.as_path());
}

/// What:
///  A pooled shadow survives a sweep of the repository scratch directory,
///  while a stale entry of that directory does not.
/// Why:
///  A sweep of that directory runs at the start of each command that takes scratch
///  (`prepare_repository_scratch`),
///  and it removes an entry of it once the entry is old enough.
///  A member is not an entry of it at all,
///  so no age and no removal the sweep makes reaches one.
#[test]
fn a_pooled_shadow_survives_a_sweep_of_the_scratch_directory() {
    let root: PathBuf = fixture("shadow-pool-survives-sweep");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    let common: PathBuf = repo.join(".git");
    let scratch: PathBuf = prepare_repository_scratch(common.as_path(), SCRATCH_PLACES)
        .expect("the repository scratch directory");
    assert_eq!(
        scratch,
        common.join(REPOSITORY_SCRATCH.current),
        "the scratch directory a command takes"
    );
    // The stale tree is one a killed command left, and the member beside the directory is older still.
    let stale: PathBuf = scratch.join(format!("{SERVICE_SCRATCH_PREFIX}a-command-that-was-killed"));
    std::fs::create_dir(stale.as_path()).expect("a stale tree");
    std::fs::File::open(stale.as_path())
        .expect("open")
        .set_modified(SystemTime::now() - SCRATCH_STALE_AFTER * 3)
        .expect("its age");
    std::fs::File::open(member.as_path())
        .expect("open")
        .set_modified(SystemTime::now() - SCRATCH_STALE_AFTER * 3)
        .expect("its age");
    let _again: PathBuf = prepare_repository_scratch(common.as_path(), SCRATCH_PLACES)
        .expect("the scratch directory again");
    assert!(
        std::fs::symlink_metadata(stale.as_path()).is_err(),
        "the sweep removed the stale scratch tree"
    );
    assert_eq!(
        members(pool_root(&template).as_path()),
        vec![member.clone()],
        "and left the pooled shadow alone"
    );
    remove(root.as_path());
}

/// A pool folder for one worktree's key,
/// holding one member.
fn a_pool_folder(
    common: &Path,
    key: &str,
) -> PathBuf {
    let folder: PathBuf = common.join(SHADOW_POOL_FOLDER).join(key);
    let member: PathBuf = folder.join("member-a-finished-shadow");
    std::fs::create_dir_all(member.as_path()).expect("a member");
    std::fs::write(
        member.join("config").as_path(),
        b"[core]\n\trepositoryformatversion = 0\n",
    )
    .expect("the member's config");
    return folder;
}

/// What:
///  The pool folder of a worktree Git no longer lists is removed,
///  and the folders of the worktrees it lists stay.
/// Why:
///   `git worktree prune` and a registration deleted by hand both leave the members of the pool for a worktree
///  that is gone:
///  they are private repositories with their links into this one,
///  and no commit can ever claim them.
///  The main checkout's own folder is named by a key of its own and never leaves while the repository does.
#[test]
fn a_pool_of_a_worktree_git_no_longer_lists_is_removed() {
    let root: PathBuf = fixture("shadow-pool-gone-pruned");
    let common: PathBuf = root.join("repo/.git");
    let topic: PathBuf = a_pool_folder(common.as_path(), "worktree-topic");
    let pruned: PathBuf = a_pool_folder(common.as_path(), "worktree-pruned");
    let main: PathBuf = a_pool_folder(common.as_path(), "main");
    std::fs::create_dir_all(common.join("worktrees/topic").as_path())
        .expect("the registration of a worktree Git lists");
    let removed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert_eq!(
        removed,
        vec![pruned.clone()],
        "the pool of the worktree Git no longer lists, and nothing else"
    );
    assert!(
        std::fs::symlink_metadata(pruned.as_path()).is_err(),
        "its folder is gone"
    );
    assert!(topic.is_dir(), "the pool of a worktree Git lists stays");
    assert!(main.is_dir(), "the main checkout's pool stays");
    remove(root.as_path());
}

/// What:
///  A worktree registration whose name does not decode keeps its pool,
///  because the key comparison still finds its lossy name when its direct path is not there.
/// Why:
///   Pool folders are named by lossy text of the worktree's own Git directory,
///  so a pool whose direct path lookup fails must ask the registration list before it removes anything;
///  a stale or direct-only answer must never delete a live worktree's pool.
#[test]
fn a_lossy_worktree_name_keeps_its_pool() {
    if !in_a_fixture_root_taking_any_name(
        "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::tests::a_lossy_worktree_name_keeps_its_pool",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt;
    let root: PathBuf = fixture("shadow-pool-lossy-name");
    let common: PathBuf = root.join("repo/.git");
    let worktrees: PathBuf = common.join("worktrees");
    std::fs::create_dir_all(worktrees.as_path()).expect("the registrations folder");
    let mut bytes: Vec<u8> = b"bad".to_vec();
    bytes.push(0xff);
    let weird: OsString = OsString::from_vec(bytes);
    std::fs::create_dir(worktrees.join(weird.as_os_str()).as_path())
        .expect("a registration whose name does not decode");
    let key: String = format!("worktree-{}", weird.to_string_lossy());
    let kept: PathBuf = a_pool_folder(common.as_path(), key.as_str());
    let removed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert!(
        removed.is_empty(),
        "a lossy registration's pool must stay: {removed:?}"
    );
    assert!(kept.is_dir(), "the live worktree's pool stays");
    remove(root.as_path());
}

/// What:
///  A member stays usable when a common directory gains an entry no commit reads.
/// Why:
///  A repository with many agents collects these all the time
///  (`FETCH_HEAD`,
/// a timing-log generation,
/// another tool's file),
///  and a member that refused on one would send its commit back to the full creation the pool exists to skip.
#[test]
fn a_member_stays_usable_when_an_entry_no_commit_reads_appears() {
    let root: PathBuf = fixture("shadow-pool-unread-state-appears");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    let common: PathBuf = repo.join(".git");
    for name in [
        "FETCH_HEAD",
        "monochromatic-git-policy-cli-commit-timing.jsonl",
        "cli-git-captures",
    ] {
        std::fs::write(common.join(name), b"state").expect("an entry no commit reads");
    }
    let another: PathBuf = root.join("another");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            another.to_str().expect("fixture"),
        ],
    );
    let registration: PathBuf = common.join("worktrees").join("another");
    // The entry must still be there when the claim runs, and only a registration Git can read outlives the
    //  repository's own upkeep (issue 6325): a folder written by hand is pruned, and the control would then assert
    //  nothing about a `worktrees` entry being present.
    assert!(
        registration.is_dir(),
        "the registration this control adds is still there before the claim"
    );
    let destination: PathBuf = root.join("shadow");
    assert!(
        take(&template, destination.as_path()),
        "the member is still what this invocation's creation makes"
    );
    for name in [
        "FETCH_HEAD",
        "monochromatic-git-policy-cli-commit-timing.jsonl",
        "cli-git-captures",
        "worktrees",
    ] {
        assert!(
            std::fs::symlink_metadata(destination.join(name)).is_err(),
            "the claimed shadow holds no {name}"
        );
    }
    assert!(
        std::fs::symlink_metadata(member.as_path()).is_err(),
        "and the pool gave the member up"
    );
    remove(root.as_path());
}

/// What:
///  The pools of every linked worktree go when Git removed their registrations with the last one.
/// Why:
///   Git removes the `worktrees` folder itself when its last registration goes,
///  so a hand deletion of a worktree and its registration leaves no folder that could name a worktree at all.
///  Nothing is left that a member could be claimed for,
///  and the main checkout's own pool is untouched.
#[test]
fn every_linked_worktrees_pool_goes_when_git_removed_its_registrations() {
    let root: PathBuf = fixture("shadow-pool-gone-by-hand");
    let common: PathBuf = root.join("repo/.git");
    let topic: PathBuf = a_pool_folder(common.as_path(), "worktree-topic");
    let main: PathBuf = a_pool_folder(common.as_path(), "main");
    assert!(
        !common.join("worktrees").exists(),
        "no registration is there at all"
    );
    let removed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert_eq!(
        removed,
        vec![topic.clone()],
        "the one linked worktree's pool"
    );
    assert!(
        std::fs::symlink_metadata(topic.as_path()).is_err(),
        "its folder is gone"
    );
    assert!(main.is_dir(), "the main checkout's pool stays");
    remove(root.as_path());
}

/// What:
///  A member stays usable when a common directory loses an entry no commit reads.
/// Why:
///   The member holds a link to every entry the common directory had when it was filled;
///  a link to a name that is no longer there resolves to nothing,
/// which is the view a creation of this moment gives,
///  so the entry going away is no reason to refuse the member.
#[test]
fn a_member_stays_usable_when_an_entry_no_commit_reads_goes_away() {
    let root: PathBuf = fixture("shadow-pool-unread-state-goes");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    for name in ["FETCH_HEAD", "monochromatic-git-policy-cli-audit.jsonl"] {
        std::fs::write(common.join(name), b"state").expect("an entry no commit reads");
    }
    std::fs::create_dir_all(common.join("lost-found")).expect("an entry no commit reads");
    let (template, _member) = a_member(repo.as_path());
    for name in ["FETCH_HEAD", "monochromatic-git-policy-cli-audit.jsonl"] {
        std::fs::remove_file(common.join(name)).expect("gone");
    }
    std::fs::remove_dir_all(common.join("lost-found")).expect("gone");
    let destination: PathBuf = root.join("shadow");
    assert!(
        take(&template, destination.as_path()),
        "the member is what a creation of this moment makes"
    );
    remove(root.as_path());
}

/// What:
///  The pool of a worktree Git is adding stays.
/// Why:
///   Git makes a worktree's registration before its checkout,
///  so a command that sweeps while another process adds a worktree must read the registration as the worktree's
///  presence,
///  never as a folder of a worktree that is gone.
///  The worktree the add is making is the one a member of that pool names.
#[test]
fn a_pool_of_a_worktree_git_is_adding_stays() {
    let root: PathBuf = fixture("shadow-pool-being-added");
    let common: PathBuf = root.join("repo/.git");
    let adding: PathBuf = a_pool_folder(common.as_path(), "worktree-adding");
    let registration: PathBuf = common.join("worktrees/adding");
    std::fs::create_dir_all(registration.as_path())
        .expect("the registration Git makes before the checkout");
    // What an unfinished registration holds: the back-pointer to the checkout being filled, and no HEAD yet.
    std::fs::write(
        registration.join("gitdir").as_path(),
        root.join("repo/.git/worktrees/adding")
            .display()
            .to_string(),
    )
    .expect("the back-pointer");
    let removed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert!(removed.is_empty(), "nothing is removed: {removed:?}");
    assert!(
        adding.is_dir(),
        "the pool of the worktree being added stays"
    );
    remove(root.as_path());
}

/// What:
///  A member that would miss an entry a commit reads is still refused.
/// Why:
///  The tolerance above is about entries no commit reads;
/// an entry a commit reads that the repository gained since the fill
///  is exactly the member that would give the commit a view of an older moment.
#[test]
fn a_member_that_would_miss_an_entry_a_commit_reads_is_refused() {
    let root: PathBuf = fixture("shadow-pool-read-state-appears");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    std::fs::remove_dir_all(common.join("info")).expect("this repository has no info directory");
    let (template, _member) = a_member(repo.as_path());
    std::fs::create_dir(common.join("info")).expect("an info directory appears");
    std::fs::write(common.join("info").join("attributes"), "*.rs text\n")
        .expect("and holds attributes");
    let destination: PathBuf = root.join("shadow");
    assert!(
        !take(&template, destination.as_path()),
        "a member that misses info is refused"
    );
    assert!(
        std::fs::symlink_metadata(destination.as_path()).is_err(),
        "and the claim's path is left empty"
    );
    remove(root.as_path());
}

/// What:
///  The pool of a worktree whose checkout is gone stays while Git still lists it.
/// Why:
///   A checkout deleted by hand leaves its registration,
///  so Git's own list still names that worktree and its repair (`git worktree prune`) has not run.
///  The wrapper removes the folder on the list it reads,
///  and the next command after the prune is what collects it.
#[test]
fn a_pool_of_a_worktree_git_still_lists_stays() {
    let root: PathBuf = fixture("shadow-pool-still-listed");
    let common: PathBuf = root.join("repo/.git");
    let registered: PathBuf = a_pool_folder(common.as_path(), "worktree-registered");
    std::fs::create_dir_all(common.join("worktrees/registered").as_path())
        .expect("the registration of a worktree whose checkout is gone");
    let removed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert!(removed.is_empty(), "nothing is removed: {removed:?}");
    assert!(
        registered.is_dir(),
        "the pool of a worktree Git still lists stays"
    );
    remove(root.as_path());
}

/// What:
///  A member that holds a real entry where a link belongs is still refused,
///  even for a name the repository no longer holds.
/// Why:
///   A link to an entry that is gone gives the commit the view a creation gives;
/// a directory or a file of its own there is what a use of the member left,
///  and the next commit would trust it.
#[test]
fn a_member_that_holds_a_real_entry_where_a_link_belongs_is_refused() {
    let root: PathBuf = fixture("shadow-pool-real-entry");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    assert!(
        std::fs::symlink_metadata(repo.join(".git").join("rr-cache").as_path()).is_err(),
        "this repository has no rr-cache"
    );
    std::fs::create_dir(member.join("rr-cache").as_path())
        .expect("a real entry where a link belongs");
    let destination: PathBuf = root.join("shadow");
    assert!(
        !take(&template, destination.as_path()),
        "a real directory at a shared name is refused"
    );
    remove(root.as_path());
}

/// What:
///  A folder in the pool the wrapper did not name is left alone.
/// Why:
///   The pool's folder is the repository's own state,
///  and a person may keep something there.
///  Only a folder named for a worktree can be proven to belong to one,
///  so anything else stays and nothing is removed on a guess.
#[test]
fn a_folder_the_wrapper_did_not_name_stays() {
    let root: PathBuf = fixture("shadow-pool-stranger");
    let common: PathBuf = root.join("repo/.git");
    let stranger: PathBuf = a_pool_folder(common.as_path(), "notes-before-the-upgrade");
    let removed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert!(removed.is_empty(), "nothing is removed: {removed:?}");
    assert!(
        stranger.join("member-a-finished-shadow").is_dir(),
        "the stranger's folder is untouched"
    );
    remove(root.as_path());
}

/// What:
///  A refused member is named in the commit's own timing record,
///  where a slow commit explains itself,
///  and nowhere a person's terminal reads.
/// Why:
///  A member is the wrapper's own cache:
/// the person can neither cause a refusal nor fix it,
///  so the evidence belongs in the record that names the creation it forced
///  (`shadow_pool.rs`,
/// `note_refusal`).
#[test]
fn a_refused_member_is_named_in_the_build_parts() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_refused_member_is_named_in_the_build_parts",
        || {
            let root: PathBuf = fixture("shadow-pool-refusal-evidence");
            let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
            let (template, member) = a_member(repo.as_path());
            std::fs::write(
                member.join("MERGE_HEAD").as_path(),
                b"0123456789012345678901234567890123456789\n",
            )
            .expect("state");
            let _before = crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::drain_build_parts();
            assert!(
                !take(&template, root.join("shadow").as_path()),
                "a member with state is refused"
            );
            let (parts, _dropped) = crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::drain_build_parts();
            assert!(
                parts.iter().any(|part| {
                    return part.name == "shadow pool refused";
                }),
                "the record names the refusal: {parts:?}"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  Removing the pool of a gone worktree never follows a member's links.
/// Why:
///   A member links to this repository's own entries (`shadow_links.rs`),
///  so a removal that followed one would delete the repository's objects or its configuration.
///  The link and what it points at are both still there afterwards,
///  with the member's own folder gone.
#[test]
fn removing_the_pool_of_a_gone_worktree_leaves_what_a_member_links_to() {
    let root: PathBuf = fixture("shadow-pool-gone-links");
    let common: PathBuf = root.join("repo/.git");
    let gone: PathBuf = a_pool_folder(common.as_path(), "worktree-gone");
    let kept: PathBuf = root.join("repo/.git/objects-kept");
    std::fs::create_dir_all(kept.as_path()).expect("what the member links to");
    std::fs::write(
        kept.join("a-pack").as_path(),
        b"the repository's own bytes\n",
    )
    .expect("its bytes");
    std::os::unix::fs::symlink(
        kept.as_path(),
        gone.join("member-a-finished-shadow/objects").as_path(),
    )
    .expect("the member's link");
    let removed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert_eq!(removed, vec![gone.clone()], "the gone worktree's pool");
    assert!(
        std::fs::symlink_metadata(gone.as_path()).is_err(),
        "the member's folder is gone"
    );
    assert_eq!(
        std::fs::read(kept.join("a-pack").as_path()).expect("what the link pointed at"),
        b"the repository's own bytes\n",
        "the removal followed no link"
    );
    remove(root.as_path());
}

/// What:
///  A symbolic link at the pool's folder,
/// or at a pool's own name,
///  is no pool of this program:
///  the sweep reads nothing below either name and removes nothing.
/// Why:
///   Nobody but this program writes the pool's folder or a name inside it,
/// and a name it built is no proof of what stands at it:
/// the listing followed the link and every removal below it deleted a directory of the linked tree,
/// then reported the pool of a gone worktree as collected (a review finding,
/// F4).
///  A name is not a proof of what is at it.
#[test]
fn a_link_at_the_pools_folder_or_at_a_pools_name_is_no_pool_and_what_it_points_at_survives() {
    let root: PathBuf = fixture("shadow-pool-links");
    let common: PathBuf = root.join("repo/.git");
    let outside: PathBuf = root.join("outside");
    let a_stranger_tree: PathBuf = outside.join("worktree-gone");
    std::fs::create_dir_all(a_stranger_tree.as_path())
        .expect("a folder somebody keeps outside the pool");
    std::fs::write(a_stranger_tree.join("keep.txt").as_path(), b"mine\n").expect("its file");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let pool_folder: PathBuf = common.join(SHADOW_POOL_FOLDER);
    std::os::unix::fs::symlink(outside.as_path(), pool_folder.as_path())
        .expect("a link at the pool's folder");
    let followed: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert!(
        followed.is_empty(),
        "a link at the pool's folder is no pool to sweep: {followed:?}"
    );
    assert_eq!(
        std::fs::read(a_stranger_tree.join("keep.txt").as_path())
            .expect("the file below the link's target"),
        b"mine\n",
        "the file in the linked tree survives"
    );
    std::fs::remove_file(pool_folder.as_path()).expect("the link the control made");
    // The same shape at one pool's own name, with the folder this program made around it.
    let pool: PathBuf = a_pool_folder(common.as_path(), "worktree-topic");
    std::fs::remove_dir_all(pool.as_path()).expect("the pool folder the control made");
    std::os::unix::fs::symlink(a_stranger_tree.as_path(), pool.as_path())
        .expect("a link at a pool's name");
    let named: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert!(
        named.is_empty(),
        "a link at a pool's name is no pool to sweep: {named:?}"
    );
    assert_eq!(
        std::fs::read(a_stranger_tree.join("keep.txt").as_path())
            .expect("the file below the link's target"),
        b"mine\n",
        "the file in the linked tree survives that too"
    );
    assert!(
        std::fs::symlink_metadata(pool.as_path()).is_ok(),
        "and the link itself is not this program's to remove"
    );
    remove(root.as_path());
}

/// What:
///  A second sweep of the same repository removes nothing and fails nothing.
/// Why:
///   Every command in the repository sweeps,
///  and two commands can run at once:
///  the one that comes second finds the pool already collected.
///  A folder that vanished while the sweep looked at it is nothing to remove,
///  never an error a command would have to carry.
#[test]
fn a_second_sweep_removes_nothing() {
    let root: PathBuf = fixture("shadow-pool-swept-twice");
    let common: PathBuf = root.join("repo/.git");
    let gone: PathBuf = a_pool_folder(common.as_path(), "worktree-gone");
    assert_eq!(
        sweep_gone_worktrees(common.as_path()),
        vec![gone.clone()],
        "the first sweep collects it"
    );
    let again: Vec<PathBuf> = sweep_gone_worktrees(common.as_path());
    assert!(
        again.is_empty(),
        "the second sweep finds nothing to remove: {again:?}"
    );
    remove(root.as_path());
}

/// What:
///  A fill makes no member for a linked worktree that keeps its own `info` directory.
/// Why:
///   Such a worktree's shadows are made where the commit is,
///  so every member the service made for it was refused by the very next commit,
///  which removed it and built its own creation:
/// the fill made work for nobody and the pool churned.
#[test]
fn a_fill_makes_no_member_for_a_worktree_that_keeps_its_own_info() {
    let root: PathBuf = fixture("shadow-pool-own-info");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            linked.to_str().expect("fixture"),
        ],
    );
    let git_dir: PathBuf = repo.join(".git").join("worktrees").join("linked");
    std::fs::create_dir_all(git_dir.join("info")).expect("worktree info");
    std::fs::write(git_dir.join("info").join("sparse-checkout"), "/*\n").expect("sparse");
    let template: ShadowTemplate = template_of(linked.as_path());
    assert_eq!(
        fill(&git_context(), &template).expect("fill"),
        None,
        "no member is made"
    );
    assert!(
        members(pool_root(&template).as_path()).is_empty(),
        "and the pool holds none"
    );
    assert!(
        !take(&template, root.join("shadow").as_path()),
        "nothing is taken either"
    );
    remove(root.as_path());
}
