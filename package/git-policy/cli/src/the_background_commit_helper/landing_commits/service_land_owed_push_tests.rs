//! Controls for what the service leaves for itself when a commit lands:
//! the push record,
//! written before the client is answered,
//! so a wrapper killed between the answer and its hand-off
//!  loses no push.

use super::tests::{
    World,
    land_with_failed_index,
    request,
    world,
};
use super::*;
use crate::the_background_commit_helper::landing_commits::service_captures::CaptureMemory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_protocol_messages_and_name_checks::ServiceMessage;
use crate::the_background_commit_helper::the_service_program::service_reply::Reply;
use crate::the_background_commit_helper::the_service_program::service_server_land_group::land_group;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::Arrival;
use crate::testing::disposable_test_folders::remove;
use crate::testing::test_support::git_text;
use std::collections::HashMap;
use std::time::{
    Duration,
    Instant,
};
use tokio::sync::mpsc::unbounded_channel;

/// The post-commit gate runs in the wrapper,
/// after the answer,
/// and only its verdict may let a landed commit be pushed:
/// a blocked gate keeps the commit local.
/// The service therefore holds the push record and leaves it unrunnable,
/// so no round can publish a commit whose gate blocks it,
/// while a client killed between the answer and its own record loses nothing.
#[test]
fn a_landed_commit_holds_its_push_where_no_round_runs_it() {
    let world: World = world("service-land-owed-push");
    let asked: CommitRequest = request(&world, "pushed", "pushed.txt", "pushed\n");
    let (reply, mut messages) = Reply::new();
    let (_wake, mut wakes) =
        unbounded_channel::<crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_kinds_and_a_wake::Wake>();
    let group = vec![(
        Box::new(asked.clone()),
        reply,
        Arrival {
            accepted: Instant::now(),
            read: Duration::ZERO,
        },
    )];
    let mut seq: u64 = 0;
    let mut landed: HashMap<String, String> = HashMap::new();
    let mut captures: CaptureMemory = CaptureMemory::default();
    let mut handed_back: std::collections::HashSet<String> = std::collections::HashSet::new();
    land_group(
        &world.context,
        None,
        &mut seq,
        group,
        &mut landed,
        &mut captures,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WAITING_NOTICE_AFTER,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_WATCH_NOTE_CEILING,
        &mut handed_back,
        &crate::the_background_commit_helper::the_service_program::service_shadow_draw::DrawnShadows::none_yet(),
    );
    let Some(ServiceMessage::Landed {
        commit,
        already,
        ..
    }) = messages.try_recv().ok()
    else {
        panic!("the client is answered that the commit landed");
    };
    assert!(!already);
    let git_dir: PathBuf = world.repo.join(".git");
    let work_dir: PathBuf =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
            git_dir.as_path(),
        );
    let id: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem {
        kind: WorkKind::Push,
        repository: world.repo.clone(),
        git_dir: world.repo.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: commit.clone(),
        parent: String::new(),
        created: String::new(),
        tries: 0,
        transport: false,
    }
    .id();
    assert!(
        !state_directory(work_dir.as_path(), PENDING)
            .join(id.as_str())
            .exists(),
        "no runnable push record waits for a slot: another round cannot push the commit before its gate"
    );
    assert!(
        state_directory(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_state_directories_and_claim_names::HELD
        )
        .join(id.as_str())
        .exists(),
        "the push waits where nothing drains it, until the wrapper's gate promotes it"
    );
    // The producer's decision is one rename; a refused one unlinks the held record and leaves nothing runnable.
    assert!(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_holding_the_verdicts_and_the_promotion::promote(
            work_dir.as_path(),
            id.as_str()
        ),
        "the gate's approval makes it runnable"
    );
    assert!(
        state_directory(work_dir.as_path(), PENDING)
            .join(id.as_str())
            .exists()
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_holding_the_verdicts_and_the_promotion::forget_held(
        work_dir.as_path(),
        id.as_str(),
    );
    assert!(
        wakes.try_recv().is_err(),
        "the service wakes no work of its own: the wrapper's hand-off is what asks for the push"
    );
    let _ = &world;
    // What:
    //  The fixture goes, waiting within the removal's own bound for the work this landing started beside
    //  its loop,
    //  whose threads write into `.git` after the landing has answered.
    // Why:
    //  The landing starts a shadow pool's fill and a shadow drawn ahead on threads of their own,
    //  and the blocking pool makes the markers the next batches' locks are made from;
    //  the draw wrote the tree `monochromatic-git-policy-cli-shadow-drawn/main/drawn-<uuid>` into this fixture's
    //  `.git` 5 ms after the landing returned (measured 2026-11-27),
    //  and the teardown that met one of them mid-write failed with `DirectoryNotEmpty` (issue 6568).
    //  `test_support::remove` waits the package's own removal bound for them and names whatever is still there
    //  when it runs out,
    //  so a writer that outlasts it is named by the failure instead of being lost behind a bare "not empty".
    remove(world.root.as_path());
}

