//! Tests of the Windows named-pipe hand-over,
//! the per-start bound and the gathering of a burst.

/// Imports the path sorter for the expected gathered order.
/// What:
///     `sort_paths` orders paths by case-folded UTF-16 units.
/// Why:
///     The twenty-song test compares against the same deterministic order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sortPaths } from './wire';
/// ```
use super::wire::sort_paths;
/// Imports the Windows platform entry point and client helper under test.
/// What:
///     `hand_over_or_serve` decides a start as owner,
/// later start or alone;
///     `client::give_foreground_right` calls the foreground permission.
/// Why:
///     The tests exercise the crate's public start decision and the foreground call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOverOrServe, giveForegroundRight } from './windows';
/// ```
use super::{
    client,
    hand_over_or_serve,
};
/// Imports what one delivered open carries.
/// What:
///     `Opened` holds paths and the activation token.
/// Why:
///     The owner's callback receives `Opened` values to compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opened } from '../lib';
/// ```
use crate::Opened;
/// Imports the crate's step bound.
/// What:
///     `STEP_BOUND` is the three-second longest step a start waits.
/// Why:
///     Normal tests give a later start the crate's own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STEP_BOUND } from '../lib';
/// ```
use crate::STEP_BOUND;
/// Imports the crate's start outcome type.
/// What:
///     `Started` is `HandedOver`,
/// `Holding` or `Alone`.
/// Why:
///     Each test checks which start decision the Windows implementation made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Started } from '../lib';
/// ```
use crate::Started;
/// Imports the crate's hang limit.
/// What:
///     `A_HANG` is how long a test waits for something that has to come.
/// Why:
///     The tests share the crate's limit for waits that have to come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from 'monochromatic_waiting_in_tests';
/// ```
use monochromatic_waiting_in_tests::A_HANG;
/// Imports the owned string,
/// wide-string builder and path type for exact UTF-16 fixtures.
/// What:
///     `OsString` and `OsStringExt` build paths with lone surrogates;
///     `PathBuf` is an owned path.
/// Why:
///     One hand-over test sends a long surrogate-bearing path through the real pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node: String.fromCharCode(...units).
/// ```
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::Mutex;
/// Imports the one-byte message channel and its sender wrapper.
/// What:
///     `mpsc::channel` delivers opened batches from the pipe thread to the test;
///     `Mutex` makes the sender safe in the callback.
/// Why:
///     The test asserts exactly one combined visit arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [sender, receiver] = messageChannel<Opened>();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
};
/// Imports thread spawning and joining for concurrent later starts.
/// What:
///     `thread::spawn` starts a barrier-free later start;
///     `JoinHandle::join` waits for it to finish.
/// Why:
///     Twenty later starts run at once against one owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.all of twenty handOverOrServe calls.
/// ```
use std::thread;
/// Imports the duration and monotonic time types.
/// What:
///     `Duration` is a length of time;
///     `Instant` measures the bound a later start respects.
/// Why:
///     The hung-owner test checks the later start waited out its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `test_app_id` makes a fresh application id for one test run.
/// Why:
///     Tests run in parallel and each needs a pipe name of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testAppId(label: string): string { return `dev.monochromatic.test.${label}.${process.pid}.${Date.now()}`; }
/// ```
fn test_app_id(label: &str) -> String {
    // What:     `stamp` is the wall clock's nanoseconds since the Unix epoch.
    // Why:      It keeps two runs or two tests from sharing a pipe name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamp = Date.now();
    // ```
    let stamp: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the Unix epoch")
        .as_nanos();
    // What:     Returns the fresh application id.
    // Why:      The pipe name includes this id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `dev.monochromatic.test.${label}.${process.pid}.${stamp}`;
    // ```
    return format!(
        "dev.monochromatic.test.{label}.{}.{stamp}",
        std::process::id()
    );
}

