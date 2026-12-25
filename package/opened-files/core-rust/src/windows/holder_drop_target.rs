//! Starts the running holder's COM drop target class beside its start.
//!
//! `serve` spawns a registration thread and returns at once;
//! that thread starts the class server,
//! logs the outcome and stores it on the holder.
//! A holder that released its name while registration ran stops the late server.

/// Imports the owned path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the shared owner and mutex types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared references and locks.
/// ```
use std::sync::{
    Arc,
    MutexGuard,
};
/// Imports the thread builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:worker_threads';
/// ```
use std::thread;

/// Imports the shared delivery queue and open value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from '../delivery';
/// import { Opened } from '../lib';
/// ```
use crate::delivery::DeliveryState;
use crate::Opened;
/// Imports the drop callback and class server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as drop_target from './drop_target';
/// import * as drop_target_server from './drop_target_server';
/// ```
use super::{
    drop_target,
    drop_target_server,
    lock_recovering,
    HolderState,
};

/// What:
///     `DropTargetSlot` holds the drop target class server and whether registration began or the holder released.
/// Why:
///     Registration runs beside the start;
///     a server that registers late must still be stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DropTargetSlot = { server: DropTargetServer | null; started: boolean; released: boolean };
/// ```
pub(crate) struct DropTargetSlot {
    /// The class server once registered,
    /// or `None` while starting or before it was asked for.
    pub(crate) server: Option<drop_target_server::DropTargetServer>,
    /// Whether a start already asked for the class server.
    pub(crate) started: bool,
    /// Whether the holder released its name;
    /// a late server then stops itself.
    pub(crate) released: bool,
}

/// What:
///     `register_drop_target` runs on the registration thread:
///     it starts the COM class server and stores it on `state` unless the holder released,
///     in which case it stops the late server.
///     `state` is the holder state shared with the player.
/// Why:
///     The player's start must not wait for the class to register.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerDropTarget(state: HolderState): void { ... }
/// ```
fn register_drop_target(state: Arc<HolderState>) {
    // What:     `delivery` is the shared delivery queue the class server writes drops into.
    // Why:      The COM thread may deliver at any time after the server starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivery = state.delivery;
    // ```
    let delivery: Arc<DeliveryState> = Arc::clone(&state.delivery);
    // What:     `deliver` queues each dropped path list as one open with no token and no play flag.
    // Why:      Explorer drops songs, and the existing callback brings the window forward and sends the visit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deliver: DropDeliver = (paths) => delivery.openReceived({ paths, activationToken: undefined, startPlaying: false });
    // ```
    let deliver: drop_target::DropDeliver = Arc::new(move |paths: Vec<PathBuf>| {
        delivery.open_received(Opened {
            paths,
            activation_token: None,
            start_playing: false,
        });
    });
    // What:     `started` is the registered class server or the failure reason.
    // Why:      The server is stored on the holder or stopped when the holder already released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = startDropTargetServer(deliver);
    // ```
    match drop_target_server::start_drop_target_server(deliver) {
        Ok(server) => {
            // What:     `late_server` is the server when the holder already released its name.
            // Why:      A server that registers late must not stay registered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let lateServer = null;
            // ```
            let late_server: Option<drop_target_server::DropTargetServer> = {
                // What:     `slot` guards the server option and the released flag.
                // Why:      The store and the release decision happen under one lock.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const slot = lockRecovering(state.dropTarget);
                // ```
                let mut slot: MutexGuard<'_, DropTargetSlot> =
                    lock_recovering(&state.drop_target);
                if slot.released {
                    // What:     Returns the server to stop outside the lock.
                    // Why:      The holder gave its name up while registration ran.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // lateServer = server;
                    // ```
                    Some(server)
                } else {
                    // What:     Stores the registered class server on the holder.
                    // Why:      Quitting revokes the class object together with the pipe name.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // slot.server = server;
                    // ```
                    slot.server = Some(server);
                    None
                }
            };
            if let Some(old_server) = late_server {
                // What:     Stops the server that registered after the holder released.
                // Why:      Windows will launch a new -Embedding start for the next drop instead.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // oldServer.stop();
                // console.info('a late drop target server was stopped after the holder released its name');
                // ```
                old_server.stop();
                tracing::info!("a late drop target server was stopped after the holder released its name");
            } else {
                // What:     Logs that the running player now serves the drop target class.
                // Why:      The outcome is logged from the registration thread.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.debug('the running player serves the drop target class');
                // ```
                tracing::debug!("the running player serves the drop target class");
            }
        }
        Err(reason) => {
            // What:     Logs why the running player could not serve the drop target class.
            // Why:      The player keeps running without the class and the cause stays visible.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`the running player could not serve its drop target class: ${reason}`);
            // ```
            tracing::warn!(%reason, "the running player could not serve its drop target class");
        }
    }
}


    /// What:
    ///     `serve_drop_target` starts registering this running player as the COM local server
    ///     on a thread beside the start and returns at once.
    ///     The registration thread logs its outcome and stores the server on this holder.
    ///     A second call does nothing when registration already began.
    /// Why:
    ///     Explorer reaches the running player directly when it serves the class;
    ///     no start may wait for registration before its window comes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// serveDropTarget(): void {
    ///   const slot = lockRecovering(this.state.dropTarget);
    ///   if (slot.started) return;
    ///   slot.started = true;
    ///   spawnThread('opened-files-drop-target-start', () => registerDropTarget(this.state));
    /// }
    /// ```
