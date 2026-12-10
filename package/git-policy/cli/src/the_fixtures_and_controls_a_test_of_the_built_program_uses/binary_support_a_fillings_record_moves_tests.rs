//! What:
//!  The controls of the watch a look at a work directory keeps:
//!  the move it reports while the wait it feeds is asleep,
//!  the folder that appears under a look no watch covered,
//!  and the watch that ended.
//! Why:
//!  The quiet answer a look gives is the whole of what keeps the reader from calling a moving record a failure,
//!  and it rests on the watch alone:
//!  a move another thread makes while the wait is between looks must reach it,
//!  a folder that did not exist when the look armed must not be taken for an empty one,
//!  and a watch that ended must not answer that nothing moved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const moves = new TheRecordsMoves(work); moves.armAndDrain(); expect(moves.nothingMovedSinceTheLook()).toBe(true);
//! ```

/// The watch itself and what one look reads,
/// which these controls are of.
use super::{
    STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH,
    TheRecordsMoves,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// The disposable fixture directory,
/// its removal,
/// and the record it holds.
use crate::support_fixture_service::Fixture;
/// The states a record is moved between,
/// which are the queue's own words for them.
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    HELD,
    PENDING,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// How long one of these controls waits for a move another thread makes.
/// Why:
///  A thread that sleeps 20 ms before it moves the record is 250 times inside this bound,
///  so the control measures whether the watch reports the move and not how fast the host woke a thread.
const A_MOVE_IS_WAITED_FOR: std::time::Duration = std::time::Duration::from_secs(5);

/// What:
///  A work directory of its own with every state folder a look reads,
///  and one record standing in `pending`.
/// Why:
///  A look arms a watch on each of these folders,
///  so a control of the watch needs the same tree the reader meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { fixture, work } = aWorkDirectory('a-watch-of-its-own');
/// ```
fn a_work_directory(label: &str) -> (Fixture, PathBuf) {
    let made: Fixture = fixture(label);
    let git_dir: PathBuf = made.root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory");
    let work: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir.as_path());
    for &state in STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH {
        std::fs::create_dir_all(work.join(state)).expect("a state folder");
    }
    // What: one record of the kind the queue holds, whose name is its own.
    // Why:  a folder that holds a file is the folder a move is made out of.
    let record: PathBuf = work.join(PENDING).join("prewarm-0");
    std::fs::write(record, "a record a control moves\n").expect("the record");
    return (made, work);
}

/// What:
///  Where the record of this work directory stands,
///  or nothing when no state folder holds it.
/// Why:
///  A control of the watch reads where its move put the record,
///  so a move that did not happen is told apart from one the watch reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = states.find((state) => existsSync(join(work, state, 'prewarm-0')));
/// ```
fn where_the_record_stands(work: &Path) -> Option<&'static str> {
    for &state in STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH {
        if work.join(state).join("prewarm-0").is_file() {
            return Some(state);
        }
    }
    return None;
}

/// What:
///  A move another thread makes while the wait of a look is asleep is reported by the watch,
///  and the look that follows is not quiet.
/// Why:
///   This is the window no order closes:
/// a record that moves between two looks is seen by the second of them only if the wait is woken by the move,
/// and a wait that slept a fixed pause instead would answer at the pause whatever the queue did.
/// The mover sleeps 20 ms so the wait is already blocked when the move is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(moves.aMoveWithin(5_000)).toBe(true); expect(moves.nothingMovedSinceTheLook()).toBe(false);
/// ```
#[test]
fn the_watch_reports_a_move_another_thread_makes_while_the_wait_is_asleep() {
    let (made, work) = a_work_directory("a-watch-of-the-moves-it-reports");
    let mut moves: TheRecordsMoves = TheRecordsMoves::watching(work.as_path());
    moves.arm_and_drain();
    assert!(
        moves.nothing_moved_since_the_look(),
        "a queue nothing has touched since the look armed is quiet"
    );
    let from: PathBuf = work.join(PENDING).join("prewarm-0");
    let into: PathBuf = work.join(DONE).join("prewarm-0");
    let mover = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::rename(from.as_path(), into.as_path()).expect("the record settles");
    });
    let came: bool = moves.a_move_within(A_MOVE_IS_WAITED_FOR);
    mover.join().expect("the thread that moves the record ends");
    assert!(
        came,
        "the watch reported the move another thread made, rather than sleeping to its bound while the queue changed"
    );
    assert_eq!(
        where_the_record_stands(work.as_path()),
        Some(DONE),
        "the record the control moved stands in done"
    );
    assert!(
        !moves.nothing_moved_since_the_look(),
        "the move the wait woke on is still in the queue, so the look that follows is no quiet look"
    );
    remove(&made);
}

/// What:
///  A folder that did not exist when a look armed is no empty folder when it appears under that look.
/// Why:
///  The look cannot watch a folder that is not there,
///  so a state folder made after the arm is a folder a record could move into unseen:
///  the work directory here is made after the arm,
///  which is the case where no watch of the look covers its children at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moves = new TheRecordsMoves(absentWorkDirectory); moves.armAndDrain(); mkdirSync(absentWorkDirectory); expect(moves.nothingMovedSinceTheLook()).toBe(false);
/// ```
#[test]
fn a_folder_that_appears_under_a_look_is_no_quiet_answer() {
    let made: Fixture = fixture("a-watch-of-a-folder-that-appears");
    let work: PathBuf = made
        .root
        .join("repo/.git")
        .join("a-queue-that-is-not-made-yet");
    let mut moves: TheRecordsMoves = TheRecordsMoves::watching(work.as_path());
    moves.arm_and_drain();
    std::fs::create_dir_all(work.join(PENDING).as_path()).expect("the queue appears");
    assert!(
        !moves.nothing_moved_since_the_look(),
        "the work directory and a state folder appeared after the look armed, so the look that found nothing covered no \
         folder the record could be in"
    );
    remove(&made);
}

/// What:
///  A watch that ended is no quiet answer.
/// Why:
///  A folder the kernel dropped a watch on reports nothing more,
///  so a look that kept such a watch would answer that nothing moved while it cannot know:
///  the removed folder here is one a fixture's teardown removes under a wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moves.armAndDrain(); rmdirSync(join(work, 'held')); expect(moves.nothingMovedSinceTheLook()).toBe(false);
/// ```
#[test]
fn a_watch_that_ended_is_no_quiet_answer() {
    let (made, work) = a_work_directory("a-watch-that-ends");
    let mut moves: TheRecordsMoves = TheRecordsMoves::watching(work.as_path());
    moves.arm_and_drain();
    std::fs::remove_dir(work.join(HELD).as_path()).expect("the held folder goes");
    assert!(
        !moves.nothing_moved_since_the_look(),
        "the folder the watch held was removed under the look, so the look cannot answer that nothing moved"
    );
    remove(&made);
}