/// What:
///     `receive_into` registers a callback that sends each received open into a test channel.
/// Why:
///     The tests inspect what the running player's engine would receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function receiveInto(holder: Holder): Receiver<Opened> { ... }
/// ```
fn receive_into(holder: &super::Holder) -> Receiver<Opened> {
    // What:     `(sender, receiver)` is the one-type message channel.
    // Why:      The callback sends on one end and the test waits on the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = messageChannel<Opened>();
    // ```
    let (sender, receiver) = mpsc::channel::<Opened>();
    // What:     `sender` is guarded by a mutex for the `Sync` callback requirement.
    // Why:      The delivery callback may be called from another thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedSender = { send: sender.send };
    // ```
    let shared_sender = Mutex::new(sender);
    // What:     Registers the callback that forwards each open to the channel.
    // Why:      The test receives exactly the batches the program would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holder.deliverTo((opened) => sharedSender.send(opened));
    // ```
    holder.deliver_to(move |opened| {
        // What:     Locks the sender for this send.
        // Why:      The callback runs one at a time anyway, and the mutex satisfies `Sync`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sender = sharedSender.lock();
        // ```
        let locked_sender = shared_sender
            .lock()
            .expect("the test receiver lock is healthy");
        // What:     Sends the opened batch to the test thread.
        // Why:      The test asserts on its paths and count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sender.send(opened);
        // ```
        let _ = locked_sender.send(opened);
    });
    // What:     Returns the receiving end to the test.
    // Why:      The test waits for the gathered open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return receiver;
    // ```
    return receiver;
}

/// What:
///     `surrogate_path` builds a path holding both lone surrogate code units.
/// Why:
///     One later start sends it through the real pipe to prove exact UTF-16 preservation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function surrogatePath(): string { return String.fromCharCode(67, 58, 92, 0xd800, 97, 0xdc00); }
/// ```
fn surrogate_path() -> PathBuf {
    // What:     `units` lists a path with one lone high and one lone low surrogate.
    // Why:      UTF-8 conversion would replace them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = [67, 58, 92, 0xd800, 97, 0xdc00];
    // ```
    let units: Vec<u16> = vec![
        u16::from(b'C'),
        u16::from(b':'),
        u16::from(b'\\'),
        0xD800,
        u16::from(b'a'),
        0xDC00,
    ];
    // What:     Builds the path from the exact units.
    // Why:      It travels the pipe and comes back unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String.fromCharCode(...units);
    // ```
    let text: OsString = OsString::from_wide(&units);
    // What:     `.into()` converts the owned string to the owned path type.
    // Why:      The crate's interface takes paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text.into();
}

