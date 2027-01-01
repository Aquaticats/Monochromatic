//! What:
//!  Controls for a restart that finds an open batch whose commit a reference lock held off the branch,
//!  while the branch another session made has moved:
//!  the settlement replays the commit,
//!  rewrites the batch's intent to name the commit it put on the branch,
//!  and leaves what the batch still owes.
//! Why:
//!  The restart decides what to do with an open batch from the branch,
//!  and the branch it reads says nothing about a commit the settlement replayed a moment before:
//!  reading the intent it parsed *before* the settlement therefore decides about a commit the branch does not name,
//!  drops the batch,
//!  and with it deletes the owed index repair of a commit that is on the branch
//!  (a Kimi K3.1 Pro audit of every wait since `0.6.1-alpha.8`,
//! its second finding).
//!  The owner's rule is "never discard user data",
//!  so the control asks for the two records by name:
//!  the repaid commit's intent and the record of the index update it still owes.
//!  A hold the settlement finishes in one go is the other end of this path:
//!  every obligation is met,
//!  the record and the intent are gone,
//!  and a restart that says nothing about it leaves the person who asked what became of the batch with no answer
//!  (a Kimi K3.1 Pro review of the jam-fix integration,
//! its finding that a settled held batch is left out of the report).

use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Holding,
    hold,
};

use crate::what_a_landed_commit_owes_the_index::owed_index_update;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::recover;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::{
    Handled,
    RecoveryReport,
};
use crate::the_background_commit_helper::landing_commits::service_land_start::witness_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use crate::the_background_commit_helper::landing_commits::service_journal::{
    Recovery,
    write_intent,
    write_start,
};
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    OPEN_EXTENSION,
    batch_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::{
    Intent,
    parse_intent,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::{
    Path,
    PathBuf,
};

/// The file the held commit changes.
const THE_HELD_FILE: &str = "held.txt";

/// The subject of the commit a held batch lands.
const THE_HELD_SUBJECT: &str = "the held edit";

/// The file another session changes while the reference lock stood.
const THE_OTHER_FILE: &str = "other.txt";

/// The subject of the commit another session lands while the lock stood.
const THE_OTHER_SUBJECT: &str = "another session";

/// The batch number every record of this control belongs to.
const SEQ: u64 = 1;

/// A repository of this control's own,
/// with one commit,
/// and the journal its batches are recorded in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = { root, repo, journal, context };
/// ```
struct World {
    /// This control's fixture directory.
    root: PathBuf,
    /// The worktree the batch lands in.
    repo: PathBuf,
    /// The context the recovery runs in.
    context: LandContext,
}

impl Drop for World {
    fn drop(&mut self) {
        remove(self.root.as_path());
    }
}

/// The repository,
/// journal and recovery context of one control.
fn world(name: &str) -> World {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal");
    let git_dir: PathBuf = repo.join(".git");
    let context: LandContext = LandContext {
        git: GitContext {
            common_dir: Some(git_dir),
            ..crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context()
        },
        journal,
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    return World {
        root,
        repo,
        context,
    };
}

/// The commit the branch names.
fn head_of(repo: &Path) -> String {
    return git_text(repo, &["rev-parse", "HEAD"]).trim().to_owned();
}

/// The subjects of the newest commits on the branch,
/// newest first.
fn subjects(repo: &Path) -> String {
    return git_text(repo, &["log", "--format=%s", "HEAD"]);
}

/// What:
///  A commit made on the branch and taken back off it,
///  with the batch's open intent,
///  the index witness its landing recorded,
///  the record of the index update it owes,
///  and the held record a refused reference lock leaves.
/// Why:
///  This is the state a restart reads,
/// and this control makes it the way a landing that met a lock makes it,
///  so no stand-in stands for the record the settlement rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = heldBatch(world); owedIndex.write(ofIntent(intent));
/// ```
fn held_batch(world: &World) -> Held {
    let repo: PathBuf = world.repo.clone();
    let git_dir: PathBuf = repo.join(".git");
    let base: String = head_of(repo.as_path());
    std::fs::write(repo.join(THE_HELD_FILE), b"the held edit\n").expect("the held edit");
    git(repo.as_path(), &["add", "--", THE_HELD_FILE]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", THE_HELD_SUBJECT],
    );
    let held_commit: String = head_of(repo.as_path());
    // The branch write was refused, so the commit is only on the batch's own side reference and the branch stayed where it was.
    git(
        repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference(SEQ).as_str(),
            held_commit.as_str(),
        ],
    );
    git(
        repo.as_path(),
        &["reset", "--hard", "--quiet", base.as_str()],
    );
    // The person's worktree still holds the bytes the commit captured.
    std::fs::write(repo.join(THE_HELD_FILE), b"the held edit\n")
        .expect("the edit stays in the worktree");
    let intent: Intent = Intent {
        seq: SEQ,
        repository: repo.clone(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base,
        new: held_commit.clone(),
        ids: vec![String::from("request-1")],
        commits: vec![held_commit],
        holders: vec![String::new()],
        paths: vec![THE_HELD_FILE.as_bytes().to_vec()],
        derived: false,
        cleanup: None,
        index: git_dir.join("index"),
        git_dir: git_dir.clone(),
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
    write_intent(world.context.journal.as_path(), &intent).expect("the intent");
    write_start(
        world.context.journal.as_path(),
        SEQ,
        &witness_of(intent.index.as_path()).expect("the index file"),
    )
    .expect("the witness");
    // The landing writes the record of the index update it will owe before it moves the branch, so it is here whether or not the
    //  branch write was refused.
    owed_index_update::write(
        &crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::of_intent(
            &intent,
        ),
    );
    let holding: Holding<'_> = Holding {
        journal: world.context.journal.as_path(),
        repository: repo.as_path(),
        common_dir: git_dir.as_path(),
        git_dir: git_dir.as_path(),
        index: intent.index.as_path(),
        reference: &intent.reference,
        seq: SEQ,
        intent: &intent,
        locks: vec![git_dir.join("refs/heads/main.lock")],
        reflog: b"commit: the held edit".as_slice(),
        named_paths: Vec::new(),
    };
    return hold(holding).expect("the held record");
}

/// The intent the journal holds open for batch `seq`.
fn open_intent(world: &World) -> Option<Intent> {
    let text: String = std::fs::read_to_string(batch_path(
        world.context.journal.as_path(),
        SEQ,
        OPEN_EXTENSION,
    ))
    .ok()?;
    return parse_intent(text.as_str());
}

/// What:
///  A restart whose settlement replays a held commit onto a branch another session moved keeps the
///  intent that now names the replayed commit and the record of the index update the batch still owes,
///  and the next restart finishes them.
/// Why:
///  The commit is on the branch,
///  so its index update is owed,
///  and deleting the record of it makes the next commit record the landed change's paths in reverse
///  (`owed_index_update.rs`,
/// its first paragraphs).
///  The settlement cannot install the index here (the same step a second program holding `index.lock`
///  leaves unfinished),
///  so what the record is for is exactly the state this control makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reports = recover(world.context); expect(owedRecord).toBeExisting(); expect(openIntent().new).toBe(replayed); hooks.clearFailures(); recover(world.context); expect(status()).toEqual('');
/// ```
#[test]
fn a_restart_that_replayed_a_held_commit_keeps_the_index_update_it_owes() {
    let world: World = world("land-finish-held-replayed");
    let held: Held = held_batch(&world);
    // The branch moved while the reference lock stood, and the replayed commit has to go on top of it.
    std::fs::write(
        world.repo.join(THE_OTHER_FILE),
        b"the other session's file\n",
    )
    .expect("the other session's file");
    git(world.repo.as_path(), &["add", "--", THE_OTHER_FILE]);
    git(
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message",
            THE_OTHER_SUBJECT,
            "--",
            THE_OTHER_FILE,
        ],
    );
    let moved: String = head_of(world.repo.as_path());
    // The index install is the step another program holding `index.lock` leaves unfinished, and Git cannot be made to fail
    //  there on demand, so a control names the point (`service_fault.rs`).
    hooks::fail_at("build-index");
    let reports: Vec<RecoveryReport> = recover(&world.context);
    hooks::clear_failures();
    let owed: PathBuf =
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
            world.repo.join(".git").as_path(),
            SEQ,
        );
    let fresh: Option<Intent> = open_intent(&world);
    let said: String = format!("{reports:?}");
    assert!(
        owed.exists(),
        "the index update the landed commit owes is kept: {} ({said})",
        owed.display()
    );
    let named: Option<String> = fresh.as_ref().map(|intent| {
        return intent.new.clone();
    });
    assert!(
        named.is_some(),
        "the batch's intent stays open and names the commit the branch took: {said}"
    );
    assert_ne!(
        named.as_deref(),
        Some(held.new.as_str()),
        "the intent names the commit the settlement replayed, not the one it started from"
    );
    assert_eq!(
        subjects(world.repo.as_path()),
        format!("{THE_HELD_SUBJECT}\n{THE_OTHER_SUBJECT}\ninitial"),
        "the held commit landed on the branch as it moved"
    );
    assert_ne!(
        head_of(world.repo.as_path()),
        moved,
        "the branch names the replayed commit"
    );
    // The next restart finds the batch where the settlement left it, finishes the index update it owes, and marks it done.
    let afterwards: Vec<RecoveryReport> = recover(&world.context);
    assert!(
        !owed.exists(),
        "the owed record goes once its update is installed: {afterwards:?}"
    );
    assert!(
        open_intent(&world).is_none(),
        "the intent is marked done once nothing is owed: {afterwards:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index shows the landing"
    );
}

