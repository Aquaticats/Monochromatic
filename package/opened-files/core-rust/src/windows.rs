//! Windows:
//! one named pipe for each application and each person's session carries later starts to the running player.
//!
//! The first start creates a local named pipe named for the application,
//! this Windows session and the current user's security identifier,
//! with a DACL that allows only that person.
//! A later start connects to it within the crate's bound,
//! gives the running player the right to come forward,
//! sends its paths or none,
//! waits for the one-byte answer and ends with success.
//! A start that finds no pipe becomes the owner and serves later starts.
//! A start whose owner hangs,
//! refuses or disappears before answering goes on as its own program.
//!
//! The owner gathers the paths that arrive in one short burst,
//! so Explorer starting one process for each selected song delivers one list in a stable case-insensitive path order,
//! up to twenty songs.

/// Imports the shared queue and callback of received opens.
/// What:
///     `DeliveryState` stores opens until the program registers its callback.
/// Why:
///     The pipe thread queues opens in the same state the holder hands to the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from '../delivery';
/// ```
use crate::delivery::DeliveryState;
/// Imports what one received open says and what became of a start.
/// What:
///     `Opened` holds the paths and activation token;
///     `Started` has the three start outcomes.
/// Why:
///     Windows builds `Opened` and returns `Started` through the shared interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Opened, Started } from '../lib';
/// ```
use crate::{
    Opened,
    Started,
};
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The start's named paths are queued for delivery to the running player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the synchronization primitives of the holder.
/// What:
///     `Arc` counts owners of the delivery state;
///     `Mutex` and `MutexGuard` guard the join handle and release flag.
/// Why:
///     The main thread,
/// the pipe thread and the quit path share the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};
/// Imports the thread builder and join handle.
/// What:
///     `Builder::spawn` creates a named thread and reports failure;
///     `JoinHandle` joins the server thread before the stop event closes.
/// Why:
///     The owner's pipe thread must be joined before its handles are dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:worker_threads';
/// ```
use std::thread::{
    self,
    JoinHandle,
};
/// Imports the time types.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a monotonic time point.
/// Why:
///     One deadline bounds the later start's whole hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Imports the Win32 event signalling call.
/// What:
///     `SetEvent` signals an event handle.
/// Why:
///     Quit signals the stop event so the pipe thread ends and closes the pipe name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event call.
/// ```
use windows::Win32::System::Threading::SetEvent;
/// Imports the client,
/// identity,
/// pipe I/O and server modules.
/// What:
///     `client` connects and sends;
///     `pipe_identity` computes the pipe name and DACL;
///     `pipe_io` owns handles and events;
///     `pipe_instances` creates pipe instances and hands connected ones to workers;
///     `server` serves and gathers;
///     `wire` encodes and orders paths.
/// Why:
///     Each role lives in a file of its own under this Windows module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as client from './windows/client';
/// import * as pipe_io from './windows/pipe_io';
/// import * as server from './windows/server';
/// ```
mod client;
/// The COM drop target Explorer calls for the player's open verb.
/// The windows implement macro gets this allowance because it expands a binding beside the interface name.
#[allow(clippy::shadow_reuse)]
mod drop_target;
/// The drop data object path extraction.
mod drop_target_paths;
/// The dedicated COM apartment thread serving the drop target class.
mod drop_target_server;
/// What a -Embedding COM start does while it waits for its first drop.
mod embedding_start;
/// Starting the running holder's drop target class beside its start.
mod holder_drop_target;
/// The pipe name and its per-person permission list.
mod pipe_identity;
/// Creating waiting pipe instances and handing connected ones to workers.
mod pipe_instances;
/// Overlapped pipe I/O,
/// handles and events.
mod pipe_io;
/// Serving one connected later-start client.
mod serve_client;
/// The owner's listening pipe,
/// its clients and path gathering.
mod server;
/// Waiting for pipe events:
/// a read,
/// a write,
/// a connection,
/// the quit and the gather wake.
mod waiting_on_pipe_events;
/// The UTF-16 request format and the gathered path order.
mod wire;