#[test]
fn the_first_start_serves_and_a_later_start_hands_its_paths_to_it() {
    // What:     `app_id` is this test's unique application id.
    // Why:      Its pipe name belongs to this test alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = testAppId('paths');
    // ```
    let app_id: String = test_app_id("paths");
    // What:     `initial` is the first start's own named path.
    // Why:      It joins the later start's paths in the one delivered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const initial = 'C:\\Music\\initial.flac';
    // ```
    let initial: PathBuf = PathBuf::from("C:\\Music\\initial.flac");
    // What:     `owner` is the holder the first start receives.
    // Why:      The first start must hold the name and serve later starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedOwner = handOverOrServe(appId, [initial], STEP_BOUND);
    // const owner = startedOwner.kind === 'holding' ? startedOwner.holder : panic();
    // ```
    let owner: super::Holder =
        match hand_over_or_serve(&app_id, std::slice::from_ref(&initial), false, STEP_BOUND) {
            Started::Holding(holder) => holder,
            Started::HandedOver => panic!("the first start must not be handed over"),
            Started::Alone => panic!("the first start must own the pipe"),
        };
    // What:     `receiver` receives the owner's delivered batches.
    // Why:      The test checks the exact paths and their order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const receiver = receiveInto(owner);
    // ```
    let receiver: Receiver<Opened> = receive_into(&owner);
    // What:     `long_name` is a path longer than 260 UTF-16 units.
    // Why:      Long paths must cross the pipe whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longName = 'C:\\Music\\' + 'a'.repeat(400) + '.flac';
    // ```
    let long_name: PathBuf = PathBuf::from(format!("C:\\Music\\{}.flac", "a".repeat(400)));
    // What:     `later_paths` is the later start's two paths, one with lone surrogates and one long.
    // Why:      Both rules are checked through the real pipe in one hand-over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const laterPaths = [surrogatePath(), longName];
    // ```
    let later_paths: Vec<PathBuf> = vec![surrogate_path(), long_name.clone()];
    // What:     `later_answer` is what the later start became.
    // Why:      It must be handed over to the running owner and end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const laterAnswer = handOverOrServe(appId, laterPaths, STEP_BOUND);
    // ```
    let later_answer: Started = hand_over_or_serve(&app_id, &later_paths, true, STEP_BOUND);
    // What:     Asserts the later start handed its paths over.
    // Why:      One player serves the person and later starts do not become players.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(laterAnswer.kind).toBe('handedOver');
    // ```
    assert!(matches!(later_answer, Started::HandedOver));
    // What:     `opened` is the one combined open the owner delivered.
    // Why:      Its paths must be all three in sorted order with exact units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = receiver.receive(5s);
    // ```
    let opened: Opened = receiver
        .recv_timeout(A_HANG)
        .expect("the running player delivers the combined open");
    // What:     `expected` is the three paths in the deterministic order.
    // Why:      The test compares the whole list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [initial, surrogatePath(), longName]; expected.sort(comparePaths);
    // ```
    let mut expected: Vec<PathBuf> = vec![initial, surrogate_path(), long_name];
    sort_paths(&mut expected);
    // What:     Asserts the delivered paths match both order and exact UTF-16.
    // Why:      This covers the exact-path and one-list rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(opened.paths).toEqual(expected);
    // ```
    assert_eq!(opened.paths, expected);
    // What:     Asserts the Windows open carries no activation token.
    // Why:      Windows uses the foreground right instead of a token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(opened.activationToken).toBeUndefined();
    // ```
    assert_eq!(opened.activation_token, None);
    // What:     Asserts the later start's start-playing flag reached the owner.
    // Why:      The Windows request carries the flag with its paths.
    assert!(
        opened.start_playing,
        "the later start's start-playing reaches the owner"
    );
}

#[test]
fn a_later_start_without_songs_is_handed_over_and_triggers_the_owner() {
    // What:     `app_id` is this test's unique application id.
    // Why:      Its pipe name belongs to this test alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = testAppId('no-songs');
    // ```
    let app_id: String = test_app_id("no-songs");
    // What:     `owner` is the first start without songs.
    // Why:      It owns the pipe but queues no empty open of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = handOverOrServe(appId, [], STEP_BOUND);
    // ```
    let owner: super::Holder = match hand_over_or_serve(&app_id, &[], false, STEP_BOUND) {
        Started::Holding(holder) => holder,
        _ => panic!("the first start without songs must own the pipe"),
    };
    // What:     `receiver` receives opens delivered to the owner.
    // Why:      The empty open is how the engine is told to bring the window forward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const receiver = receiveInto(owner);
    // ```
    let receiver: Receiver<Opened> = receive_into(&owner);
    // What:     `answer` is what a later start without songs becomes.
    // Why:      D175 sends every start to the running player, with songs or without.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = handOverOrServe(appId, [], STEP_BOUND);
    // ```
    let answer: Started = hand_over_or_serve(&app_id, &[], true, STEP_BOUND);
    // What:     Asserts the later start without songs was handed over.
    // Why:      No second player may start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.kind).toBe('handedOver');
    // ```
    assert!(matches!(answer, Started::HandedOver));
    // What:     `opened` is the empty open the owner received.
    // Why:      Its empty path list still triggers the bring-forward callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = receiver.receive(5s);
    // ```
    let opened: Opened = receiver
        .recv_timeout(A_HANG)
        .expect("the owner receives the empty open");
    // What:     Asserts the open has no paths.
    // Why:      The later start named none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(opened.paths).toEqual([]);
    // ```
    assert!(opened.paths.is_empty());
    // What:     Asserts the start-playing wish travelled with the empty activation.
    // Why:      A later start with --start-playing and no songs asks the running player to play its paused deck.
    assert!(opened.start_playing, "start-playing travels without songs");
}

