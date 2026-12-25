//! The order of notices for each system,
//! played by calling the record the way that system's code does.

/// Import what is under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watched } from './state.ts'; import type { Notice } from './notice.ts';
/// ```
use crate::{
    notice::Notice,
    state::Watched,
};
/// Import the owned path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import the queue between threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
};
/// Import points and lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Longer than any step of these tests takes,
/// so reaching it means the step never happened.
const PATIENCE: Duration = Duration::from_secs(10);
/// A deadline short enough to pass during a test.
const SHORT: Duration = Duration::from_millis(100);

/// A watched drive mounted at `/drive`,
/// and the caller's end of the queue.
/// What:
///     `(A, B)` is a pair,
/// like a TypeScript tuple `[A, B]`.
/// Why:
///     Every test starts here.
fn mounted(deadline: Duration) -> (Watched, Receiver<Notice>) {
    let (sender, notices) = mpsc::channel();
    return (
        Watched::new(sender, deadline, PathBuf::from("/drive")),
        notices,
    );
}

/// The next notice as one word and a mount point,
/// or "nothing".
fn next(notices: &Receiver<Notice>) -> String {
    // What: `match` picks by the shape of the value; `try_recv` takes a message only if one is there.
    // Why: comparing words keeps each test's expectation on one line.
    return match notices.try_recv() {
        Ok(Notice::UnmountRequested {
            ..
        }) => String::from("asked"),
        Ok(Notice::LetGoWithoutAnswer {
            ..
        }) => String::from("let go"),
        Ok(Notice::RemovalCancelled {
            ..
        }) => String::from("cancelled"),
        Ok(Notice::Removed {
            mount_point,
        }) => format!("removed {}", mount_point.display()),
        Ok(Notice::Mounted {
            mount_point,
        }) => format!("mounted {}", mount_point.display()),
        Ok(Notice::CannotTell {
            ..
        }) => String::from("cannot tell"),
        Err(_) => String::from("nothing"),
    };
}

/// Play a system that waits (macOS,
/// Windows) with a caller that does `reply` with the answer,
/// and give back the notices that followed the question.
/// What:
///     `fn(Notice)` is a function value.
/// `thread::spawn` runs the waiting call beside the test,
///     and `recv_timeout` on `done` bounds it.
/// Why:
///     A wait that never ends must fail the test instead of hanging it.
fn ask_and_wait(
    deadline: Duration,
    reply: fn(Notice),
) -> String {
    let (mut watched, notices) = mounted(deadline);
    let (finished, done) = mpsc::channel();
    std::thread::spawn(move || {
        watched.removal_asked(true);
        return finished.send(());
    });
    // What: `expect` ends the test with this message when there is no value.
    // Why: both steps have to happen.
    let asked = notices.recv_timeout(PATIENCE).expect("a question");
    reply(asked);
    done.recv_timeout(PATIENCE)
        .expect("the system was never told to go on");
    return next(&notices);
}

/// The word "closed" ends the wait with nothing more to say.
#[test]
fn an_answer_lets_the_system_go_on() {
    let after = ask_and_wait(PATIENCE * 2, |notice| {
        if let Notice::UnmountRequested {
            answer,
            ..
        } = notice
        {
            answer.closed();
        }
    });
    assert_eq!(after, "nothing");
}

/// A caller that keeps the answer and says nothing does not block past the deadline.
#[test]
fn a_silent_caller_is_left_behind_after_the_deadline() {
    let after = ask_and_wait(SHORT, |notice| return std::mem::forget(notice));
    assert_eq!(after, "let go");
}

/// A caller that drops the answer is not waited for.
#[test]
fn a_dropped_answer_ends_the_wait() {
    let after = ask_and_wait(PATIENCE * 2, drop);
    assert_eq!(after, "let go");
}

/// Linux asks without waiting;
/// retries within the quiet while are not asked again;
/// the cancellation comes after the quiet while,
/// and a later try asks again.
#[test]
fn retries_are_one_question_until_the_quiet_while_passes() {
    let (mut watched, notices) = mounted(PATIENCE);
    let quiet = Duration::from_secs(5);
    let start = Instant::now();
    watched.removal_asked(false);
    assert_eq!(next(&notices), "asked");
    watched.expect_gone_within(quiet, start);
    watched.removal_asked(false);
    assert_eq!(next(&notices), "nothing");
    // The retry put the cancellation off.
    watched.time_passed(start + quiet * 2);
    assert_eq!(next(&notices), "nothing");
    watched.expect_gone_within(quiet, start);
    watched.time_passed(start + quiet / 2);
    assert_eq!(next(&notices), "nothing");
    assert_eq!(watched.wait_for(start), Some(quiet));
    watched.time_passed(start + quiet);
    assert_eq!(next(&notices), "cancelled");
    watched.removal_asked(false);
    assert_eq!(next(&notices), "asked");
}

/// A drive that goes,
/// announced or not,
/// is told once;
/// away it is never asked about;
/// back it is told where.
#[test]
fn a_drive_goes_and_comes_back() {
    let (mut watched, notices) = mounted(PATIENCE);
    watched.seen_at(None);
    watched.seen_at(None);
    assert_eq!(next(&notices), "removed /drive");
    assert_eq!(next(&notices), "nothing");
    watched.removal_asked(false);
    assert_eq!(next(&notices), "nothing");
    watched.seen_at(Some(PathBuf::from("/elsewhere")));
    assert_eq!(next(&notices), "mounted /elsewhere");
}

/// A drive letter change moves the mount point without the drive going away:
/// the old name is removed and the new one is mounted.
#[test]
fn a_mount_point_that_moves_tells_removed_then_mounted() {
    let (mut watched, notices) = mounted(PATIENCE);
    watched.seen_at(Some(PathBuf::from("E:\\")));
    assert_eq!(next(&notices), "removed /drive");
    assert_eq!(next(&notices), "mounted E:\\");
}

/// Windows says outright that a removal was called off;
/// an unasked drive has nothing to cancel.
#[test]
fn a_called_off_removal_is_told_only_after_a_question() {
    let (mut watched, notices) = mounted(PATIENCE);
    watched.removal_cancelled();
    assert_eq!(next(&notices), "nothing");
    watched.removal_asked(false);
    assert_eq!(next(&notices), "asked");
    watched.removal_cancelled();
    assert_eq!(next(&notices), "cancelled");
}
