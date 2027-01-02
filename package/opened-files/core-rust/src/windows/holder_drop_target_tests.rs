//! Tests of a drop target server that registers after the holder released its name.
//! The late server is stopped instead of stored.

/// Imports the server handle and its stop counter.
/// What:
///     `DropTargetServer` is the class server;
/// `for_test` builds one around a join handle;
///     `STOPPED_SERVER_COUNT` counts stops in test builds.
/// Why:
///     The test proves the late server's stop path ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DropTargetServer, STOPPED_SERVER_COUNT } from './drop_target_server';
/// ```
use super::super::drop_target_server::{
    self,
    DropTargetServer,
};
/// Imports the holder state and pipe event builder.
/// What:
///     `HolderState` is the holder's shared fields;
/// `pipe_io::create_stop_event` makes its stop event.
/// Why:
///     The test constructs the state directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HolderState, pipe_io } from '../windows';
/// ```
use super::super::{
    HolderState,
    pipe_io,
};
/// Imports the helpers under test.
/// What:
///     `attach` stores or stops a server;
/// `new_slot` makes an empty slot;
///     `take_for_release` marks the holder released.
/// Why:
///     The test checks the released holder stops a late server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attach, newSlot, takeForRelease } from './holder_drop_target';
/// ```
use super::{
    attach,
    new_slot,
    take_for_release,
};
/// Imports the delivery queue.
/// What:
///     `DeliveryState` is the holder's open queue.
/// Why:
///     The holder state needs one to be constructed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from '../delivery';
/// ```
use crate::delivery::DeliveryState;
/// Imports the shared owner and mutex.
/// What:
///     `Arc` shares the holder state;
/// `Mutex` guards the slot and join fields.
/// Why:
///     The test builds a holder state of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared references and locks.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Imports the thread spawner.
/// What:
///     `thread::spawn` makes a finished join handle to hand the fake server.
/// Why:
///     The fake server's stop joins that thread and counts the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
///     `a_server_that_registers_after_the_holder_released_is_stopped` releases a holder,
///     attaches a late server to it and checks the server's stop ran and it was not stored.
/// Why:
///     A late registration must not leave the class registered after the name was given up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test a late server is stopped after release
/// ```
#[test]
fn a_server_that_registers_after_the_holder_released_is_stopped() {
    // What:     `state` is a holder state with no server and no running pipe thread.
    // Why:      The test drives the drop target slot directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new HolderState();
    // ```
    let state: Arc<HolderState> = Arc::new(HolderState {
        // What:     An empty delivery queue serves the state's required field.
        // Why:      No open is delivered in this test.
        delivery: Arc::new(DeliveryState::new()),
        // What:     `stop_event` is the shared event the holder would signal on release.
        // Why:      It belongs to the holder state built here and outlives its workers.
        stop_event: Arc::new(pipe_io::create_stop_event().expect("the stop event is created")),
        // What:     `join` holds no pipe thread.
        // Why:      No pipe thread runs in this test.
        join: Mutex::new(None),
        // What:     `released` starts false and is later marked by release.
        // Why:      The holder has not given its name up yet.
        released: Mutex::new(false),
        // What:     `drop_target` starts with an empty slot.
        // Why:      No class server was asked for yet.
        drop_target: Mutex::new(new_slot()),
    });
    // What:     `taken` is any server release found; it must be none.
    // Why:      No server was stored before release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(takeForRelease(state) === undefined);
    // ```
    assert!(
        take_for_release(&state).is_none(),
        "release finds no server before one was attached"
    );
    // What:     `before` is the stop count before attaching the late server.
    // Why:      The test checks the count grew by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = STOPPED_SERVER_COUNT.load();
    // ```
    let before: usize =
        drop_target_server::STOPPED_SERVER_COUNT.load(std::sync::atomic::Ordering::SeqCst);
    // What:     `server` is a class server handle around an already finished thread.
    // Why:      Its stop joins the thread and counts the stop without COM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = DropTargetServer.forTest(spawnThread(() => {}));
    // ```
    let server: DropTargetServer = DropTargetServer::for_test(thread::spawn(|| {}));
    // What:     Attaches the late server to the released holder.
    // Why:      The released holder must stop it rather than store it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // attach(state, server);
    // ```
    attach(&state, server);
    // What:     `after` is the stop count after the attach.
    // Why:      A grow by one proves the server's stop ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(STOPPED_SERVER_COUNT.load() === before + 1);
    // ```
    let after: usize =
        drop_target_server::STOPPED_SERVER_COUNT.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        after,
        before.saturating_add(1),
        "the late server's stop ran exactly once"
    );
    // What:     `slot` is the holder's drop target slot after the attach.
    // Why:      A late server must not be stored on the released holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slot = lockRecovering(state.drop_target);
    // ```
    let slot = super::lock_recovering(&state.drop_target);
    assert!(slot.server.is_none(), "the late server is not stored");
    assert!(slot.released, "the slot stays released");
}