/// What:
///     `EmbeddingStart` is what a `-Embedding` COM start became;
///     `run_embedding_start` serves the class and waits for its first drop.
/// Why:
///     The player's main calls them only when Windows started the program with `-Embedding`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type EmbeddingStart, runEmbeddingStart } from './embedding_start';
/// ```
pub use embedding_start::{
    EmbeddingStart,
    run_embedding_start,
};

/// What:
///     `Holder` is the named pipe this start owns while it runs the program.
/// Why:
///     The program receives later starts through it and stops serving them on quit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Holder { constructor(private state: Arc<HolderState>) {} }
/// ```
pub struct Holder {
    /// The delivery queue,
    /// stop event and server thread of this owner.
    state: Arc<HolderState>,
}

/// What:
///     `HolderState` holds what the owner's pipe thread and the quit path share.
/// Why:
///     The owner stops serving by signalling the event and joining the one server thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HolderState = { delivery: DeliveryState; stopEvent: Shared<OwnedEvent>; join: Mutex<JoinHandle<()> | null>; released: Mutex<boolean> };
/// ```
pub(crate) struct HolderState {
    /// The queue and callback every gathered open goes to.
    pub(crate) delivery: Arc<DeliveryState>,
    /// The manual-reset event that asks the server and its workers to end.
    stop_event: Arc<pipe_io::OwnedEvent>,
    /// The server thread,
    /// taken and joined once on release.
    join: Mutex<Option<JoinHandle<()>>>,
    /// Whether the name was already given up,
    /// under one lock so a second release waits for the first.
    released: Mutex<bool>,
    /// The COM drop target class server for the running player,
    /// absent until the player asks for it or when this holder had none.
    pub(crate) drop_target: Mutex<holder_drop_target::DropTargetSlot>,
}

/// What:
///     `lock_recovering` takes a mutex guard and recovers the value after a panic poisoned the lock.
///     `T` is the guarded type.
/// Why:
///     A panicking callback must not make the holder leak its pipe thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockLock<T>(mutex: Mutex<T>): T {
///   try { return mutex.lock(); } catch (e) { return e.inner; }
/// }
/// ```
pub(crate) fn lock_recovering<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // What:     `match mutex.lock()` takes the guard on success or the poisoned guard's inner state.
    // Why:      Every holder guard stays usable after a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mutex.lock();
    // ```
    return match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// Methods of `Holder`.
