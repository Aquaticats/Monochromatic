//! What a `-Embedding` COM start does:
//! it serves the drop target class,
//! waits a bounded time for the first drop,
//! hands that one list to a running player over the pipe when one exists,
//! or becomes the holder and player itself with the list already queued.
//!
//! A server nobody calls opens no window and ends after its wait.
//! No path here sorts or gathers the list Explorer gave:
//! it is handed on as one complete list.

/// Imports the owned path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the mutex that makes the first-drop sender callable through `Fn`.
/// What:
///     `Mutex` gives exclusive access to the one-shot sender and its option.
/// Why:
///     The drop callback is a shared `Fn` that must be callable from COM's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the callback closure holds the sender.
/// ```
use std::sync::Mutex;
/// Imports the message channel that carries the first drop.
/// What:
///     `mpsc::channel` carries the first dropped path list from the COM thread to this start.
/// Why:
///     The main thread waits for that list or for the wait time to pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [firstSender, firstReceiver] = messageChannel<string[]>();
/// ```
use std::sync::mpsc;
/// Imports the shared owner,
/// lock guard and callable callback type.
/// What:
///     `Arc` shares the delivery queue and callback across threads;
///     `MutexGuard` is the borrow that unlocks on drop;
///     `DropDeliver` is the callback type the COM class factory takes.
/// Why:
///     The drop server and the holder share one delivery state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared references and a callback value.
/// ```
use std::sync::{
    Arc,
    MutexGuard,
};
/// Imports the time types for the drop wait and hand-over bound.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a monotonic time point.
/// Why:
///     The wait for the first drop and the pipe hand-over each have a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Instant = number;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Imports the pipe client hand-over and its answer type.
/// What:
///     `client::try_hand_over` sends a complete path list to the running holder;
///     `OwnerAnswer` says it was taken,
///     no pipe existed or the owner failed.
/// Why:
///     A server that is not the holder gives Explorer's one list to the running player and ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as client from './client';
/// ```
use super::client;
/// Imports the drop callback type.
/// What:
///     `DropDeliver` is the shared callback type.
/// Why:
///     Here the class is served before any holder exists because Windows started this process with `-Embedding`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type DropDeliver } from './drop_target';
/// ```
use super::drop_target::DropDeliver;
/// Imports the file that serves the drop target class.
/// What:
///     `drop_target_server::start_drop_target_server` registers the class with COM on a thread of its own.
/// Why:
///     Windows waits for this class after it started the program with `-Embedding`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dropTargetServer from './drop_target_server';
/// ```
use super::drop_target_server;
/// Imports the running class server.
/// What:
///     `DropTargetServer` is what a started server is held by;
///     its `stop` takes the class back.
/// Why:
///     The server must stop before this process ends or hands its list on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DropTargetServer } from './drop_target_server';
/// ```
use super::drop_target_server::DropTargetServer;
/// Imports the file that names the pipe.
/// What:
///     `pipe_identity::address_of` makes the address from the application id and the person signed in.
/// Why:
///     Every start of the same person must come to the same name,
///     and no other person's start may.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipeIdentity from './pipe_identity';
/// ```
use super::pipe_identity;
/// Imports the type of a pipe address.
/// What:
///     `PipeAddress` holds the name of the pipe and who may open it.
/// Why:
///     The same address first looks for a running player and then,
///     when there is none,
///     names the pipe this process opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PipeAddress } from './pipe_identity';
/// ```
use super::pipe_identity::PipeAddress;
/// Imports the listening-pipe creation call.
/// What:
///     `server::create_listening_pipe` claims the single pipe name with its per-person DACL.
/// Why:
///     A drop server with no running holder becomes that holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as server from './server';
/// ```
use super::server;
/// Imports the reasons why a pipe was not created.
/// What:
///     `CreatePipeFailure` tells a name that another process holds from every other failure.
/// Why:
///     A held name means that a player started in the meantime and can take the list;
///     any other failure means that this process plays without a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CreatePipeFailure } from './server';
/// ```
use super::server::CreatePipeFailure;
/// Imports the holder construction and type.
/// What:
///     `Holder` is the running player's pipe owner;
///     `holder_from_pipe` starts its pipe thread around the given delivery state.
/// Why:
///     This start's already-queued drop list becomes the holder delivery without a second gather.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Holder, holderFromPipe } from '../windows';
/// ```
use super::{
    Holder,
    holder_from_pipe,
};
/// Imports what one opening of songs carries.
/// What:
///     `Opened` holds the paths,
///     the token that lets a window come to the front and whether to start playing.
/// Why:
///     The dropped list is put into the delivery queue as one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opened } from '../lib';
/// ```
use crate::Opened;
/// Imports the shared delivery queue and what one open carries.
/// What:
///     `DeliveryState` stores the first dropped list until the player registers its callback;
///     `Opened` holds the paths,
///     the absent activation token and the start-playing flag.
/// Why:
///     The -Embedding start becomes the holder with this same delivery queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from '../delivery';
/// import { Opened } from '../lib';
/// ```
use crate::delivery::DeliveryState;