#[test]
fn a_hung_owner_leaves_a_later_start_alone_within_the_bound() {
    // What:     `app_id` is this test's unique application id.
    // Why:      Its pipe name belongs to this test alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = testAppId('hung');
    // ```
    let app_id: String = test_app_id("hung");
    // What:     `owner` is an owner whose delivery callback blocks while serving.
    // Why:      A hung owner must not hold the later start past the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = handOverOrServe(appId, ['C:\\Music\\first.flac'], STEP_BOUND);
    // ```
    let owner: super::Holder = match hand_over_or_serve(
        &app_id,
        &[PathBuf::from("C:\\Music\\first.flac")],
        false,
        STEP_BOUND,
    ) {
        Started::Holding(holder) => holder,
        _ => panic!("the owner starts"),
    };
    // What:     `(entered_sender, entered_receiver)` reports when the owner blocks.
    // Why:      The later start should only run after the owner is hung.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [enteredSender, enteredReceiver] = messageChannel<void>();
    // ```
    let (entered_sender, entered_receiver) = mpsc::channel::<()>();
    // What:     `(leave_sender, leave_receiver)` unblocks the owner at test end.
    // Why:      Dropping the sender ends the blocking receive so the holder can join.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [leaveSender, leaveReceiver] = messageChannel<void>();
    // ```
    let (leave_sender, leave_receiver) = mpsc::channel::<()>();
    // What:     `leave_receiver` is guarded by a mutex so the callback is Sync.
    // Why:      `deliver_to` takes a callback shareable across threads, and a bare receiver is not Sync.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedLeaveReceiver = { receive: leaveReceiver.receive };
    // ```
    let shared_leave_receiver = Mutex::new(leave_receiver);
    // What:     Registers a callback that blocks until the test unblocks it.
    // Why:      The owner's pipe thread is hung inside delivery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // owner.deliverTo((opened) => { enteredSender.send(); sharedLeaveReceiver.receive(); });
    // ```
    owner.deliver_to(move |_opened| {
        // What:     Tells the test the callback is running and the pipe thread blocked.
        // Why:      The later start is sent only after this.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // enteredSender.send();
        // ```
        let _ = entered_sender.send(());
        // What:     Waits until the test drops the leave sender.
        // Why:      The pipe thread stays blocked during the later start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // leaveReceiver.lock().receive();
        // ```
        let locked_leave = shared_leave_receiver
            .lock()
            .expect("the test leave lock is healthy");
        let _ = locked_leave.recv();
    });
    // What:     Waits until the owner's callback has blocked.
    // Why:      Its pipe is then not answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // enteredReceiver.receive(5s);
    // ```
    entered_receiver
        .recv_timeout(A_HANG)
        .expect("the owner reaches its blocking callback");
    // What:     `bound` is the short bound for the later start.
    // Why:      The test waits one short bound rather than the crate's three seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = 300ms;
    // ```
    let bound: Duration = Duration::from_millis(300);
    // What:     `answer` is what the later start became against the hung owner.
    // Why:      It must go on alone.
    let (done_tx, done_rx) = mpsc::channel();
    let attempt_app = app_id.clone();
    let _detached = thread::spawn(move || {
        let started_at: Instant = Instant::now();
        let answer: Started = hand_over_or_serve(
            &attempt_app,
            &[PathBuf::from("C:\\Music\\late.flac")],
            false,
            bound,
        );
        let _ignored = done_tx.send((answer, started_at.elapsed()));
    });
    let (answer, elapsed) = done_rx
        .recv_timeout(A_HANG)
        .expect("the later start leaves the hung owner alone");
    // What:     Asserts the later start goes on alone.
    // Why:      A hung owner leaves the start alone, as on Linux.
    assert!(matches!(answer, Started::Alone));
    // What:     Asserts the wait was at least most of the bound.
    // Why:      A quick alone answer would mean the hung pipe was not really waited on.
    assert!(
        elapsed >= bound.saturating_sub(Duration::from_millis(50)),
        "the wait respected the bound: {elapsed:?}"
    );
    // What:     Unblocks the owner callback by dropping the leave sender.
    // Why:      The holder's drop joins the server thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // leaveSender.close();
    // ```
    drop(leave_sender);
}

