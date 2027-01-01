//! Controls for two settlements of one held record meeting at once:
//!  the commit lands once.
use super::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};
use crate::the_background_commit_helper::landing_commits::service_journal::{
    write_intent,
    write_start,
};
use crate::the_background_commit_helper::landing_commits::service_land_start::witness_of;
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference;
use crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Holding,
    hold,
};

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// How long the two sides of the race are given to meet at their barrier.
const A_BARRIER_IS_MET_WITHIN: Duration = Duration::from_secs(30);

fn met_at_the_barrier(barrier: Arc<std::sync::Barrier>) -> Option<std::sync::BarrierWaitResult> {
    return finished_within_at(A_BARRIER_IS_MET_WITHIN, move || return barrier.wait());
}

/// The file the held commit changes.
const EDITED: &str = "a.txt";

#[test]
fn two_settlements_of_one_record_at_once_land_it_once() {
    let root: PathBuf = fixture("held-service-at-once");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let git_dir: PathBuf = repo.join(".git");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal");
    let context: LandContext = LandContext {
        git: GitContext {
            real_git: PathBuf::from("/usr/bin/git"),
            overlay: Vec::new(),
            global_prefix: Vec::new(),
            common_dir: Some(git_dir.clone()),
            step_record: crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord::nothing(),
        },
        journal: journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    std::fs::write(repo.join(EDITED), b"one\n").expect("the edit");
    git(repo.as_path(), &["add", "--", EDITED]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", "held one"],
    );
    let commit: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(
        repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            kept_reference(1).as_str(),
            commit.as_str(),
        ],
    );
    git(
        repo.as_path(),
        &["reset", "--hard", "--quiet", base.as_str()],
    );
    std::fs::write(repo.join(EDITED), b"one\n").expect("the edit stays");
    let intent: Intent = Intent {
        seq: 1,
        repository: repo.clone(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base.clone(),
        new: commit.clone(),
        ids: vec![String::from("request-1")],
        commits: vec![commit.clone()],
        holders: vec![String::new()],
        paths: vec![EDITED.as_bytes().to_vec()],
        derived: false,
        cleanup: None,
        index: git_dir.join("index"),
        git_dir: git_dir.clone(),
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
    write_intent(journal.as_path(), &intent).expect("the intent");
    write_start(
        journal.as_path(),
        1,
        &witness_of(intent.index.as_path()).expect("the index file"),
    )
    .expect("the witness");
    let holding: Holding<'_> = Holding {
        journal: journal.as_path(),
        repository: repo.as_path(),
        common_dir: git_dir.as_path(),
        git_dir: git_dir.as_path(),
        index: intent.index.as_path(),
        reference: &intent.reference,
        seq: 1,
        intent: &intent,
        locks: vec![git_dir.join("refs/heads/main.lock")],
        reflog: b"commit: held".as_slice(),
        named_paths: Vec::new(),
    };
    let _held: Held = hold(holding).expect("the held record");
    let barrier: Arc<std::sync::Barrier> = Arc::new(std::sync::Barrier::new(2));
    std::thread::scope(|scope| {
        let service_side = scope.spawn(|| {
            let mut service: HeldService = HeldService::at_start(&[]);
            let (sender, mut receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
                tokio::sync::mpsc::unbounded_channel();
            let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let mut counted: bool = false;
            assert!(
                met_at_the_barrier(Arc::clone(&barrier)).is_some(),
                "the service side met the barrier within {A_BARRIER_IS_MET_WITHIN:?}"
            );
            let _wait: HeldWait = service.look(
                &context,
                None,
                Some(repo.join(".git").as_path()),
                &sender,
                &busy,
                &mut counted,
            );
            let _ = receiver.try_recv();
        });
        let command_side = scope.spawn(|| {
            assert!(
                met_at_the_barrier(Arc::clone(&barrier)).is_some(),
                "the command side met the barrier within {A_BARRIER_IS_MET_WITHIN:?}"
            );
            let (records, _) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
            for held in records {
                let _ = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::one(
                    &context.git,
                    &held,
                    Clearing::Proved,
                );
            }
        });
        service_side.join().expect("the service side");
        command_side.join().expect("the command side");
    });
    assert_eq!(subjects(repo.as_path()), "base\nheld one");
    remove(root.as_path());
}

fn subjects(repo: &Path) -> String {
    return git_text(repo, &["log", "--reverse", "--format=%s", "HEAD"]);
}
