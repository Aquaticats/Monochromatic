//! Controls for two settlements of one held record meeting at once:
//!  the commit lands once.
use super::*;
use super::support_tests::*;
use crate::the_background_commit_helper::landing_commits::service_journal::{
    write_intent,
    write_start,
};
use crate::the_background_commit_helper::landing_commits::service_land_start::witness_of;
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Held,
    Holding,
    hold,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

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
    };
    let _held: Held = hold(holding).expect("the held record");
    let arrived: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
    let ready: std::sync::Condvar = std::sync::Condvar::new();
    let wait_at_start = || return wait_at_the_start_here(2, &arrived, &ready);
    std::thread::scope(|scope| {
        let service_side = scope.spawn(|| {
            let mut service: HeldService = HeldService::at_start(&[]);
            let (sender, mut receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
                tokio::sync::mpsc::unbounded_channel();
            let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let mut counted: bool = false;
            wait_at_start();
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
            wait_at_start();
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

/// What:
///  Waits at a start line of `parties` callers,
///  giving the wait a bound of its own.
/// Why:
///  A barrier wait a panicking thread never reaches would hold the control for ever,
///  so the wait ends at PATIENCE and says how many arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitAtTheStartHere(parties, arrived, ready) { count += 1; if (count >= parties) notifyAll(); else while (count < parties) waitTimeout(ready, PATIENCE); }
/// ```
fn wait_at_the_start_here(
    parties: usize,
    arrived: &std::sync::Mutex<usize>,
    ready: &std::sync::Condvar,
) {
    let deadline: std::time::Instant = std::time::Instant::now() + PATIENCE;
    let mut count = arrived.lock().expect("the start count");
    *count += 1;
    if *count >= parties {
        ready.notify_all();
        return;
    }
    while *count < parties {
        let remaining: std::time::Duration =
            deadline.saturating_duration_since(std::time::Instant::now());
        let (guard, timed_out) = ready
            .wait_timeout(count, remaining)
            .expect("the start wait");
        count = guard;
        assert!(
            !(timed_out.timed_out() && *count < parties),
            "the start line ended at its bound with {} of {parties} arrived",
            *count
        );
    }
}

fn subjects(repo: &Path) -> String {
    return git_text(repo, &["log", "--reverse", "--format=%s", "HEAD"]);
}