/// What:
///     `EMBEDDING_WAIT` is how long a `-Embedding` server waits for COM to call `Drop`
///     before it ends without a window.
/// Why:
///     Windows starts the server only to deliver one call right away;
///     a server left behind by a cancelled call must not stay registered forever.
///     Written by Claude.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMBEDDING_WAIT_MS = 30_000;
/// ```
const EMBEDDING_WAIT: Duration = Duration::from_secs(30);

/// What:
///     `EmbeddingStart` is what a `-Embedding` server became after waiting for its first drop.
/// Why:
///     The player's `main` exits when another player took the list,
///     exits when nobody called,
///     or opens its window with the holder and queued list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EmbeddingStart =
///   | { kind: 'nobodyCame' }
///   | { kind: 'handedOver' }
///   | { kind: 'player'; holder?: Holder; paths: string[] };
/// ```
pub enum EmbeddingStart {
    /// COM never called `Drop` within the wait.
    NobodyCame,
    /// A running player took the one complete list over its pipe.
    HandedOver,
    /// This process becomes the player with the dropped list.
    Player {
        /// The pipe holder this process became,
        /// or `None` when a pipe could not be used and it starts alone.
        holder: Option<Holder>,
        /// The one dropped list in Explorer's order,
        /// already queued in the holder's delivery when `holder` is present.
        paths: Vec<std::path::PathBuf>,
    },
}

