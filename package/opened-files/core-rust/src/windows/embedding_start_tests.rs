//! Tests of the extra lists queued while the first drop is handed over.
//! Every queued selection reaches the running holder in order.

/// Imports the path and duration types.
/// What:
///     `PathBuf` is an owned path;
/// `Duration` is a length of time.
/// Why:
///     The fixture lists hold paths and the hand-over waits a bounded time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string; type Duration = number;
/// ```
use std::path::PathBuf;
/// Imports the mutex and shared owner.
/// What:
///     `Mutex` makes the receive sender shareable;
/// `Arc` shares the extra queue.
/// Why:
///     The holder callback is `Fn + Send + Sync`,
/// and the queue is shared with drop callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared references and one-at-a-time access.
/// ```
use std::sync::Mutex;
/// Imports the channel that receives the holder's opens.
/// What:
///     `mpsc` carries delivered opens from the holder's callback to this test.
/// Why:
///     The test compares the lists the running player would receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [sender, receiver] = messageChannel<Opened>();
/// ```
use std::sync::mpsc;
use std::time::Duration;

/// Imports the pipe address builder.
/// What:
///     `address_of` gives the holder's pipe name and permission list.
/// Why:
///     The helper under test sends the extra lists through that pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressOf } from './pipe_identity';
/// ```
use super::pipe_identity;
/// Imports the helpers under test.
/// What:
///     `drain_extra_lists` empties the queue;
/// `hand_over_extra_lists` sends each list.
/// Why:
///     The test proves both steps keep the extra selections in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { drainExtraLists, handOverExtraLists } from './embedding_start';
/// ```
use super::{
    drain_extra_lists,
    hand_over_extra_lists,
};
/// Imports what one delivered open carries.
/// What:
///     `Opened` holds paths and the activation token.
/// Why:
///     The test asserts the holder receives each list unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opened } from '../lib';
/// ```
use crate::Opened;
/// Imports the crate's step bound and outcome.
/// What:
///     `STEP_BOUND` is the three-second pipe bound;
/// `Started` says which start decision happened.
/// Why:
///     The test starts a real holder through the crate's entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Started, STEP_BOUND } from '../lib';
/// ```
use crate::{
    STEP_BOUND,
    Started,
};

/// What:
///     `fresh_app_id` gives this test a pipe name of its own.
///     `label` names the test.
/// Why:
///     Tests run in parallel and must not share a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const freshAppId = (label: string): string => `dev.monochromatic.test.${label}.${process.pid}.${Date.now()}`;
/// ```
fn fresh_app_id(label: &str) -> String {
    // What:     `stamp` distinguishes two runs in the same process lifetime.
    // Why:      The pipe name includes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamp = Date.now();
    // ```
    let stamp: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the Unix epoch")
        .as_nanos();
    // What:     Returns the unique application id.
    // Why:      The pipe name is built from it.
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
///     `a_second_drop_queued_during_handover_is_also_handed_over_in_order` queues two extra lists
///     and hands them to a real running holder through its pipe.
/// Why:
///     A second selection that arrives while the first is handed over must not be lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test two extra lists reach the holder in order
/// ```
#[test]
fn a_second_drop_queued_during_handover_is_also_handed_over_in_order() {
    // What:     `app_id` names this test's pipe.
    // Why:      No other test shares it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = freshAppId('extras');
    // ```
    let app_id: String = fresh_app_id("extras");
    // What:     `holder` is the running player's pipe owner.
    // Why:      The extra lists are handed to it through the real pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = handOverOrServe(appId, [], false, STEP_BOUND);
    // const holder = started.kind === 'holding' ? started.holder : panic();
    // ```
    let holder: super::super::Holder =
        match super::super::hand_over_or_serve(&app_id, &[], false, STEP_BOUND) {
            Started::Holding(holder) => holder,
            Started::HandedOver => panic!("the first start must hold the pipe"),
            Started::Alone => panic!("the first start must own the pipe"),
        };
    // What:     `sender` and `receiver` carry each open the holder receives.
    // Why:      The test compares the paths and their order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = messageChannel<Opened>();
    // ```
    let (sender, receiver) = mpsc::channel::<Opened>();
    // What:     `shared_sender` makes the sender shareable across threads.
    // Why:      `deliver_to` requires a `Send + Sync` callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedSender = { send: sender.send };
    // ```
    let shared_sender = Mutex::new(sender);
    holder.deliver_to(move |opened| {
        // What:     `locked` holds the sender for this delivery.
        // Why:      A mutex satisfies the callback's `Sync` bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const locked = sharedSender.lock();
        // ```
        let locked = shared_sender
            .lock()
            .expect("the test sender lock is healthy");
        // What:     Sends the open to the test.
        // Why:      The test checks it arrived.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // locked.send(opened);
        // ```
        let _ = locked.send(opened);
    });
    // What:     `extra` holds the two lists queued after the first drop.
    // Why:      Both must be handed over after the server stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra = [[PathBuf.from('C:\\Music\\first.flac')], [PathBuf.from('C:\\Music\\second.flac')]];
    // ```
    let extra: Mutex<Vec<Vec<PathBuf>>> = Mutex::new(vec![
        vec![PathBuf::from("C:\\Music\\first.flac")],
        vec![PathBuf::from("C:\\Music\\second.flac")],
    ]);
    // What:     `address` is the holder's pipe name.
    // Why:      The helper sends the extra lists there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOf(appId);
    // ```
    let address = pipe_identity::address_of(&app_id).expect("the pipe address is built");
    // What:     `lists` takes the queued lists and leaves the queue empty.
    // Why:      Each list is handed over once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lists = drainExtraLists(extra);
    // ```
    let lists: Vec<Vec<PathBuf>> = drain_extra_lists(&extra);
    assert_eq!(lists.len(), 2, "both queued extra lists are drained");
    assert!(
        drain_extra_lists(&extra).is_empty(),
        "draining leaves the queue empty"
    );
    // What:     `handed` is how many extra lists the holder took.
    // Why:      Both must reach the running player.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handed = handOverExtraLists(address, lists, STEP_BOUND);
    // ```
    let handed: usize = hand_over_extra_lists(&address, lists, STEP_BOUND);
    assert_eq!(handed, 2, "the holder takes both extra lists");
    // What:     `first` is the first delivered open.
    // Why:      Its path list is the first queued selection in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = receiver.receiveWithin(1s);
    // ```
    let first: Opened = receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("the holder receives the first extra list");
    assert_eq!(first.paths, vec![PathBuf::from("C:\\Music\\first.flac")]);
    // What:     `second` is the second delivered open.
    // Why:      Its path list is the second queued selection in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = receiver.receiveWithin(1s);
    // ```
    let second: Opened = receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("the holder receives the second extra list");
    assert_eq!(second.paths, vec![PathBuf::from("C:\\Music\\second.flac")]);
}