#[test]
fn twenty_songs_opened_together_arrive_as_one_list_in_a_sensible_order() {
    // What:     `app_id` is this test's unique application id.
    // Why:      Its pipe belongs to this test alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = testAppId('twenty');
    // ```
    let app_id: String = test_app_id("twenty");
    // What:     `first_path` is the first Explorer process's song.
    // Why:      Its path joins the other nineteen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstPath = 'C:\\Music\\song 00.flac';
    // ```
    let first_path: PathBuf = PathBuf::from("C:\\Music\\song 00.flac");
    // What:     `owner` is the first of the twenty starts.
    // Why:      It serves the other nineteen later starts and gathers their paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = handOverOrServe(appId, [firstPath], STEP_BOUND);
    // ```
    let owner: super::Holder = match hand_over_or_serve(&app_id, &[first_path], false, STEP_BOUND) {
        Started::Holding(holder) => holder,
        _ => panic!("the first of twenty starts owns the pipe"),
    };
    // What:     `receiver` receives the one combined open.
    // Why:      The test asserts all twenty paths arrive together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const receiver = receiveInto(owner);
    // ```
    let receiver: Receiver<Opened> = receive_into(&owner);
    // What:     `later_starts` holds the nineteen later start threads.
    // Why:      They run concurrently, as Explorer's twenty processes do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const laterStarts = [];
    // ```
    let mut later_starts = Vec::new();
    // What:     `for index in 1..20` makes nineteen later start threads.
    // Why:      With the first start's own path that is twenty songs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 1; index < 20; index++) { ... }
    // ```
    for index in 1..20 {
        // What:     `app_id_for_thread` clones the application id for this later start.
        // Why:      Each thread needs its own owned value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const appIdForThread = appId;
        // ```
        let app_id_for_thread: String = app_id.clone();
        // What:     `path` is this later start's one song path.
        // Why:      Nineteen single-song starts plus the first make twenty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = `C:\\Music\\song ${String(index).padStart(2, '0')}.flac`;
        // ```
        let path: PathBuf = PathBuf::from(format!("C:\\Music\\song {index:02}.flac"));
        // What:     `handle` is the spawned later start thread.
        // Why:      The test joins it after all starts are away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // laterStarts.push(spawnThread(() => handOverOrServe(appIdForThread, [path], STEP_BOUND)));
        // ```
        let handle = thread::spawn(move || {
            // What:     Runs the later start with its one song.
            // Why:      It must hand over and end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = handOverOrServe(appIdForThread, [path], STEP_BOUND);
            // ```
            let answer: Started =
                hand_over_or_serve(&app_id_for_thread, &[path], false, STEP_BOUND);
            // What:     Asserts the later start handed its song over.
            // Why:      No second player starts among the twenty.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(answer.kind).toBe('handedOver');
            // ```
            assert!(
                matches!(answer, Started::HandedOver),
                "a later start among the twenty must be handed over"
            );
        });
        // What:     Adds the thread handle to the join list.
        // Why:      The test waits for all nineteen to finish.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // laterStarts.push(handle);
        // ```
        later_starts.push(handle);
    }
    // What:     Joins every later start thread.
    // Why:      All twenty requests are then in the owner's hands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(laterStarts);
    // ```
    for handle in later_starts {
        // What:     Waits for one later start thread.
        // Why:      A panicking thread must fail the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await handle;
        // ```
        handle
            .join()
            .expect("a later start thread ends without panicking");
    }
    // What:     `opened` is the one combined open.
    // Why:      Its list must hold all twenty songs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = receiver.receive(10s);
    // ```
    let opened: Opened = receiver
        .recv_timeout(A_HANG)
        .expect("the owner delivers one combined open");
    // What:     `expected` is all twenty paths in the deterministic sorted order.
    // Why:      The test checks count and order together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = Array.from({length: 20}, (_, i) => `C:\\Music\\song ${i.toString().padStart(2,'0')}.flac`);
    // ```
    let mut expected: Vec<PathBuf> = (0..20)
        .map(|index| return PathBuf::from(format!("C:\\Music\\song {index:02}.flac")))
        .collect();
    // What:     Sorts the expected paths the same way the crate does.
    // Why:      The order check uses the crate's documented rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expected.sort(comparePaths);
    // ```
    sort_paths(&mut expected);
    // What:     Asserts the one open holds all twenty paths in that order.
    // Why:      Twenty visits or an arbitrary order would fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(opened.paths).toEqual(expected);
    // ```
    assert_eq!(opened.paths, expected);
    // What:     Asserts no second open arrives shortly after.
    // Why:      The twenty processes must not become visits one after another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(receiver.tryReceive(300ms)).toBeUndefined();
    // ```
    assert!(
        receiver.recv_timeout(Duration::from_millis(300)).is_err(),
        "the twenty songs must not arrive as a second visit"
    );
}

