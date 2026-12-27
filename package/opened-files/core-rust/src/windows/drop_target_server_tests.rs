//! Tests of the drop target server's bounded readiness wait.
//! A thread that never answers must not hold the start.

/// Imports the message channel used by the silent test thread.
/// What:
///     `mpsc` sends the ready report and the release signal between test threads.
/// Why:
///     The test holds a thread before it sends anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: message channels between threads.
/// ```
use std::sync::mpsc;
/// Imports the thread spawner.
/// What:
///     `thread::spawn` starts the silent test thread.
/// Why:
///     The readiness wait must leave that thread running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:worker_threads';
/// ```
use std::thread;
/// Imports durations.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The test shares the crate's hang limit for waits that have to come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;

/// Imports the readiness wait under test.
/// What:
///     `wait_for_registration` is the bounded wait whose timeout must not join the thread.
/// Why:
///     The test drives it with a thread that sends nothing until released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForRegistration } from './drop_target_server';
/// ```
use super::wait_for_registration;
/// Imports the crate's hang limit.
/// What:
///     `A_HANG` is how long a test waits for something that has to come.
/// Why:
///     The test shares the crate's limit for waits that have to come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from 'monochromatic_waiting_in_tests';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// What:
///     `a_thread_that_does_not_answer_does_not_hold_the_start` checks that a silent thread
///     does not make the readiness wait join it.
/// Why:
///     A hung COM call must leave the start free to build its window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test a silent thread does not block the start
/// ```
#[test]
fn a_thread_that_does_not_answer_does_not_hold_the_start() {
    // What:     `ready_sender` and `ready_receiver` carry the silent thread's report.
    // Why:      The thread never sends until the test releases it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [readySender, readyReceiver] = messageChannel<Result<number, string>>();
    // ```
    let (ready_sender, ready_receiver) = mpsc::channel::<Result<u32, String>>();
    // What:     `release_sender` and `release_receiver` hold the test thread silent.
    // Why:      The thread waits on this channel before sending its report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [releaseSender, releaseReceiver] = messageChannel<void>();
    // ```
    let (release_sender, release_receiver) = mpsc::channel::<()>();
    // What:     `finished_sender` and `finished_receiver` report that the thread ended.
    // Why:      A timeout that joined would never let the thread reach the send.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [finishedSender, finishedReceiver] = messageChannel<void>();
    // ```
    let (finished_sender, finished_receiver) = mpsc::channel::<()>();
    // What:     `join` is the silent thread's handle.
    // Why:      The readiness wait receives it and must drop it on timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const join = spawnThread(() => { releaseReceiver.receive(); readySender.send(7); finishedSender.send(); });
    // ```
    let join = thread::spawn(move || {
        // What:     Waits for the test to release this thread.
        // Why:      It stays silent while the readiness wait times out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // releaseReceiver.receive();
        // ```
        let _ = release_receiver.recv();
        // What:     Sends the late report, which fails when the receiver was dropped.
        // Why:      A late COM thread must see its send fail and revoke its own class.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readySender.send(7);
        // ```
        let _ = ready_sender.send(Ok(7));
        // What:     Signals that this thread ended.
        // Why:      The test proves the thread outlived the timed-out wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // finishedSender.send();
        // ```
        let _ = finished_sender.send(());
    });
    // What:     `outcome` is the readiness wait's answer.
    // Why:      It must be an error because the thread did not answer within the bound;
    //           a join would never return while the release is unsent, so the wait is bounded too.
    let (done_sender, done_receiver) = mpsc::channel();
    let _detached = thread::spawn(move || {
        let outcome = wait_for_registration(ready_receiver, join, Duration::from_millis(20));
        let _ignored = done_sender.send(outcome);
    });
    let outcome = done_receiver
        .recv_timeout(A_HANG)
        .expect("the readiness wait returns without joining the silent thread");
    assert!(
        outcome.is_err(),
        "a silent thread must make the readiness wait fail"
    );
    // What:     `already_finished` checks the thread has not ended yet.
    // Why:      It is still blocked on the release signal, so a join would have hung.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(finishedReceiver.tryReceive() is empty);
    // ```
    let already_finished = finished_receiver.try_recv();
    assert!(
        already_finished.is_err(),
        "the readiness wait must leave the silent thread running"
    );
    // What:     Releases the silent thread.
    // Why:      It can then observe its failed send and end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // releaseSender.send();
    // ```
    let _ = release_sender.send(());
    // What:     `finished` waits for the released thread's end signal.
    // Why:      Proves the thread was left alive and can still finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finishedReceiver.receiveWithin(1s);
    // ```
    let finished = finished_receiver.recv_timeout(A_HANG);
    finished.expect("the late thread ends after the readiness wait left it");
}