/// What:
///     `run_embedding_start` serves the drop target class for one `-Embedding` start,
///     waits up to `EMBEDDING_WAIT` for its first drop,
///     then hands the complete list to a running holder over the pipe or becomes the holder and player.
///     `app_id` is the application id that names the pipe;
///     `bound` is the longest pipe step.
/// Why:
///     Windows starts a local COM server with `-Embedding` when nobody serves the class;
///     a running player registers the same class itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runEmbeddingStart(appId: string, bound: number): EmbeddingStart
/// ```
pub fn run_embedding_start(
    app_id: &str,
    bound: Duration,
) -> EmbeddingStart {
    // What:     `address` is this application's pipe name and per-person permission list.
    // Why:      Both sending to a running player and becoming the holder use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOf(appId);
    // ```
    let address: PipeAddress = match pipe_identity::address_of(app_id) {
        Ok(found) => found,
        Err(reason) => {
            // What:     Logs why the pipe address could not be built.
            // Why:      The -Embedding server can still wait for a drop but cannot hand it on or hold a pipe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // ```
            tracing::warn!(%reason, "the Windows pipe address could not be built for an -Embedding start");
            // What:     Returns nobody-came so the process ends without a window.
            // Why:      Without an address the drop list has no holder destination.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'nobodyCame' };
            // ```
            return EmbeddingStart::NobodyCame;
        }
    };
    // What:     `delivery` is the queue the first drop enters and that becomes the holder's delivery.
    // Why:      Using one queue means no second list or gather.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivery = new DeliveryState();
    // ```
    let delivery: Arc<DeliveryState> = Arc::new(DeliveryState::new());
    // What:     `first_sender` and `first_receiver` carry the first dropped list to this thread.
    // Why:      This thread is blocked waiting for that list or for the wait to pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [firstSender, firstReceiver] = messageChannel<string[]>();
    // ```
    let (first_sender, first_receiver) = mpsc::channel::<Vec<std::path::PathBuf>>();
    // What:     `first_slot` holds the one-shot sender until the first drop uses it.
    // Why:      Later drops go only to the delivery queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstSlot = { sender: firstSender };
    // ```
    let first_slot: Mutex<Option<mpsc::Sender<Vec<std::path::PathBuf>>>> =
        Mutex::new(Some(first_sender));
    // What:     `extra_lists` holds drops that arrive after the first but before hand-over ends.
    // Why:      Those lists would otherwise queue in a delivery nobody reads when this start ends HandedOver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extraLists = [];
    // ```
    let extra_lists: Arc<Mutex<Vec<Vec<PathBuf>>>> = Arc::new(Mutex::new(Vec::new()));
    // What:     `extra_lists_for_drop` is the second owner the COM drop callback writes into.
    // Why:      The main thread drains it after stopping the class server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extraListsForDrop = extraLists;
    // ```
    let extra_lists_for_drop: Arc<Mutex<Vec<Vec<PathBuf>>>> = Arc::clone(&extra_lists);
    // What:     `delivery_for_drop` is the second owner of the same delivery queue.
    // Why:      The COM drop callback runs on its own thread after this function moves the server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deliveryForDrop = delivery;
    // ```
    let delivery_for_drop: Arc<DeliveryState> = Arc::clone(&delivery);
    // What:     `deliver` is the callback every drop calls:
    //           it queues the one list in `delivery` and reports the first one to this thread.
    // Why:      The running player gets the list through the same delivery whether it drops directly or via this server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deliver: DropDeliver = (paths) => {
    //   delivery.openReceived({ paths, activationToken: undefined, startPlaying: false });
    //   if (firstSlot.sender) { firstSlot.sender.send(paths); firstSlot.sender = null; }
    // };
    // ```
    let deliver: DropDeliver = Arc::new(move |paths: Vec<std::path::PathBuf>| {
        // What:     `queued` copies the path list for the delivery queue.
        // Why:      The first-drop channel also needs the original list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const queued = [...paths];
        // ```
        let queued: Vec<std::path::PathBuf> = paths.clone();
        // What:     Queues the dropped list as one open in the shared delivery.
        // Why:      If this server becomes the holder, the first list is already there for the player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // deliveryForDrop.openReceived({ paths: queued, activationToken: undefined, startPlaying: false });
        // ```
        delivery_for_drop.open_received(Opened {
            paths: queued,
            activation_token: None,
            start_playing: false,
        });
        // What:     `slot` gives exclusive access to the one-shot first sender.
        // Why:      The callback is a shared closure that another COM call may enter later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = firstSlot.lock();
        // ```
        let mut slot: MutexGuard<'_, Option<mpsc::Sender<Vec<std::path::PathBuf>>>> =
            super::lock_recovering(&first_slot);
        // What:     `first` is the sender only for the first drop.
        // Why:      This thread waits for exactly one notification.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = slot.take();
        // ```
        let first: Option<mpsc::Sender<Vec<std::path::PathBuf>>> = slot.take();
        drop(slot);
        if let Some(sender) = first {
            // What:     Sends the first dropped list to the waiting -Embedding start.
            // Why:      The main thread then decides to hand it on or become the player.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sender.send(paths);
            // ```
            let _ = sender.send(paths);
        } else {
            // What:     Keeps a later drop's list for hand-over after the server stops.
            // Why:      The first list is already being handed over and this selection must not be lost.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // extraLists.push(paths);
            // ```
            let mut extras: MutexGuard<'_, Vec<Vec<PathBuf>>> =
                super::lock_recovering(&extra_lists_for_drop);
            extras.push(paths);
        }
    });
    // What:     `server` is the running COM class server for this -Embedding process.
    // Why:      Windows launched us to serve one drop call and this registration answers it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = startDropTargetServer(deliver);
    // ```
    let server: DropTargetServer = match drop_target_server::start_drop_target_server(deliver) {
        Ok(started) => started,
        Err(reason) => {
            // What:     Logs why the drop target class could not be registered.
            // Why:      Without COM registration this -Embedding process cannot receive the drop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // ```
            tracing::warn!(%reason, "the -Embedding start could not serve the drop target class");
            // What:     Ends without a window.
            // Why:      No drop can arrive on a missing class registration.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'nobodyCame' };
            // ```
            return EmbeddingStart::NobodyCame;
        }
    };
    // What:     `first` is the first dropped path list or the wait's timeout/disconnect.
    // Why:      The -Embedding server waits a bounded time for COM to call Drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = firstReceiver.receiveWithin(EMBEDDING_WAIT);
    // ```
    // What:     `paths` is the first dropped list, or this start ends when the wait passes.
    // Why:      No window opens before songs arrive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = firstReceiver.receiveWithin(EMBEDDING_WAIT);
    // if (!paths.ok) { server.stop(); return { kind: 'nobodyCame' }; }
    // ```
    let paths: Vec<std::path::PathBuf> = match first_receiver.recv_timeout(EMBEDDING_WAIT) {
        Ok(found) => found,
        Err(_) => {
            // What:     Stops the COM class server when no drop arrived in time.
            // Why:      Windows then launches a new -Embedding start on the next Explorer request.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // server.stop();
            // ```
            server.stop();
            // What:     Logs that nobody called the -Embedding server.
            // Why:      The trial and a bug report see why the process ended without a window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info('the -Embedding drop target server ended without a drop');
            // ```
            tracing::info!("the -Embedding drop target server ended without a drop");
            // What:     Returns nobody-came.
            // Why:      The process exits without opening a window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'nobodyCame' };
            // ```
            return EmbeddingStart::NobodyCame;
        }
    };
    // What:     `deadline` bounds the pipe hand-over.
    // Why:      A hung holder must not keep this -Embedding process forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + bound;
    // ```
    let deadline: Instant = Instant::now() + bound;
    // What:     `answer` is whether a running holder took the complete list.
    // Why:      The server that is not the holder hands the list over the pipe and ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = tryHandOver(address, paths, false, true, deadline);
    // ```
    let answer: client::OwnerAnswer =
        client::try_hand_over(&address, &paths, false, true, deadline);
    match answer {
        client::OwnerAnswer::HandedOver => {
            // What:     Stops this process's class server.
            // Why:      The running player took the list; this process ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // server.stop();
            // ```
            server.stop();
            // What:     Hands over every extra list queued while the first was handed over.
            // Why:      No drop that arrived before the class was revoked may be lost.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // handOverQueuedExtras(address, extraLists, bound);
            // ```
            let extra_handed: usize = hand_over_queued_extras(&address, &extra_lists, bound);
            // What:     Logs the complete list hand-over.
            // Why:      The trial and a bug report see the running player took all paths in one call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info(`the running player took ${paths.length} dropped files`);
            // ```
            tracing::info!(
                app_id,
                files = paths.len(),
                extra_lists = extra_handed,
                "the running player took the -Embedding server's complete dropped list"
            );
            // What:     Returns handed-over.
            // Why:      This start ends without becoming a second player.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'handedOver' };
            // ```
            return EmbeddingStart::HandedOver;
        }
        client::OwnerAnswer::Alone => {
            // What:     Stops the class server after the holder failed to take the list.
            // Why:      This process continues alone without serving the class.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // server.stop();
            // ```
            server.stop();
            // What:     Returns the list for a player of its own.
            // Why:      A hung holder leaves the drop's songs unopened otherwise.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'player', holder: undefined, paths };
            // ```
            return EmbeddingStart::Player {
                holder: None,
                paths,
            };
        }
        client::OwnerAnswer::NoPipe => {}
    }
    // What:     `created` claims the one pipe name for this process.
    // Why:      No holder exists, so this -Embedding start becomes the player and its pipe holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = createListeningPipe(address);
    // ```
    match server::create_listening_pipe(&address) {
        Ok(pipe) => {
            // What:     `holder` is the new pipe owner sharing this start's delivery queue.
            // Why:      The dropped list already waits in `delivery` for the player's callback.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const holder = holderFromPipe(pipe, delivery, [], false, bound);
            // ```
            match holder_from_pipe(&address, pipe, delivery, Vec::new(), false, bound) {
                Ok(holder) => {
                    // What:     Attaches the already-running class server to the holder.
                    // Why:      Quitting gives the class object up together with the pipe name.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // holder.attachDropTarget(server);
                    // ```
                    holder.attach_drop_target(server);
                    // What:     Logs that this drop start became the holder.
                    // Why:      The trial sees the closed-player case became one player.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.info(`this -Embedding start holds the pipe ${address.name}`);
                    // ```
                    tracing::info!(
                        app_id,
                        pipe = %address.name,
                        "this -Embedding start holds the Windows pipe and serves later starts"
                    );
                    // What:     Returns this start as the player with its holder and list.
                    // Why:      Main builds one window and delivers the queued drop list.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'player', holder, paths };
                    // ```
                    return EmbeddingStart::Player {
                        holder: Some(holder),
                        paths,
                    };
                }
                Err(reason) => {
                    // What:     Logs why the pipe thread could not start.
                    // Why:      The player can still open its window with the dropped list.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.warn(reason);
                    // ```
                    tracing::warn!(%reason, "the -Embedding start could not start its pipe server");
                    // What:     Stops the drop target server and returns the list for a player alone.
                    // Why:      No holder exists to own the class server.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // server.stop();
                    // ```
                    server.stop();
                    // What:     Returns the player with the dropped list but no holder.
                    // Why:      Main opens the window and visits the dropped list directly.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'player', holder: undefined, paths };
                    // ```
                    return EmbeddingStart::Player {
                        holder: None,
                        paths,
                    };
                }
            }
        }
        Err(CreatePipeFailure::NameTaken) => {
            // What:     Tries the complete-list hand-over once more against the start that won the pipe create.
            // Why:      Two starts can both see no pipe and race to create it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const retried = tryHandOver(address, paths, false, true, deadline);
            // ```
            let retried: client::OwnerAnswer =
                client::try_hand_over(&address, &paths, false, true, deadline);
            match retried {
                client::OwnerAnswer::HandedOver => {
                    // What:     Stops this class server after the raced hand-over succeeded.
                    // Why:      The other start's player took the complete list; this process ends.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // server.stop();
                    // ```
                    server.stop();
                    // What:     Hands over any lists queued after the first while the race retry ran.
                    // Why:      The selection is kept when the class was still serving callers.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // handOverQueuedExtras(address, extraLists, bound);
                    // ```
                    let _ = hand_over_queued_extras(&address, &extra_lists, bound);
                    // What:     Returns handed-over.
                    // Why:      No second player or window starts.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'handedOver' };
                    // ```
                    return EmbeddingStart::HandedOver;
                }
                _ => {
                    // What:     Stops this class server when the race retry also failed.
                    // Why:      This process goes on alone with the dropped list.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // server.stop();
                    // ```
                    server.stop();
                    // What:     Returns the player with the list and no holder.
                    // Why:      The other pipe holder still exists but did not take the list.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'player', holder: undefined, paths };
                    // ```
                    return EmbeddingStart::Player {
                        holder: None,
                        paths,
                    };
                }
            }
        }
        Err(CreatePipeFailure::Other(reason)) => {
            // What:     Logs why the pipe could not be created.
            // Why:      The player can still open its window with the dropped list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // ```
            tracing::warn!(%reason, "the -Embedding start could not create the Windows pipe");
            // What:     Stops this class server without a holder to own it.
            // Why:      The process continues alone as the player.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // server.stop();
            // ```
            server.stop();
            // What:     Returns the player with the list and no holder.
            // Why:      Main opens one window with the dropped list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'player', holder: undefined, paths };
            // ```
            return EmbeddingStart::Player {
                holder: None,
                paths,
            };
        }
    }
}

