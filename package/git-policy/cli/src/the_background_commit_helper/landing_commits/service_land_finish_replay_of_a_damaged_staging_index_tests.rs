//! Controls for a restart that replays the index update of an open batch whose intent names an index the commit was
//! staged through,
//! when a power cut left that index empty,
//! torn or absent.
//! Why:
//!   The intent is written durably after the client published its staging index
//!  (`service_land_record_the_batch.rs`,
//!  `write_intent` at `service_journal.rs`),
//!  so a power cut between them can leave the intent naming a file the page cache lost.
//!  The restart reads that file in one place only,
//!  as the stat data the landing may carry (`index_reset_worktree_stat_carried.rs`,
//!  `staged_entries`),
//!  and every shape it cannot read as an index leaves every path to the proof.
//!  What the rule asks a sync removal to show is that the next command proceeds at once and loses nothing:
//!  no wait and no refusal here,
//!  the person's files as they wrote them,
//!  the real index showing the landed commit,
//!  and that commit whole on the branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reports = recover(context); // [{ decision: 'finish' }]: the batch is settled, not left open
//! ```

use super::tests::{
    World,
    land_with_failed_index,
    request,
    world,
};
use super::*;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::RecoveryReport;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::recover;
use crate::the_background_commit_helper::landing_commits::service_journal::write_intent;
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    OPEN_EXTENSION,
    batch_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::parse_intent;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;

/// The shapes a power cut can leave a file in.
#[derive(Clone, Copy)]
enum Shape {
    /// The file is there and holds nothing.
    Empty,
    /// The file holds the first half of what it held.
    Torn,
    /// The file is not there at all.
    Absent,
}

impl Shape {
    /// The name this shape is reported under.
    fn name(self) -> &'static str {
        return match self {
            Shape::Empty => "an empty",
            Shape::Torn => "a torn",
            Shape::Absent => "an absent",
        };
    }
}

/// The intent of batch `seq`,
/// as the journal holds it.
fn open_intent(
    world: &World,
    seq: u64,
) -> Intent {
    let text: String = std::fs::read_to_string(batch_path(
        world.context.journal.as_path(),
        seq,
        OPEN_EXTENSION,
    ))
    .expect("the open intent");
    return parse_intent(text.as_str()).expect("a readable intent");
}

/// The decisions a recovery recorded,
/// by batch.
fn decisions(reports: &[RecoveryReport]) -> Vec<(u64, Recovery)> {
    return reports
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
}

/// The bytes of a real index file of the world's repository,
/// which is what the staging index held before the power cut.
fn an_index_file(world: &World) -> Vec<u8> {
    return std::fs::read(world.repo.join(".git/index")).expect("the repository's own index");
}

/// What:
///  Lands a batch whose index build failed,
///  leaves the index its intent names in `shape`,
///  and runs the restart of a service whose journal holds that batch.
/// Why:
///   The landing leaves the batch open with its commit on the branch and its index not installed,
///  which is the state a power cut in the middle of that index update leaves,
///  and `recover` is the restart the next command runs (`service_land_finish.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reports = landThenDamageThenRecover(shape);
/// ```
fn replayed_with_a_staging_index_in(
    world_name: &str,
    shape: Shape,
) {
    let world: World = world(world_name);
    let landed: CommitRequest = request(&world, "kept", "kept.txt", "kept\n");
    land_with_failed_index(&world, 1, &[landed]);
    let staging: PathBuf = world.root.join("staging-index");
    let whole: Vec<u8> = an_index_file(&world);
    match shape {
        Shape::Empty => {
            std::fs::write(&staging, b"").expect("an empty staging index");
        }
        Shape::Torn => {
            let torn: &[u8] = whole.get(..whole.len() / 2).expect("half of an index file");
            std::fs::write(&staging, torn).expect("a torn staging index");
        }
        Shape::Absent => {}
    }
    // The intent the restart reads names the file the power cut left, which is what a real intent does.
    let mut named: Intent = open_intent(&world, 1);
    named.staging_index = Some(staging.clone());
    write_intent(world.context.journal.as_path(), &named)
        .expect("the intent names the staging index");
    let owed: PathBuf =
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
            world.repo.join(".git").as_path(),
            1,
        );
    assert!(
        owed.exists(),
        "{}: the batch owes the index update the failed build did not make",
        shape.name()
    );
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let reports: Vec<RecoveryReport> = recover(&world.context);
    // What: the next command proceeds at once, which is the restart finishing the batch and not leaving it open.
    assert_eq!(
        decisions(&reports),
        vec![(1, Recovery::Finish)],
        "{}: the restart finishes the batch whose staging index it cannot read",
        shape.name()
    );
    assert!(
        !owed.exists(),
        "{}: nothing is left owed, so no later command waits or stops for it",
        shape.name()
    );
    assert!(
        !batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "{}: the batch is settled in the journal",
        shape.name()
    );
    assert!(
        !world.repo.join(".git/index.lock").exists(),
        "{}: no index lock is left for the next command",
        shape.name()
    );
    // What: nothing this rule protects is lost.
    assert_eq!(
        std::fs::read_to_string(world.repo.join("kept.txt")).expect("the person's file"),
        String::from("kept\n"),
        "{}: the person's worktree file is the bytes they wrote",
        shape.name()
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "{}: the real index shows the landed commit and no staged difference",
        shape.name()
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "{}: the branch still holds the commit the landing made",
        shape.name()
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "-1", "--format=%s"]),
        "message of kept",
        "{}: the commit on the branch is the batch's own, whole",
        shape.name()
    );
    assert!(
        git_text(world.repo.as_path(), &["ls-tree", "HEAD", "--", "kept.txt"],)
            .contains("kept.txt"),
        "{}: the landed commit holds the person's path",
        shape.name()
    );
    // A record naming an index this process cannot read as an index is no index to carry from: the file stays as it was.
    if !matches!(shape, Shape::Absent) {
        let left: Vec<u8> = std::fs::read(&staging).expect("the staging index is left in place");
        assert_eq!(
            left,
            match shape {
                Shape::Empty => Vec::<u8>::new(),
                Shape::Torn => {
                    whole
                        .get(..whole.len() / 2)
                        .expect("half of an index file")
                        .to_vec()
                }
                Shape::Absent => Vec::new(),
            },
            "{}: the file the restart cannot read as an index is left as the power cut left it",
            shape.name()
        );
    }
    remove(world.root.as_path());
}

/// A batch whose intent names an empty staging index is finished by the restart,
/// which reads the worktree for every path.
#[test]
fn an_empty_staging_index_the_intent_names_does_not_stop_the_replay() {
    replayed_with_a_staging_index_in("replay-staging-empty", Shape::Empty);
}

/// A batch whose intent names a torn staging index is finished by the restart,
/// which reads the worktree for every path.
#[test]
fn a_torn_staging_index_the_intent_names_does_not_stop_the_replay() {
    replayed_with_a_staging_index_in("replay-staging-torn", Shape::Torn);
}

/// A batch whose intent names a staging index that is not there is finished by the restart,
/// which reads the worktree for every path.
#[test]
fn an_absent_staging_index_the_intent_names_does_not_stop_the_replay() {
    replayed_with_a_staging_index_in("replay-staging-absent", Shape::Absent);
}