/// A push whose command died before its verdict stays held through a service restart:
/// nothing releases it by judging a process,
/// and nothing drains it,
/// so nothing is pushed.
#[test]
fn a_held_push_stays_held_when_the_service_restarts() {
    let world: World = world("service-land-owed-push-restart");
    let landed: CommitRequest = request(&world, "landed", "one.txt", "one\n");
    land_with_failed_index(&world, 1, &[landed]);
    let commit: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let work_dir: PathBuf =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
            world.repo.join(".git").as_path(),
        );
    let held_name: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem {
        kind: WorkKind::Push,
        repository: world.repo.clone(),
        git_dir: world.repo.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: commit.clone(),
        parent: String::new(),
        created: String::new(),
        tries: 0,
        transport: false,
    }
    .id();
    let held: PathBuf = state_directory(
        work_dir.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_state_directories_and_claim_names::HELD,
    )
    .join(held_name.as_str());
    assert!(held.exists(), "the landing held the push");
    // The restart: the queue is drained as a service start does, and nothing about an owner is judged.
    let handlers: crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers::new(
            crate::testing::test_support::git_context(),
        );
    let _drained = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work::drain(
        world.repo.join(".git").as_path(),
        &handlers,
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::claim_time::ClaimTime::read(),
    );
    assert!(
        held.exists(),
        "the held push is still held after the restart"
    );
    assert!(
        !state_directory(work_dir.as_path(), PENDING)
            .join(held_name.as_str())
            .exists(),
        "nothing was made runnable"
    );
    remove(world.root.as_path());
}

/// Every command in the worktree says once,
/// in one line,
/// which commit is held:
/// the notice is recorded beside the push failures and taken as it is shown.
#[test]
fn every_command_says_which_commit_is_held() {
    let world: World = world("service-land-owed-push-notice");
    let landed: CommitRequest = request(&world, "landed", "one.txt", "one\n");
    land_with_failed_index(&world, 1, &[landed]);
    let commit: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let shown: Vec<String> = crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
        world.repo.join(".git").as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::NothingAsked,
        &crate::asking_the_commit_service_to_save_a_commit::held_push_release_wakes_the_service::NothingWoken,
    );
    assert_eq!(shown.len(), 1, "one line: {shown:?}");
    assert!(
        shown[0].starts_with(format!("the commit {commit} is held").as_str()),
        "the line names the commit, not the record's file name: {}",
        shown[0]
    );
    // What is known is said: the record names no command, so no verdict for the commit's checks was ever written, and the line
    //  names what still has to happen for the commit to leave this worktree.
    assert!(
        shown[0].contains("no command has said whether its checks passed"),
        "{}",
        shown[0]
    );
    assert!(
        shown[0].contains("a push you make of refs/heads/main sends it"),
        "the remedy is named: {}",
        shown[0]
    );
    assert!(!shown[0].contains("stopped"), "{}", shown[0]);
    // The state stands, so the line stands while the record does: nothing has to be written or cleared for it.
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
            world.repo.join(".git").as_path(),
            &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::NothingAsked,
            &crate::asking_the_commit_service_to_save_a_commit::held_push_release_wakes_the_service::NothingWoken
        ),
        shown,
        "the line is the record's"
    );
    // The record itself is still held: a notice is not a release.
    let work_dir: PathBuf =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
            world.repo.join(".git").as_path(),
        );
    let held_name: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem {
        kind: WorkKind::Push,
        repository: world.repo.clone(),
        git_dir: world.repo.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: commit.clone(),
        parent: String::new(),
        created: String::new(),
        tries: 0,
        transport: false,
    }
    .id();
    assert!(
        state_directory(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_state_directories_and_claim_names::HELD
        )
        .join(held_name.as_str())
        .exists(),
        "the push is still held"
    );
    remove(world.root.as_path());
}