pub(crate) fn serve(state: &Arc<HolderState>) {
        // What:     `slot` guards the one drop-target registration slot.
        // Why:      A running player asks for the class server once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = lockRecovering(this.state.dropTarget);
        // ```
        let mut slot: MutexGuard<'_, DropTargetSlot> = lock_recovering(&state.drop_target);
        if slot.started {
            // What:     Returns when registration already started.
            // Why:      Calling this twice must not register a second class object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What:     Marks registration as started before the thread spawns.
        // Why:      A second call sees it and does not spawn a duplicate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slot.started = true;
        // ```
        slot.started = true;
        // What:     Releases the slot lock before spawning.
        // Why:      The new thread locks the same slot to store its server.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Let go of the lock.
        // ```
        drop(slot);
        // What:     `state` keeps the holder state for the spawn failure reset.
        // Why:      The thread gets its own shared owner of the same state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = this.state;
        // ```
        let holder_state: Arc<HolderState> = Arc::clone(state);
        // What:     `thread_state` is the second owner the registration thread receives.
        // Why:      The closure must own its reference to outlive this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const threadState = state;
        // ```
        let thread_state: Arc<HolderState> = Arc::clone(&holder_state);
        // What:     `spawned` starts the registration thread.
        // Why:      The player's start goes on to build its window without waiting for the class.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spawned = spawnThread('opened-files-drop-target-start', () => registerDropTarget(threadState));
        // ```
        let spawned = thread::Builder::new()
            .name("opened-files-drop-target-start".to_string())
            .spawn(move || {
                register_drop_target(thread_state);
            });
        if let Err(error) = spawned {
            // What:     Logs that the registration thread could not start.
            // Why:      The player runs without serving the class and the cause stays visible.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`could not start the drop target registration thread: ${error.message}`);
            // ```
            tracing::warn!(%error, "could not start the drop target registration thread");
            // What:     `reset` guards the slot to clear the started flag.
            // Why:      No registration thread exists to store a server.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reset = lockRecovering(state.dropTarget);
            // ```
            let mut reset: MutexGuard<'_, DropTargetSlot> =
                lock_recovering(&holder_state.drop_target);
            if !reset.released {
                // What:     Clears the started flag when the holder still lives.
                // Why:      A later call may start registration again after a failed spawn.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // reset.started = false;
                // ```
                reset.started = false;
            }
        }
    }


    /// What:
    ///     `attach_drop_target` stores an already-running class server on this holder,
    ///     stopping any earlier one or the new one when the holder already released.
    ///     `server` is the server to keep until `release_name`.
    /// Why:
    ///     A -Embedding start already serves the class when it becomes the holder;
    ///     it must not open a second class object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attachDropTarget(server: DropTargetServer): void {
    ///   const slot = lockRecovering(this.state.dropTarget);
    ///   const old = slot.server; slot.server = slot.released ? null : server;
    ///   if (old) old.stop();
    ///   if (slot.released) server.stop();
    /// }
    /// ```
pub(crate) fn attach(state: &Arc<HolderState>, server: drop_target_server::DropTargetServer) {
        // What:     `to_stop` collects every server to stop after the lock is released.
        // Why:      Stopping joins a thread and must not hold the slot lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const toStop: DropTargetServer[] = [];
        // ```
        let mut to_stop: Vec<drop_target_server::DropTargetServer> = Vec::new();
        // What:     `slot` guards the drop-target server field.
        // Why:      One holder owns one class server.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = lockRecovering(this.state.dropTarget);
        // ```
        let mut slot: MutexGuard<'_, DropTargetSlot> = lock_recovering(&state.drop_target);
        if let Some(old_server) = slot.server.take() {
            // What:     Schedules any earlier server for stopping.
            // Why:      Only the newly attached registration should remain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // toStop.push(old);
            // ```
            to_stop.push(old_server);
        }
        if slot.released {
            // What:     Schedules the new server for stopping when the holder released.
            // Why:      A late server must not stay registered after the name was given up.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // toStop.push(server);
            // ```
            to_stop.push(server);
        } else {
            // What:     Stores the adopted class server.
            // Why:      `release_name` will stop it on quit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // slot.server = server;
            // ```
            slot.server = Some(server);
        }
        drop(slot);
        // What:     `for old_server in to_stop` stops each server outside the lock.
        // Why:      Joining a server thread runs without blocking the holder's lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const old of toStop) old.stop();
        // ```
        for old_server in to_stop {
            old_server.stop();
        }
    }



/// What:
///     `take_for_release` marks the drop target slot released and takes any server out of it.
///     `state` is the shared holder state.
/// Why:
///     Stops a late registration from keeping the class registered after the name is given up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeForRelease(state: HolderState): DropTargetServer | undefined {
///   const slot = lockRecovering(state.dropTarget);
///   slot.released = true; const found = slot.server; slot.server = null; return found;
/// }
/// ```
pub(crate) fn take_for_release(
    state: &Arc<HolderState>,
) -> Option<drop_target_server::DropTargetServer> {
    // What:     `slot` guards the released flag and the server option for this take.
    // Why:      A late registration thread sees the same released flag under this lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slot = lockRecovering(state.dropTarget);
    // ```
    let mut slot = lock_recovering(&state.drop_target);
    // What:     Sets the released flag before taking the server.
    // Why:      A late registration thread then knows to stop its server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slot.released = true;
    // ```
    slot.released = true;
    // What:     Returns the stored server, leaving the slot empty.
    // Why:      Release stops any server once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return slot.server ?? undefined;
    // ```
    return slot.server.take();
}

/// What:
///     `new_slot` is an empty drop target slot before the holder asks for the class.
/// Why:
///     The holder constructor and the release path start from no server and no registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newSlot(): DropTargetSlot { return { server: null, started: false, released: false }; }
/// ```
pub(crate) fn new_slot() -> DropTargetSlot {
    // What:     Returns the empty slot with no server, not started and not released.
    // Why:      Registration begins only when the holder asks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { server: null, started: false, released: false };
    // ```
    return DropTargetSlot {
        server: None,
        started: false,
        released: false,
    };
}

/// Tests of a drop target server that registers after the holder released its name.
/// Role of this sidecar:
/// the late server is stopped instead of stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './holder_drop_target_tests';
/// ```
#[cfg(test)]
#[path = "holder_drop_target_tests.rs"]
mod tests;
