//! Controls for what every command says about the worktree's pushes:
//! the held ones,
//! whose notice must reach the person without any notice directory existing yet,
//! and the words it uses.

use super::*;
/// The directory a manual push's discovery runs in,
/// which the notices' own file reads for it.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push::manual_push_directory;
/// The identity of the repository a command runs in.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// The program one push at a time is run with.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_worktrees::CommitNamer;
use std::path::Path;
/// The fixtures,
/// the real Git the fixtures run,
/// and the overlay that isolates its configuration.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;

/// What:
///  The proof of a repository that is not asked,
/// so these controls read the held records alone.
/// Why:
///   The line is what they are about;
/// whether Git already holds the commit is asked of Git in `held_push_commit_on_the_remote_tests.rs`.
fn nothing_asked() -> crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::NothingAsked{
    return crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::NothingAsked;
}

/// The wake a control gives when it has no service to tell:
/// a control of the line must reach no service,
/// and the settlement it makes leaves the record runnable either way.
fn nothing_woken() -> crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::NothingWoken{
    return crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::NothingWoken;
}

/// A commit name as it is,
/// so a control reads the line the record holds.
struct AsIs;

impl CommitNamer for AsIs {
    fn name_of(
        &self,
        commit: &str,
    ) -> String {
        return commit.to_string();
    }
}

/// A held push alone says its line:
/// no push-failure notice directory and no orphan-notice directory exists,
/// and the recording is what makes the one the notice is read from.
#[test]
fn a_held_push_is_said_with_no_notice_directory() {
    let root: PathBuf = fixture("notices-held-push");
    let repo: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let work_dir: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir.as_path());
    let oid: String = String::from("1".repeat(40));
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: oid.clone(),
        parent: String::new(),
        created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        tries: 0,
        transport: false,
    };
    assert!(
        !notice_directory(git_dir.as_path()).is_dir(),
        "no notice directory exists before the push is held"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work_dir.as_path(), &item, "")
        .expect("the push is held");
    assert!(
        !notice_directory(git_dir.as_path()).is_dir(),
        "the hold wrote no second file: the record is the state"
    );
    let said: Vec<String> = crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
        git_dir.as_path(),
        &nothing_asked(),
        &nothing_woken(),
    );
    assert_eq!(said.len(), 1, "one line: {said:?}");
    assert!(said[0].contains(oid.as_str()), "{}", said[0]);
    // The words claim only what is known: the record names no command, so no verdict was ever written for its checks, and the
    //  line says what still has to happen for the commit to leave this worktree.
    assert!(said[0].contains("is held"), "{}", said[0]);
    assert!(
        said[0].contains("no command has said whether its checks passed"),
        "{}",
        said[0]
    );
    assert!(
        said[0].contains("a push you make of refs/heads/main sends it"),
        "the remedy is named: {}",
        said[0]
    );
    assert!(
        !said[0].contains("stopped"),
        "the line does not claim the command stopped: {}",
        said[0]
    );
    // The state stands while the record stands, so the line stands with it and cannot disagree with it.
    let again: Vec<String> = crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
        git_dir.as_path(),
        &nothing_asked(),
        &nothing_woken(),
    );
    assert_eq!(again, said, "the line is the record's: {again:?}");
    assert!(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD
        )
        .join(item.id())
        .exists(),
        "the record stays held"
    );
    remove(root.as_path());
}

/// A worktree with nothing held and no notice says nothing at all.
#[test]
fn a_worktree_with_nothing_held_says_nothing() {
    let root: PathBuf = fixture("notices-held-push-quiet");
    let repo: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    assert!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
            git_dir.as_path(),
            &nothing_asked(),
            &nothing_woken()
        )
        .is_empty(),
        "a worktree with nothing held says nothing"
    );
    assert!(
        push_notices_for(
            git_dir.as_path(),
            git_dir.as_path(),
            &AsIs,
            &nothing_asked()
        )
        .is_empty(),
        "and nothing failed either"
    );
    assert!(
        !notice_directory(git_dir.as_path()).is_dir(),
        "the check made no directory either"
    );
    remove(root.as_path());
}

/// A released push is not said:
/// the record is gone,
/// so the line is gone with it,
/// and no second file had to be cleared.
#[test]
fn a_released_push_is_not_said() {
    let root: PathBuf = fixture("notices-held-push-released");
    let repo: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let work_dir: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir.as_path());
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("2".repeat(40)),
        parent: String::new(),
        created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        tries: 0,
        transport: false,
    };
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work_dir.as_path(), &item, "")
        .expect("the push is held");
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
            git_dir.as_path(),
            &nothing_asked(),
            &nothing_woken()
        )
        .len(),
        1
    );
    assert!(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote(
            work_dir.as_path(),
            item.id().as_str()
        ),
        "the producer released it"
    );
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
            git_dir.as_path(),
            &nothing_asked(),
            &nothing_woken()
        ),
        Vec::<String>::new(),
        "a released push is not said"
    );
    remove(root.as_path());
}