#[test]
fn a_later_start_gives_the_running_player_the_right_to_come_forward() {
    // What:     Starts an owner and connects a client to its pipe.
    // Why:      The foreground right must name the pipe's own server process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = handOverOrServe(appId, [], false, STEP_BOUND);
    // ```
    let app_id: String = test_app_id("foreground");
    let owner: super::Holder = match hand_over_or_serve(&app_id, &[], false, STEP_BOUND) {
        Started::Holding(holder) => holder,
        _ => panic!("the owner starts"),
    };
    let address = super::pipe_identity::address_of(&app_id).expect("the pipe address is built");
    let handle = match client::try_connect(&address, Instant::now() + STEP_BOUND) {
        super::client::ConnectOutcome::Connected(handle) => handle,
        _ => panic!("the client connects"),
    };
    // What:     Calls the foreground-right helper a later start uses before sending.
    // Why:      On Windows only the running player may take the foreground.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = giveForegroundRight(handle);
    // ```
    let result = client::give_foreground_right(&handle);
    // What:     Asserts the right was given to this same process, which owns the test pipe.
    // Why:      A wildcard right would name every program instead of the pipe owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(target).toBe(process.pid);
    // ```
    assert_eq!(
        result.expect("the foreground right is granted"),
        std::process::id()
    );
    drop(handle);
    drop(owner);
}

#[test]
fn a_client_that_waits_before_reading_its_answer_still_gets_it() {
    // What:     Starts an owner and opens its pipe as a client.
    // Why:      The client delays its read after sending its request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = handOverOrServe(appId, [], false, STEP_BOUND);
    // ```
    let app_id: String = test_app_id("late-answer");
    let owner: super::Holder = match hand_over_or_serve(&app_id, &[], false, STEP_BOUND) {
        Started::Holding(holder) => holder,
        _ => panic!("the owner starts"),
    };
    let address = super::pipe_identity::address_of(&app_id).expect("the pipe address is built");
    let deadline = Instant::now() + STEP_BOUND;
    let handle = match client::try_connect(&address, deadline) {
        super::client::ConnectOutcome::Connected(handle) => handle,
        _ => panic!("the client connects"),
    };
    let event = super::pipe_io::create_event().expect("the wait event is made");
    super::wire::write_request(
        handle.raw(),
        &event,
        &[PathBuf::from("C:\\Music\\late.flac")],
        false,
        false,
        deadline,
        None,
    )
    .expect("the request is written");
    // What:     Waits before reading the accepted byte.
    // Why:      DisconnectNamedPipe must not discard it while the answer is unread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await sleep(250);
    // ```
    std::thread::sleep(Duration::from_millis(250));
    let mut answer: [u8; 1] = [0u8; 1];
    super::pipe_io::read_exact_pipe(
        handle.raw(),
        event.raw(),
        &mut answer,
        Instant::now() + STEP_BOUND,
        None,
    )
    .expect("the client reads the answer after waiting");
    assert_eq!(answer[0], super::wire::ACCEPTED_BYTE);
    drop(handle);
    drop(owner);
}