impl Holder {
    /// What:
    ///     `deliver_to` registers `deliver` for every later open and hands it the queued opens in arrival order.
    ///     `deliver` is any callable taking an `Opened`,
    ///     may be called from any thread and is kept for the holder's life.
    /// Why:
    ///     The program wires the holder to its engine once the engine exists;
    ///     an open that arrived while the window was being built waits in the queue.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deliverTo(deliver: (opened: Opened) => void): void { this.state.delivery.deliverTo(deliver); }
    /// ```
    pub fn deliver_to(
        &self,
        deliver: impl Fn(Opened) + Send + Sync + 'static,
    ) {
        // What:     Stores the callback and calls it for every queued open.
        // Why:      The pipe thread later calls the same state for each gathered open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.delivery.deliverTo(deliver);
        // ```
        self.state.delivery.deliver_to(deliver);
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
    /// serveDropTarget(): void { serveDropTargetForHolder(this.state); }
    /// ```
    pub fn serve_drop_target(&self) {
        // What:     Hands the shared holder state to the registration helper.
        // Why:      The helper owns the spawn and the slot locks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // serveDropTargetForHolder(this.state);
        // ```
        holder_drop_target::serve(&self.state);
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
    /// attachDropTarget(server: DropTargetServer): void { attachDropTargetToHolder(this.state, server); }
    /// ```
    pub(crate) fn attach_drop_target(
        &self,
        server: drop_target_server::DropTargetServer,
    ) {
        // What:     Hands the shared holder state and server to the attach helper.
        // Why:      The helper stops old or late servers outside the slot lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // attachDropTargetToHolder(this.state, server);
        // ```
        holder_drop_target::attach(&self.state, server);
    }

    /// What:
    ///     `release_name` stops serving later starts:
    ///     it signals the stop event and joins the pipe thread,
    ///     which closes the pipe and removes its name.
    ///     A second call waits for the first and sends nothing.
    /// Why:
    ///     Quit gives the name up as its first step,
    ///     so a new start does not hand its songs to a player that will not play them (D158,
    ///     D171).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// releaseName(): void {
    ///   const released = this.state.released.lock();
    ///   if (*released) return;
    ///   *released = true;
    ///   setEvent(this.state.stopEvent);
    ///   const thread = this.state.join.lock().take();
    ///   if (thread) thread.join();
    /// }
    /// ```
    pub fn release_name(&self) {
        // What:     `released` holds the release flag under its lock until the thread has ended.
        // Why:      A second caller returning early could let a new start connect to a pipe still closing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const released = lockRecovering(this.state.released);
        // ```
        let mut released: MutexGuard<'_, bool> = lock_recovering(&self.state.released);
        // What:     `if *released` checks whether an earlier call already released the name.
        // Why:      The stop event and join happen once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (*released) return;
        // ```
        if *released {
            // What:     Returns at once for a repeated release.
            // Why:      The first call has already stopped the pipe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What:     Marks the name as released while this call still holds the release lock.
        // Why:      Another caller waits on the lock until the join has finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // *released = true;
        // ```
        *released = true;
        // What:     `drop_target` takes any COM class server and marks the slot released.
        // Why:      The running player stops answering the drop class before its pipe name goes;
        //           a server that registers late sees the released flag and stops itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dropTarget = takeForRelease(this.state);
        // ```
        let drop_target: Option<drop_target_server::DropTargetServer> =
            holder_drop_target::take_for_release(&self.state);
        if let Some(server) = drop_target {
            // What:     Stops and joins the COM class server.
            // Why:      Windows starts a new -Embedding process for the next drop instead of reaching a quitting player.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // server.stop();
            // ```
            server.stop();
        }
        // What:     Signals the manual-reset stop event so the server loop leaves.
        // Why:      The pipe handle closes when the server thread drops it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setEvent(this.state.stopEvent.raw());
        // ```
        // SAFETY: the event is live as long as this holder owns it.
        let _ = unsafe { SetEvent(self.state.stop_event.raw()) };
        // What:     `thread` takes the server thread's join handle out of its slot.
        // Why:      It is joined once below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const thread = lockRecovering(this.state.join).take();
        // ```
        let thread: Option<JoinHandle<()>> = {
            // What:     `slot` guards the join-handle option for just the take.
            // Why:      The lock is not held while joining.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const slot = lockRecovering(this.state.join);
            // ```
            let mut slot: MutexGuard<'_, Option<JoinHandle<()>>> =
                lock_recovering(&self.state.join);
            // What:     `slot.take()` leaves nothing behind and yields the handle.
            // Why:      A second release must not join it again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // slot.take();
            // ```
            slot.take()
        };
        // What:     `if let Some(handle) = thread` joins a thread that was spawned.
        // Why:      Closing the pipe happens before this method returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (thread) thread.join();
        // ```
        if let Some(handle) = thread {
            // What:     `handle.join()` waits for the server thread to close its pipe and exit.
            // Why:      After this returns the pipe name no longer exists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // handle.join();
            // ```
            match handle.join() {
                Ok(()) => {}
                Err(_) => {
                    // What:     Logs that the pipe thread panicked while ending.
                    // Why:      The name is still closed by the dropped handle, and the log keeps the fault.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.warn('the pipe server thread panicked while stopping');
                    // ```
                    tracing::warn!("the pipe server thread panicked while stopping");
                }
            }
        }
        // What:     Logs that the running player stopped serving later starts.
        // Why:      The quit path's log records when the name became free.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.info('the running player stopped serving later starts');
        // ```
        tracing::info!("the running player stopped serving later starts");
    }
}

/// What:
///     `Drop for Holder` releases the name if the program forgot to.
/// Why:
///     The pipe name must disappear with the last owner of the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A finalizer that releases the name.
/// ```
impl Drop for Holder {
    /// What:
    ///     `drop` calls `release_name`.
    /// Why:
    ///     The server thread and stop event are closed in the right order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finalize() { this.releaseName(); }
    /// ```
    fn drop(&mut self) {
        // What:     Releases the name and joins the thread before fields drop.
        // Why:      The stop event must outlive the thread's last wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.releaseName();
        // ```
        self.release_name();
    }
}

/// What:
///     `install_macos_open_handler` does nothing on Windows.
/// Why:
///     The player calls it on every system;
///     Windows receives later starts through the named pipe instead of AppKit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installMacosOpenHandler(): void {}
/// ```
pub fn install_macos_open_handler() {
    // What:     Nothing runs on Windows.
    // Why:      The call is shared with macOS without a `cfg` at the player's call site.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
}

/// What:
///     `holder_from_pipe` starts the named pipe server thread around `delivery`
///     and wraps it in a `Holder`.
///     `address` is the pipe name and permission list the server replaces instances under;
///     `pipe` is the created listening pipe;
///     `delivery` is the queue and callback shared with the program;
///     `initial` is the first start's own paths for the gather;
///     `start_playing` is its start-playing flag;
///     `bound` bounds one client's request.
/// Why:
///     Normal starts and a -Embedding start that becomes the holder both need the same pipe thread owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holderFromPipe(address: PipeAddress, pipe: OwnedHandle, delivery: DeliveryState, initial: string[], startPlaying: boolean, bound: Duration): Holder
/// ```
pub(crate) fn holder_from_pipe(
    address: &pipe_identity::PipeAddress,
    pipe: pipe_io::OwnedHandle,
    delivery: Arc<DeliveryState>,
    initial: Vec<PathBuf>,
    start_playing: bool,
    bound: Duration,
) -> Result<Holder, String> {
    // What:     `owned_stop_event` is the manual-reset event that ends the server thread on quit.
    // Why:      Releasing the name signals it and joins the thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopEvent = createStopEvent();
    // ```
    let owned_stop_event: pipe_io::OwnedEvent = match pipe_io::create_stop_event() {
        Ok(created) => created,
        Err(reason) => {
            // What:     Returns the stop-event creation failure.
            // Why:      Without it the owner could not stop promptly on quit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error(`the Windows pipe stop event could not be created: ${reason}`);
            // ```
            return Err(format!(
                "the Windows pipe stop event could not be created: {reason}"
            ));
        }
    };
    // What:     `event` is the auto-reset event for the listening pipe's overlapped connects.
    // Why:      The server waits on it for each client connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const event = createEvent();
    // ```
    let event: pipe_io::OwnedEvent = match pipe_io::create_event() {
        Ok(created) => created,
        Err(reason) => {
            // What:     Returns the wait-event creation failure.
            // Why:      Without it no connection can be waited on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error(`the Windows pipe wait event could not be created: ${reason}`);
            // ```
            return Err(format!(
                "the Windows pipe wait event could not be created: {reason}"
            ));
        }
    };
    // What:     `gather_event` is the auto-reset event a worker signals after it adds paths to the gather.
    // Why:      The listener waits on it beside the connect event and the stop event,
    //           so the last later start's paths are delivered without another connection.
    let gather_event: pipe_io::OwnedEvent = match pipe_io::create_event() {
        Ok(created) => created,
        Err(reason) => {
            // What:     Returns the gather-wake creation failure.
            // Why:      Without it the listener could never wake for a quiet-time delivery.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error(`the Windows pipe gather wake event could not be created: ${reason}`);
            // ```
            return Err(format!(
                "the Windows pipe gather wake event could not be created: {reason}"
            ));
        }
    };
    // What:     `stop_event` is shared by the holder, the listener and every worker.
    // Why:      A worker may outlive the listener briefly, and the event must stay open for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stopEvent = shared(stopEvent);
    // ```
    let stop_event: Arc<pipe_io::OwnedEvent> = Arc::new(owned_stop_event);
    // What:     `thread_stop_event` is the second shared owner of the stop event for the server thread.
    // Why:      The holder keeps one owner while the thread holds its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threadStopEvent = stopEvent;
    // ```
    let thread_stop_event: Arc<pipe_io::OwnedEvent> = Arc::clone(&stop_event);
    // What:     `thread_gather_event` is the server thread's shared owner of the gather wake.
    // Why:      The listener waits on it while the workers signal it through the gather.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threadGatherEvent = gatherEvent;
    // ```
    let thread_gather_event: Arc<pipe_io::OwnedEvent> = Arc::new(gather_event);
    // What:     `thread_address` is the owned pipe name and permission list the thread replaces instances under.
    // Why:      The server thread outlives this function and needs its own copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threadAddress = { ...address };
    // ```
    let thread_address: pipe_identity::PipeAddress = pipe_identity::PipeAddress {
        name: address.name.clone(),
        sddl: address.sddl.clone(),
    };
    // What:     `thread_delivery` is the second shared owner of the queue given to the server thread.
    // Why:      The holder and the thread both reach the same delivery state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threadDelivery = delivery;
    // ```
    let thread_delivery: Arc<DeliveryState> = Arc::clone(&delivery);
    // What:     `spawned` starts the named pipe server thread.
    // Why:      The player's own thread goes on building its window while later starts are served.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spawned = spawnThread('opened-files-pipe', () => serve(pipe, event, initial, threadDelivery, bound, stopRaw, gatherEvent, threadAddress));
    // ```
    let spawned = thread::Builder::new()
        .name("opened-files-pipe".to_string())
        .spawn(move || {
            server::serve(
                pipe,
                event,
                initial,
                start_playing,
                thread_delivery,
                bound,
                thread_stop_event,
                thread_gather_event,
                thread_address,
            );
        });
    // What:     `thread` is the join handle or the spawn failure reason.
    // Why:      A failed spawn closes the pipe and starts alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thread = spawned instanceof Error ? return new Error(...) : spawned;
    // ```
    let thread: JoinHandle<()> = match spawned {
        Ok(handle) => handle,
        Err(error) => {
            // What:     Returns the pipe thread spawn failure.
            // Why:      The caller logs it and continues without serving later starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error(`cannot start the pipe server thread: ${error.message}`);
            // ```
            return Err(format!("cannot start the pipe server thread: {error}"));
        }
    };
    // What:     Returns the holder around the delivery queue,
    //           stop event and server thread.
    // Why:      The program receives later opens through it and releases the name on quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Holder({ delivery, stopEvent, join: thread, released: false, dropTarget: null });
    // ```
    return Ok(Holder {
        state: Arc::new(HolderState {
            delivery,
            stop_event,
            join: Mutex::new(Some(thread)),
            released: Mutex::new(false),
            drop_target: Mutex::new(holder_drop_target::new_slot()),
        }),
    });
}

/// What:
///     `hand_over_or_serve` is the platform entry point:
///     it connects to the running player's pipe and sends `paths` and `start_playing` (or none),
///     or creates the pipe and serves later starts,
///     or goes on alone when no pipe can be used.
/// Why:
///     One call at a start decides whether this process opens files itself or ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverOrServe(appId: string, paths: string[], startPlaying: boolean, bound: Duration): Started
/// ```
pub(crate) fn hand_over_or_serve(
    app_id: &str,
    paths: &[PathBuf],
    start_playing: bool,
    bound: Duration,
) -> Started {
    // What:     `address` is the pipe name and permission list for this app, session and person.
    // Why:      Both the owner and a later start use the same address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOf(appId);
    // ```
    let address: pipe_identity::PipeAddress = match pipe_identity::address_of(app_id) {
        Ok(found) => found,
        Err(reason) => {
            // What:     Logs why the pipe address could not be built and starts alone.
            // Why:      Without the user's SID and session the pipe cannot be named or secured.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // return { kind: 'alone' };
            // ```
            tracing::warn!(%reason, "the Windows pipe address could not be built; this start is its own program");
            return Started::Alone;
        }
    };
    // What:     `deadline` is the single bound for connecting, sending and waiting for the answer.
    // Why:      Neither a busy pipe nor a hung owner may hold the later start longer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + bound;
    // ```
    let deadline: Instant = Instant::now() + bound;
    // What:     `answer` is what the connect-and-send attempt against an existing owner became.
    // Why:      HandedOver and Alone decide this start; NoPipe lets it try to become the owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = tryHandOver(address, paths, startPlaying, deadline);
    // ```
    match client::try_hand_over(&address, paths, start_playing, false, deadline) {
        client::OwnerAnswer::HandedOver => {
            // What:     Logs that the running player took this start's request.
            // Why:      The log names the hand-over and its file count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info(`the running player took ${paths.length} files`);
            // return { kind: 'handedOver' };
            // ```
            tracing::info!(
                app_id,
                files = paths.len(),
                pipe = %address.name,
                "the running player took this start's request"
            );
            return Started::HandedOver;
        }
        client::OwnerAnswer::Alone => {
            // What:     Returns Alone so this start opens as its own program.
            // Why:      The owner existed but refused, hung or failed before the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'alone' };
            // ```
            return Started::Alone;
        }
        client::OwnerAnswer::NoPipe => {}
    }
    // What:     `created` tries to create the one listening pipe as the first start.
    // Why:      Only one start claims the name with the first-instance flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = createListeningPipe(address);
    // ```
    match server::create_listening_pipe(&address) {
        Ok(pipe) => {
            // What:     `delivery` is the queue and callback shared with the program.
            // Why:      The server thread stores gathered opens there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const delivery = new DeliveryState();
            // ```
            let delivery: Arc<DeliveryState> = Arc::new(DeliveryState::new());
            // What:     `holder` is the pipe owner around this start's delivery queue.
            // Why:      Later opens and the first start's paths reach the program through it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const holder = holderFromPipe(pipe, delivery, paths, startPlaying, bound);
            // ```
            let holder: Holder = match holder_from_pipe(
                &address,
                pipe,
                delivery,
                paths.to_vec(),
                start_playing,
                bound,
            ) {
                Ok(created) => created,
                Err(reason) => {
                    // What:     Logs why the pipe server could not start and starts alone.
                    // Why:      The player still runs without serving later starts.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.warn(reason);
                    // return { kind: 'alone' };
                    // ```
                    tracing::warn!(%reason, "the Windows pipe server could not start; this start is its own program");
                    return Started::Alone;
                }
            };
            // What:     Logs that this start owns the pipe and serves later starts.
            // Why:      The trial log names the owner and the pipe it holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info(`this start holds the pipe ${address.name}`);
            // return { kind: 'holding', holder };
            // ```
            tracing::info!(
                app_id,
                pipe = %address.name,
                "this start holds the Windows pipe and serves later starts"
            );
            return Started::Holding(holder);
        }
        Err(server::CreatePipeFailure::NameTaken) => {
            // What:     Tries the hand-over once more against the process that won the create race.
            // Why:      Two first starts can both see no pipe and race to create it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const retried = tryHandOver(address, paths, startPlaying, deadline);
            // return retried.kind === 'handedOver' ? { kind: 'handedOver' } : { kind: 'alone' };
            // ```
            match client::try_hand_over(&address, paths, start_playing, false, deadline) {
                client::OwnerAnswer::HandedOver => {
                    // What:     Logs the successful raced hand-over.
                    // Why:      The other start won the name and took this one's request.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.info('the other first start took this start\'s request');
                    // ```
                    tracing::info!(
                        app_id,
                        files = paths.len(),
                        "the other first start won the pipe and took this start's request"
                    );
                    return Started::HandedOver;
                }
                _ => {
                    // What:     Returns Alone when the race retry did not hand over.
                    // Why:      This start opens as its own program.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'alone' };
                    // ```
                    return Started::Alone;
                }
            }
        }
        Err(server::CreatePipeFailure::Other(reason)) => {
            // What:     Logs why the pipe could not be created and starts alone.
            // Why:      The player still runs without serving later starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // return { kind: 'alone' };
            // ```
            tracing::warn!(%reason, "the Windows pipe could not be created; this start is its own program");
            return Started::Alone;
        }
    }
}

/// The hand-over,
/// gathering and bound tests.
#[cfg(test)]
#[path = "windows/hand_over_tests.rs"]
mod hand_over_tests;
/// The pipe name and permission list tests.
#[cfg(test)]
#[path = "windows/pipe_identity_tests.rs"]
mod pipe_identity_tests;
/// Tests of the Windows pipe wire format,
/// its identity and its hand-over rules live in sidecar files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './windows/wire_tests';
/// ```
#[cfg(test)]
#[path = "windows/wire_tests.rs"]
mod wire_tests;