/// A blocked push is not said:
/// the verdict removed the record,
/// so nothing reports it as held.
#[test]
fn a_blocked_push_is_not_said() {
    let root: PathBuf = fixture("notices-held-push-blocked");
    let repo: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let work_dir: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir.as_path());
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("3".repeat(40)),
        parent: String::new(),
        created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        tries: 0,
        transport: false,
    };
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work_dir.as_path(), &item, "")
        .expect("the push is held");
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
            git_dir.as_path(),
            &nothing_asked(),
            &nothing_woken()
        )
        .len(),
        1
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::block(
        work_dir.as_path(),
        &item,
        "final-newline: the file does not end with a newline",
    );
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
            git_dir.as_path(),
            &nothing_asked(),
            &nothing_woken()
        ),
        Vec::<String>::new(),
        "a blocked push is not said"
    );
    remove(root.as_path());
}

/// What:
///  A push from a bare repository runs the discovery's queries in that repository,
///  not in the directory the command was typed in.
/// Why:
///   Every query of the discovery names no repository of its own,
///  so Git resolves the one its working directory is in.
///  A bare repository has no worktree,
///  and a push from one through `-C` starts in a directory that need not be a repository at all:
///  `for-each-ref` then failed with `not a git repository`,
///  and the push stopped as `content-unavailable` before Git ran (`Refs #6273`).
///  The control also asks the same query from the fixture root,
///  which is no repository,
///  so the directory it names is proven to be the difference the answer rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(manualPushDirectory(bareIdentity)).toBe(bareGitDir);
/// expect(trackingCommits({ cwd: manualPushDirectory(bareIdentity) })).resolves.toEqual(new Map());
/// await expect(trackingCommits({ cwd: fixtureRoot })).rejects.toThrow('not a git repository');
/// ```
#[test]
fn a_push_from_a_bare_repository_looks_at_that_repository() {
    let root: PathBuf = fixture("manual-push-bare-directory");
    let work: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "work");
    let bare: PathBuf = root.join("bare.git");
    git(
        bare.parent().expect("the fixture root"),
        &[
            "init",
            "--quiet",
            "--bare",
            bare.to_str().expect("a text path"),
        ],
    );
    git(
        work.as_path(),
        &[
            "push",
            "--quiet",
            bare.to_str().expect("a text path"),
            "main:main",
        ],
    );
    // The identity the invocation's own location query answers for that repository.
    let asked: Vec<OsString> = crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::location_query_arguments(&[]);
    let answered: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            bare.as_path(),
            asked.as_slice(),
        );
    let location: crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation =
        crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::parse_location_output(
            answered.status.success(),
            answered.stdout.as_slice(),
        )
        .expect("the location");
    assert!(
        matches!(location.identity, WorktreeIdentity::BareRepository { .. }),
        "a bare repository has no worktree: the identity is {:?}",
        location.identity
    );
    let directory: &Path = manual_push_directory(&location.identity)
        .expect("a bare repository names the directory its queries run in");
    // The bare repository's own directory, which Git printed as its absolute common one.
    let named: PathBuf = PathBuf::from(git_text(
        bare.as_path(),
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ));
    assert_eq!(
        directory,
        named.as_path(),
        "the queries run in the repository the push names"
    );
    let push: PushGit = PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
        cwd: directory.to_path_buf(),
        environment: isolated_overlay(),
        lfs: false,
    };
    let tracking: std::collections::BTreeMap<String, Vec<String>> =
        crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_range_published_tips::tracking_commits(
            &push,
            &[String::from("origin")],
        )
        .expect("the bare repository's tracking refs are read there");
    assert!(
        tracking
            .get("origin")
            .expect("the remote asked for")
            .is_empty(),
        "it has no remote-tracking refs"
    );
    // The positive control: the same query in the fixture root, which is no repository, fails.
    let elsewhere: PushGit = PushGit {
        global_prefix: Vec::new(),
        cwd: root.clone(),
        ..push
    };
    let refused: crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::ManualPushRangeError =
        crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_range_published_tips::tracking_commits(
            &elsewhere,
            &[String::from("origin")],
        )
        .expect_err("a directory that is no repository cannot answer");
    assert!(
        refused.message.contains("not a git repository"),
        "{}",
        refused.message
    );
    remove(root.as_path());
}