#[test]
fn a_client_that_closes_at_once_does_not_shut_out_the_next_start() {
    // What:     Creates a listening pipe and lets a client connect and close before serving waits.
    // Why:      Windows reports ERROR_NO_DATA on that instance until it is disconnected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pipe = createListeningPipe(address);
    // ```
    let app_id: String = test_app_id("instant-close");
    let address = super::pipe_identity::address_of(&app_id).expect("the pipe address is built");
    let pipe =
        super::server::create_listening_pipe(&address).expect("the listening pipe is created");
    // What:     `early` is the client that connects and drops its handle at once.
    // Why:      Its close before the server's first ConnectNamedPipe leaves the broken state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const early = tryConnect(address, deadline);
    // if (early.kind === 'connected') early.handle.close();
    // ```
    match client::try_connect(&address, Instant::now() + STEP_BOUND) {
        client::ConnectOutcome::Connected(early) => drop(early),
        _ => panic!("the early client connects"),
    }
    let event = super::pipe_io::create_event().expect("the wait event is made");
    let stop =
        std::sync::Arc::new(super::pipe_io::create_stop_event().expect("the stop event is made"));
    let delivery = std::sync::Arc::new(crate::delivery::DeliveryState::new());
    let (sender, receiver) = mpsc::channel::<Opened>();
    let shared_sender = Mutex::new(sender);
    delivery.deliver_to(move |opened| {
        let locked_sender = shared_sender
            .lock()
            .expect("the test receiver lock is healthy");
        let _ = locked_sender.send(opened);
    });
    // What:     `thread_stop` is the server thread's shared owner of the stop event.
    // Why:      The test still signals the stop event outside the thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threadStop = stop;
    // ```
    let thread_stop = std::sync::Arc::clone(&stop);
    let gather_wake =
        std::sync::Arc::new(super::pipe_io::create_event().expect("the gather wake event is made"));
    let server_delivery = std::sync::Arc::clone(&delivery);
    let server_thread = thread::spawn(move || {
        super::server::serve(
            pipe,
            event,
            Vec::new(),
            false,
            server_delivery,
            STEP_BOUND,
            thread_stop,
            gather_wake,
            address,
        );
    });
    std::thread::sleep(Duration::from_millis(100));
    let song = PathBuf::from("C:\\Music\\next.flac");
    let answer: Started =
        hand_over_or_serve(&app_id, std::slice::from_ref(&song), false, STEP_BOUND);
    assert!(
        matches!(answer, Started::HandedOver),
        "the next start is served"
    );
    let opened: Opened = receiver
        .recv_timeout(A_HANG)
        .expect("the owner receives the next start's path");
    assert_eq!(opened.paths, vec![song]);
    let _ = unsafe { windows::Win32::System::Threading::SetEvent(stop.raw()) };
    let _ = server_thread.join();
}