/// What:
///  The programs a batch's requests carry are held against the record each landed commit becomes,
///  which is the record a later round looks them up by.
/// Why:
///   The values live only in this service's memory and nothing is written,
/// so the landing's key and the round's key must be the same record id;
/// a hold under a name that is not the record's would make the push search the manager's list instead of the shell's,
///  which is the defect these values exist to fix.
#[test]
fn a_batchs_programs_are_held_against_the_record_its_commit_becomes() {
    use std::ffi::OsString;
    let root: PathBuf =
        crate::testing::disposable_test_folders::fixture("service-land-owed-push-programs");
    let repo: PathBuf =
        crate::testing::test_support::fixture_repository_makers::repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let base: String = String::from("a".repeat(40));
    let commit: String = String::from("b".repeat(40));
    let intent: crate::the_background_commit_helper::landing_commits::service_journal_intent_text_and_parse::Intent =
        crate::the_background_commit_helper::landing_commits::service_journal_intent_text_and_parse::Intent {
            seq: 1,
            repository: repo.clone(),
            common_dir: git_dir.clone(),
            reference: crate::reading_what_git_saved_on_disk::finding_the_git_folders::ref_name::RefName::from_text("refs/heads/main"),
            old: base.clone(),
            new: commit.clone(),
            ids: vec![String::from("landed")],
            commits: vec![commit.clone()],
            holders: vec![String::new()],
            transports: vec![false],
            paths: Vec::new(),
            derived: false,
            cleanup: None,
            index: git_dir.join("index"),
            git_dir: git_dir.clone(),
            staging_index: None,
        };
    let programs: crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::PushPrograms =
        crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::of(&[(
            OsString::from("PATH"),
            OsString::from("/opt/git-lfs/bin:/usr/bin"),
        )]);
    crate::the_background_commit_helper::the_service_program::service_server_land_group_owed_pushes::what_a_batch_owes(
        &intent,
        &[Some(programs.clone())],
    );
    let item: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem {
            kind: WorkKind::Push,
            repository: repo.clone(),
            git_dir: git_dir.clone(),
            branch_ref: String::from("refs/heads/main"),
            oid: commit.clone(),
            parent: base,
            created: String::new(),
            tries: 0,
            transport: false,
        };
    assert_eq!(
        crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::held(
            git_dir.as_path(),
            item.id().as_str()
        ),
        Some(programs),
        "the round that runs this record finds the list of the command that asked for it"
    );
    crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::forget_every(git_dir.as_path());
    remove(root.as_path());
}