/// What:
///     `drain_extra_lists` takes the lists queued after the first drop.
///     `extra` is the shared queue the drop callback pushed them into.
/// Why:
///     After the class server stops no further drop can arrive,
///     so draining hands over each selection once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drainExtraLists(extra: Vec<string[][]>): string[][] { return extra.splice(0); }
/// ```
fn drain_extra_lists(extra: &Mutex<Vec<Vec<PathBuf>>>) -> Vec<Vec<PathBuf>> {
    // What:     `lists` takes and empties the queued extra lists.
    // Why:      The same list must not be handed over twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lists = extra.splice(0);
    // ```
    let mut guard = super::lock_recovering(extra);
    // What:     Returns the queued lists in arrival order.
    // Why:      Handing them over keeps their order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lists;
    // ```
    return std::mem::take(&mut *guard);
}

/// What:
///     `hand_over_extra_lists` sends each queued list as a complete list to the running holder.
///     `address` names the holder's pipe;
///     `lists` are the lists in arrival order;
///     `bound` bounds each send.
/// Why:
///     A second selection that arrived during the first hand-over is handed on before this process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverExtraLists(address: PipeAddress, lists: string[][], bound: number): number
/// ```
fn hand_over_extra_lists(
    address: &PipeAddress,
    lists: Vec<Vec<PathBuf>>,
    bound: Duration,
) -> usize {
    // What:     `handed` counts how many extra lists the running player took.
    // Why:      The caller logs the count and the test asserts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let handed = 0;
    // ```
    let mut handed: usize = 0;
    // What:     `for list in lists` visits each queued list in arrival order.
    // Why:      Each list is handed over whole with its own deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const list of lists) { ... }
    // ```
    for list in lists {
        // What:     `deadline` bounds this extra list's hand-over.
        // Why:      The first list's deadline may already be spent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = performance.now() + bound;
        // ```
        let deadline: Instant = Instant::now() + bound;
        // What:     `answer` is whether the holder took this extra complete list.
        // Why:      The selection is handed on before this process ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = tryHandOver(address, list, false, true, deadline);
        // ```
        match client::try_hand_over(address, &list, false, true, deadline) {
            client::OwnerAnswer::HandedOver => {
                // What:     Counts the handed-over list and logs it.
                // Why:      The trial and a bug report see every extra selection arrived.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // handed += 1;
                // ```
                handed = handed.saturating_add(1);
                tracing::info!(
                    files = list.len(),
                    "the running player took an extra dropped list queued during hand-over"
                );
            }
            client::OwnerAnswer::Alone => {
                // What:     Logs that the holder refused or hung for this extra list.
                // Why:      The list could not be delivered and the reason stays visible.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.warn(`the running player did not take ${list.length} queued dropped files`);
                // ```
                tracing::warn!(
                    files = list.len(),
                    "the running player did not take a queued extra dropped list"
                );
            }
            client::OwnerAnswer::NoPipe => {
                // What:     Logs that no holder pipe answered this extra list.
                // Why:      No running player was reachable for the queued selection.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.warn(`no pipe for ${list.length} queued dropped files`);
                // ```
                tracing::warn!(
                    files = list.len(),
                    "no holder pipe answered a queued extra dropped list"
                );
            }
        }
    }
    // What:     Returns how many extra lists the running player took.
    // Why:      The caller logs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handed;
    // ```
    return handed;
}

/// What:
///     `hand_over_queued_extras` drains `extra` and hands each list to the holder at `address`.
/// Why:
///     The HandedOver paths stop the class server first and then call this,
///     so no late drop is missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverQueuedExtras(address: PipeAddress, extra: string[][], bound: number): number {
///   return handOverExtraLists(address, drainExtraLists(extra), bound);
/// }
/// ```
fn hand_over_queued_extras(
    address: &PipeAddress,
    extra: &Mutex<Vec<Vec<PathBuf>>>,
    bound: Duration,
) -> usize {
    // What:     `lists` are the queued extra lists in arrival order.
    // Why:      The queue is emptied before any send runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lists = drainExtraLists(extra);
    // ```
    let lists: Vec<Vec<PathBuf>> = drain_extra_lists(extra);
    // What:     Returns the number of extra lists handed on.
    // Why:      The caller logs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handOverExtraLists(address, lists, bound);
    // ```
    return hand_over_extra_lists(address, lists, bound);
}

/// Tests of the extra lists queued while the first drop is handed over.
/// Role of this sidecar:
/// every queued selection reaches the running holder in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './embedding_start_tests';
/// ```
#[cfg(test)]
#[path = "embedding_start_tests.rs"]
mod tests;