/// What:
///     `a_stuck_later_start_does_not_hold_up_the_next_one` connects a raw later start that sends a whole request or only its flags,
///     then checks the next later start is handed over before that stuck client's bound
///     and the stuck connection ends after it.
/// Why:
///     A silent or partial later start must neither block the next start nor stay connected for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkStuckStart(label: string, partial: boolean): void { ... }
/// ```
fn a_stuck_later_start_does_not_hold_up_the_next_one(
    label: &str,
    partial: bool,
) {
    // What:     `app_id` is this test's unique application id.
    // Why:      Its pipe belongs to this test alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = testAppId(label);
    // ```
    let app_id: String = test_app_id(label);
    // What:     `owner_bound` keeps the stuck worker waiting long enough to show the next start is not waiting for it.
    // Why:      The next start's shorter bound would expire if it had to wait for the stuck one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownerBound = 5_000;
    // ```
    let owner_bound: Duration = Duration::from_secs(5);
    // What:     `owner` is the running player whose pipe serves the later starts.
    // Why:      The test needs the real owner loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = handOverOrServe(appId, [], false, ownerBound);
    // ```
    let owner: super::Holder = match hand_over_or_serve(&app_id, &[], false, owner_bound) {
        Started::Holding(holder) => holder,
        _ => panic!("the owner starts"),
    };
    // What:     `receiver` receives what the owner delivers.
    // Why:      The next start's song must arrive while the first client stays connected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const receiver = receiveInto(owner);
    // ```
    let receiver: Receiver<Opened> = receive_into(&owner);
    // What:     `address` is the owner's pipe name and permission list.
    // Why:      The raw stuck client connects to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOf(appId);
    // ```
    let address = super::pipe_identity::address_of(&app_id).expect("the pipe address is built");
    // What:     `stuck` is the raw client that stops before or in the middle of its request.
    // Why:      It occupies the first worker until its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stuck = tryConnect(address, deadline).handle;
    // ```
    let stuck = match client::try_connect(&address, Instant::now() + STEP_BOUND) {
        super::client::ConnectOutcome::Connected(handle) => handle,
        _ => panic!("the stuck client connects"),
    };
    // What:     `stuck_event` is the stuck client's overlapped wait event.
    // Why:      A partial request and the final read use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stuckEvent = createEvent();
    // ```
    let stuck_event = super::pipe_io::create_event().expect("the stuck wait event is made");
    if partial {
        // What:     Sends only the flags byte so the worker waits for the missing path count.
        // Why:      A client that stops in the middle of its request must not hold another start up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeAllPipe(stuck.raw(), stuckEvent.raw(), [0], deadline, null);
        // ```
        super::pipe_io::write_all_pipe(
            stuck.raw(),
            stuck_event.raw(),
            &[0u8; 1],
            Instant::now() + STEP_BOUND,
            None,
        )
        .expect("the partial request is written");
    }
    // What:     `song` is the next later start's one path.
    // Why:      It must reach the owner while the stuck client is still connected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const song = `C:\\Music\\${label}.flac`;
    // ```
    let song: PathBuf = PathBuf::from(format!("C:\\Music\\{label}.flac"));
    // What:     `answer` is what the next later start became.
    // Why:      It must be handed over within its own shorter bound, not told alone after waiting on the stuck one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = handOverOrServe(appId, [song], false, STEP_BOUND);
    // ```
    let answer: Started =
        hand_over_or_serve(&app_id, std::slice::from_ref(&song), false, STEP_BOUND);
    assert!(
        matches!(answer, Started::HandedOver),
        "the next start is handed over while the earlier one is stuck"
    );
    let opened: Opened = receiver
        .recv_timeout(A_HANG)
        .expect("the owner receives the next start's path");
    assert_eq!(opened.paths, vec![song]);
    // What:     `sink` receives whatever the stuck client reads when its worker closes the connection.
    // Why:      The stuck connection must end after the owner's bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sink = new Uint8Array(8);
    // ```
    let mut sink: [u8; 8] = [0u8; 8];
    // What:     Reads until the worker closes the stuck client's pipe within the test hang limit.
    // Why:      A connection that never ends would fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readPipe(stuck.raw(), stuckEvent.raw(), sink, now + A_HANG, null)).rejects;
    // ```
    assert!(
        super::pipe_io::read_pipe(
            stuck.raw(),
            stuck_event.raw(),
            &mut sink,
            Instant::now() + A_HANG,
            None,
        )
        .is_err(),
        "the stuck later start ends after its bound"
    );
}

#[test]
fn a_silent_later_start_ends_after_the_bound_and_holds_up_no_next_start() {
    a_stuck_later_start_does_not_hold_up_the_next_one("silent", false);
}

#[test]
fn a_partial_later_start_ends_after_the_bound_and_holds_up_no_next_start() {
    a_stuck_later_start_does_not_hold_up_the_next_one("partial", true);
}