/// What:
///  A restart that finishes a held batch in one go reports it as finished,
///  with its branch moved and nothing left owed.
/// Why:
///  The settlement removes the held record when nothing is owed and marks the batch done by renaming its intent,
///  so a record of the batch can no longer be read afterwards;
///  a restart that reports only the batches whose intent it still reads says nothing about the one it just finished.
///  `git monochromatic-git-policy-cli service settle-earlier-batches` builds its whole answer from these reports:
///  a batch in neither the settled list nor the unanswered one is printed nowhere,
///  and the command ends with empty standard output and exit 0 after it changed the worktree
///  (`earlier_service_journal_adopted.rs`,
/// `settle_on_request`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reports = recover(context); expect(reports).toEqual([{ seq: 1, decision: 'finish', handled: 'finished' }]);
/// ```
#[test]
fn a_hold_the_restart_finishes_is_reported_as_finished() {
    let world: World = world("land-finish-held-finished");
    let held: Held = held_batch(&world);
    let reports: Vec<RecoveryReport> = recover(&world.context);
    assert_eq!(
        reports,
        vec![RecoveryReport {
            seq: SEQ,
            repository: world.repo.clone(),
            decision: Recovery::Finish,
            handled: Handled::Finished,
        },],
        "the batch this restart landed and finished is reported"
    );
    assert_eq!(
        head_of(world.repo.as_path()),
        held.new,
        "the report is about a batch whose branch really moved"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index shows the landing"
    );
    assert!(
        !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::path_of(world.repo.join(".git").as_path(), SEQ)
            .exists(),
        "nothing of the hold is left"
    );
}