/// What:
///  The hold a batch writes before its branch moves names the command that will decide each commit's checks.
/// Why:
///   That command is the only one that may promote the record,
/// so a record naming none makes every command say the commit is held while a later push of the branch carries it
///  (`held_push_line` in `service_handoff.rs`).
/// The batch's own record is what a restart reads,
/// so the command is taken from the request the batch landed.
#[test]
fn a_batchs_hold_names_the_command_that_will_decide_the_checks() {
    let root: PathBuf =
        crate::testing::disposable_test_folders::fixture("service-land-owed-push-holder");
    let repo: PathBuf =
        crate::testing::test_support::fixture_repository_makers::repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let work_dir: PathBuf =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
            git_dir.as_path(),
        );
    let holder: String = String::from("11520000/4242/linux:1700000000");
    let base: String = String::from("a".repeat(40));
    let commit: String = String::from("b".repeat(40));
    let intent: crate::the_background_commit_helper::landing_commits::service_journal_intent_text_and_parse::Intent =
        crate::the_background_commit_helper::landing_commits::service_journal_intent_text_and_parse::Intent {
            seq: 1,
            repository: repo.clone(),
            common_dir: git_dir.clone(),
            reference: crate::reading_what_git_saved_on_disk::finding_the_git_folders::ref_name::RefName::from_text("refs/heads/main"),
            old: base.clone(),
            new: commit.clone(),
            ids: vec![String::from("landed")],
            commits: vec![commit.clone()],
            holders: vec![holder.clone()],
            paths: Vec::new(),
            derived: false,
            cleanup: None,
            index: git_dir.join("index"),
            git_dir: git_dir.clone(),
            transports: Vec::new(),
            staging_index: None,
        };
    crate::the_background_commit_helper::the_service_program::service_server_land_group_owed_pushes::hold_the_pushes_of(&intent);
    let item: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem {
            kind: WorkKind::Push,
            repository: repo.clone(),
            git_dir: git_dir.clone(),
            branch_ref: String::from("refs/heads/main"),
            oid: commit.clone(),
            parent: base,
            created: String::new(),
            tries: 0,
            transport: false,
        };
    let held: PathBuf = state_directory(
        work_dir.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_state_directories_and_claim_names::HELD,
    )
    .join(item.id());
    let text: String =
        std::fs::read_to_string(held.as_path()).expect("the batch held the commit's push");
    let holding: crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_holder_and_verdict::Holding =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_holder_and_verdict::holding_in(text.as_str());
    assert_eq!(
        holding.holder, holder,
        "the record names the command that will decide the commit's checks"
    );
    remove(root.as_path());
}

/// What:
///  A batch that never lands gives back the programs and transport settings held against its pushes,
///  with the records themselves.
/// Why:
///   The values live in this service's memory alone,
/// one of them can hold a password,
/// and a push record the batch
///  gave back can no longer run (`service_push_programs_held_in_memory`).
/// Every path that drops a batch goes through here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await whatABatchOwes(intent, [programs]); expect(held(id)).toBeDefined(); forgetWhatABatchOwes(intent); expect(held(id)).toBeUndefined();
/// ```
#[test]
fn a_batch_that_never_lands_gives_back_the_values_held_against_its_pushes() {
    use std::ffi::OsString;
    let root: PathBuf =
        crate::testing::disposable_test_folders::fixture("service-land-owed-push-programs-dropped");
    let repo: PathBuf =
        crate::testing::test_support::fixture_repository_makers::repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let base: String = String::from("a".repeat(40));
    let commit: String = String::from("b".repeat(40));
    let intent: crate::the_background_commit_helper::landing_commits::service_journal_intent_text_and_parse::Intent =
        crate::the_background_commit_helper::landing_commits::service_journal_intent_text_and_parse::Intent {
            seq: 1,
            repository: repo.clone(),
            common_dir: git_dir.clone(),
            reference: crate::reading_what_git_saved_on_disk::finding_the_git_folders::ref_name::RefName::from_text("refs/heads/main"),
            old: base.clone(),
            new: commit.clone(),
            ids: vec![String::from("landed")],
            commits: vec![commit.clone()],
            holders: vec![String::new()],
            transports: vec![true],
            paths: Vec::new(),
            derived: false,
            cleanup: None,
            index: git_dir.join("index"),
            git_dir: git_dir.clone(),
            staging_index: None,
        };
    let programs: crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::PushPrograms =
        crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::of(&[(
            OsString::from("GIT_SSH_COMMAND"),
            OsString::from("ssh -i /nowhere/control-fake"),
        )]);
    crate::the_background_commit_helper::the_service_program::service_server_land_group_owed_pushes::what_a_batch_owes(
        &intent,
        &[Some(programs)],
    );
    let id: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: commit.clone(),
        parent: base,
        created: String::new(),
        tries: 0,
        transport: true,
    }
    .id();
    assert!(
        crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::held(git_dir.as_path(), id.as_str())
            .is_some(),
        "the positive control: the values are held while the batch can still land"
    );
    crate::the_background_commit_helper::the_service_program::service_server_land_group_owed_pushes::forget_what_a_batch_owes(&intent);
    assert_eq!(
        crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::held(git_dir.as_path(), id.as_str()),
        None,
        "a record the batch gave back can no longer run, so it keeps no value"
    );
    crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::forget_every(git_dir.as_path());
    remove(root.as_path());
}
