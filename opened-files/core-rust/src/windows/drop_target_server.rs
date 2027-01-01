//! The dedicated COM apartment thread that serves the player's drop target class.
//!
//! The thread initializes COM as a single-threaded apartment,
//! registers the class factory for the player's class id,
//! pumps Windows messages for COM calls,
//! and revokes the class object when the player asks it to stop.
//! `Drop` runs on this thread and only queues the one path list it read;
//! the player's window,
//! engine and pipe thread never wait for COM on this thread.

/// Imports the class factory and class id.
/// What:
///     `DropTargetClassFactory` builds one drop target object per COM request;
///     `DROP_TARGET_CLASS_GUID` is the class id this server registers.
/// Why:
///     COM looks up the class factory under that class id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DropTargetClassFactory, DROP_TARGET_CLASS_GUID } from './drop_target';
/// ```
use super::drop_target::{
    DROP_TARGET_CLASS_GUID,
    DropDeliver,
    DropTargetClassFactory,
};
/// Imports the crate's step bound.
/// What:
///     `STEP_BOUND` is the three-second longest wait for one COM or pipe step.
/// Why:
///     A thread that fails to register reports within a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STEP_BOUND } from '../lib';
/// ```
use crate::STEP_BOUND;
/// Imports the channel that reports the thread's start result.
/// What:
///     `mpsc::channel` carries one `Result<u32, String>` from the new thread to its starter.
/// Why:
///     The starter must know the thread id before it can post the stop message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [ready, started] = messageChannel<Result<number, string>>();
/// ```
use std::sync::mpsc;
/// Imports the thread builder and join handle.
/// What:
///     `thread::Builder` names and spawns the COM thread;
///     `JoinHandle` joins it on stop.
/// Why:
///     The class object must be revoked and COM uninitialized before the thread ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:worker_threads';
/// ```
use std::thread::{
    self,
    JoinHandle,
};
/// Imports the length of time.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The readiness wait takes its bound as a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;
/// Imports the message parameter wrapper types.
/// What:
///     `WPARAM` and `LPARAM` are the integer arguments of a thread message.
/// Why:
///     `PostThreadMessageW` takes them even for `WM_QUIT` with zero values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WParam = number; type LParam = number;
/// ```
use windows::Win32::Foundation::{
    LPARAM,
    WPARAM,
};
/// Imports the COM initialization and class-object calls.
/// What:
///     `CoInitializeEx` starts COM on this thread as a single-threaded apartment;
///     `CoRegisterClassObject` publishes the class factory under the class id;
///     `CoRevokeClassObject` withdraws it on stop;
///     `CoUninitialize` ends COM on this thread;
///     `CLSCTX_LOCAL_SERVER` names an out-of-process server;
///     `REGCLS_MULTIPLEUSE` lets COM reuse this registration;
///     `COINIT_APARTMENTTHREADED` and `COINIT_DISABLE_OLE1DDE` pick an STA without OLE 1 support.
/// Why:
///     Explorer reaches the running player when its class object is registered,
///     and Windows starts `-Embedding` when none is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native COM apartment and class registration calls.
/// ```
use windows::Win32::System::Com::{
    CLSCTX_LOCAL_SERVER,
    COINIT_APARTMENTTHREADED,
    COINIT_DISABLE_OLE1DDE,
    CoInitializeEx,
    CoRegisterClassObject,
    CoRevokeClassObject,
    CoUninitialize,
    IClassFactory,
    REGCLS_MULTIPLEUSE,
};
/// Imports the thread id call.
/// What:
///     `GetCurrentThreadId` names the calling thread.
/// Why:
///     The stopping thread posts `WM_QUIT` to that exact thread id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 thread id call.
/// ```
use windows::Win32::System::Threading::GetCurrentThreadId;
/// Imports the message-loop calls that dispatch COM requests on an STA thread.
/// What:
///     `GetMessageW` waits for one thread message;
///     `PeekMessageW` with `PM_NOREMOVE` creates the thread's message queue;
///     `TranslateMessage` and `DispatchMessageW` dispatch the message;
///     `PostThreadMessageW` posts the quit message from the stopping thread;
///     `MSG` receives one message;
///     `WM_QUIT` ends the loop.
/// Why:
///     A COM single-threaded apartment delivers its calls through this message loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 message loop calls.
/// ```
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW,
    GetMessageW,
    MSG,
    PM_NOREMOVE,
    PeekMessageW,
    PostThreadMessageW,
    TranslateMessage,
    WM_QUIT,
};
/// Imports the Win32 boolean.
/// What:
///     `BOOL` is Win32's 32-bit boolean.
/// Why:
///     `GetMessageW` returns a `BOOL` the loop checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bool = number;
/// ```
use windows_core::BOOL;

/// What:
///     `DropTargetServer` owns the COM thread that serves the drop target class.
/// Why:
///     The player holds it while it runs and stops it before it stops serving later starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DropTargetServer { private threadId: number; private join: JoinHandle | null; }
/// ```
pub(crate) struct DropTargetServer {
    /// The COM thread's Windows thread id,
    /// where the stop message is posted.
    thread_id: u32,
    /// The COM thread's join handle,
    /// taken once when stopping.
    join: Option<JoinHandle<()>>,
}

/// What:
///     `start_drop_target_server` starts the dedicated COM thread,
///     waits until its class factory is registered,
///     and returns the handle that stops it.
///     `deliver` is called with one path list for every drop COM hands to the class.
/// Why:
///     The running player serves its drop target class without placing COM on its window or engine thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startDropTargetServer(deliver: DropDeliver): DropTargetServer
/// ```
pub(crate) fn start_drop_target_server(deliver: DropDeliver) -> Result<DropTargetServer, String> {
    // What:     `ready_sender` and `ready_receiver` carry the thread's start result.
    // Why:      The starter needs the thread id and any registration error before returning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [readySender, readyReceiver] = messageChannel<Result<number, string>>();
    // ```
    let (ready_sender, ready_receiver) = mpsc::channel::<Result<u32, String>>();
    // What:     `spawned` starts the named COM thread.
    // Why:      The thread owns the class factory registration and message loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spawned = spawnThread('opened-files-drop-target', () => serveClass(readySender, deliver));
    // ```
    let spawned = thread::Builder::new()
        .name("opened-files-drop-target".to_string())
        .spawn(move || {
            serve_class(ready_sender, deliver);
        });
    // What:     `join` is the thread's join handle or the spawn failure reason.
    // Why:      A failed spawn cannot serve any drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const join = spawned instanceof Error ? return new Error(...) : spawned;
    // ```
    let join: JoinHandle<()> = match spawned {
        Ok(handle) => handle,
        Err(error) => {
            // What:     Returns the thread spawn failure.
            // Why:      Without the thread the COM class cannot be served.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error(`cannot start the drop target thread: ${error.message}`);
            // ```
            return Err(format!("cannot start the drop target thread: {error}"));
        }
    };
    // What:     `started` is the thread's report, or a timeout.
    // Why:      Registration may fail and must reach the caller instead of being lost on the thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = readyReceiver.receiveWithin(STEP_BOUND);
    // ```
    // What:     `registered` is the thread id and join handle or the start reason.
    // Why:      A timed-out thread is left detached so a hung COM call cannot hang the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registered = waitForRegistration(readyReceiver, join, STEP_BOUND);
    // ```
    let registered: (u32, JoinHandle<()>) =
        match wait_for_registration(ready_receiver, join, STEP_BOUND) {
            Ok((thread_id, ready_join)) => (thread_id, ready_join),
            Err(reason) => {
                // What:     Returns the registration failure.
                // Why:      The caller logs it and runs without a drop target server.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return new Error(reason);
                // ```
                return Err(reason);
            }
        };
    // What:     Returns the server handle with its thread id and join handle.
    // Why:      The holder or -Embedding start can stop the class object later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new DropTargetServer(registered.threadId, registered.join);
    // ```
    return Ok(DropTargetServer {
        thread_id: registered.0,
        join: Some(registered.1),
    });
}

/// What:
///     `wait_for_registration` waits up to `bound` for the COM thread to report its id or failure.
///     `ready` is the report channel;
///     `join` is the COM thread's join handle.
/// Why:
///     A thread stuck in a COM call must not hold the starter forever;
///     on timeout its handle is dropped so the thread revokes its class when its send fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForRegistration(ready: Receiver<Result<number, string>>, join: JoinHandle, bound: number): [number, JoinHandle]
/// ```
fn wait_for_registration(
    ready: mpsc::Receiver<Result<u32, String>>,
    join: JoinHandle<()>,
    bound: Duration,
) -> Result<(u32, JoinHandle<()>), String> {
    // What:     `started` is the thread report, a timeout, or a disconnected channel.
    // Why:      Only a reported id lets the server handle stop the class later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = ready.receiveWithin(bound);
    // ```
    let started = ready.recv_timeout(bound);
    // What:     `match started` maps each wait result to the id and handle or a reason.
    // Why:      A timeout leaves the thread detached instead of joining it without a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mapRegistration(started, join);
    // ```
    match started {
        Ok(Ok(thread_id)) => {
            // What:     Returns the thread id and its join handle.
            // Why:      The caller can stop and join the registered class server.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [thread_id, join];
            // ```
            return Ok((thread_id, join));
        }
        Ok(Err(reason)) => {
            // What:     Joins the thread that reported its failure.
            // Why:      It has already left its COM apartment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // join.join();
            // ```
            let _ = join.join();
            // What:     Returns the registration failure.
            // Why:      The caller logs it and runs without a drop target server.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error(reason);
            // ```
            return Err(reason);
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            // What:     Logs that the COM thread did not answer within the bound.
            // Why:      The thread is left to revoke its own class when its send then fails.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn("the drop target thread did not register within the bound");
            // ```
            tracing::warn!(
                "the drop target thread did not register within the bound; leaving it to revoke its class"
            );
            // What:     Returns the timeout reason without joining the silent thread.
            // Why:      Joining would wait for the very thread that did not answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error("the drop target thread did not register within the step bound");
            // ```
            return Err(
                "the drop target thread did not register within the step bound".to_string(),
            );
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            // What:     Joins a thread whose report channel closed without a message.
            // Why:      It has already ended or panicked, so the join returns at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // join.join();
            // ```
            let _ = join.join();
            // What:     Returns the disconnected reason.
            // Why:      The caller starts without a registered class object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Error("the drop target thread ended before it reported its class");
            // ```
            return Err("the drop target thread ended before it reported its class".to_string());
        }
    }
}

/// What:
///     `serve_class` runs on the dedicated thread:
///     it initializes COM as an STA,
///     registers the drop target class factory,
///     reports the thread id,
///     pumps messages until `WM_QUIT`,
///     then revokes the class object and uninitializes COM.
///     `ready` reports the thread id or the reason registration failed;
///     `deliver` receives every dropped path list.
/// Why:
///     COM delivers Explorer's `CreateInstance` and `Drop` calls through this apartment's message loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveClass(ready: Sender<Result<number, string>>, deliver: DropDeliver): void
/// ```
fn serve_class(
    ready: mpsc::Sender<Result<u32, String>>,
    deliver: DropDeliver,
) {
    // What:     `initialized` is the COM apartment initialization result.
    // Why:      COM calls for the class object require this thread to have initialized COM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const initialized = coInitializeEx(null, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    // ```
    // SAFETY: this thread initializes COM once and uninitializes it at the end.
    let initialized =
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.ok();
    if let Err(error) = initialized {
        // What:     Reports the COM initialization failure to the starter.
        // Why:      No class object can be registered without COM on this thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ready.send(new Error(`cannot initialize COM for the drop target: ${error.message}`));
        // ```
        let _ = ready.send(Err(format!(
            "cannot initialize COM for the drop target: {error}"
        )));
        // What:     Returns without uninitializing COM.
        // Why:      COM was never initialized on this thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     `factory` is the COM class factory object for the player's class id.
    // Why:      COM calls its `CreateInstance` for every drop request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const factory: IClassFactory = new DropTargetClassFactory(deliver);
    // ```
    let factory: IClassFactory = DropTargetClassFactory::new(deliver).into();
    // What:     `registered` is the registration cookie or the Windows failure.
    // Why:      Without a successful registration COM would launch another process instead of using this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registered = coRegisterClassObject(DROP_TARGET_CLASS_GUID, factory, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE);
    // ```
    // SAFETY: the factory outlives the registration and the class id is a valid GUID.
    let registered = unsafe {
        CoRegisterClassObject(
            &DROP_TARGET_CLASS_GUID,
            &factory,
            CLSCTX_LOCAL_SERVER,
            REGCLS_MULTIPLEUSE,
        )
    };
    // What:     `cookie` is the registration handle or the failure reason.
    // Why:      The cookie is needed to revoke the registration on stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cookie = registered.ok;
    // ```
    let cookie: u32 = match registered {
        Ok(found) => found,
        Err(error) => {
            // What:     Reports the class registration failure to the starter.
            // Why:      The caller can log it and continue without a drop target class.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ready.send(new Error(`cannot register the drop target class: ${error.message}`));
            // ```
            let _ = ready.send(Err(format!(
                "cannot register the drop target class: {error}"
            )));
            // What:     Ends COM on this thread before returning.
            // Why:      The thread initialized COM and now leaves without a registration.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // coUninitialize();
            // ```
            // SAFETY: this thread called CoInitializeEx successfully above.
            unsafe {
                CoUninitialize();
            }
            // What:     Returns from the failed thread.
            // Why:      Nothing is registered to pump messages for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
    };
    // What:     `message` receives each pumped Windows message.
    // Why:      COM uses the apartment's message queue for its calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = {} as MSG;
    // ```
    let mut message: MSG = MSG::default();
    // What:     Creates this thread's message queue before reporting readiness.
    // Why:      A stop message posted right after the report must have a queue to reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // peekMessageW(message, null, 0, 0, PM_NOREMOVE);
    // ```
    // SAFETY: `message` is a valid message buffer for this thread.
    unsafe {
        let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
    }
    // What:     `thread_id` is this apartment thread's Windows id.
    // Why:      The stopping caller posts `WM_QUIT` to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threadId = getCurrentThreadId();
    // ```
    // SAFETY: the call takes no arguments.
    let thread_id: u32 = unsafe { GetCurrentThreadId() };
    // What:     `reported` carries the ready id or a disconnected starter.
    // Why:      A starter that already gave up must still revoke the registration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reported = ready.send(threadId);
    // ```
    tracing::debug!("the drop target class is registered");
    let reported = ready.send(Ok(thread_id));
    if reported.is_err() {
        // What:     Revokes the class object when the starter is gone.
        // Why:      No handle can stop this thread later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // coRevokeClassObject(cookie);
        // ```
        // SAFETY: `cookie` came from the successful registration above.
        unsafe {
            let _ = CoRevokeClassObject(cookie);
        }
        // What:     Uninitializes COM before leaving.
        // Why:      This thread initialized COM above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // coUninitialize();
        // ```
        // SAFETY: this thread called CoInitializeEx successfully above.
        unsafe {
            CoUninitialize();
        }
        // What:     Returns when nobody owns the server handle.
        // Why:      There is no message loop caller to stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     `loop` pumps Windows messages until `WM_QUIT` arrives.
    // Why:      COM dispatches the class factory and drop calls through this loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `received` waits for the next thread or window message.
        // Why:      The loop sleeps until COM or the stop caller posts one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const received = getMessageW(message, null, 0, 0);
        // ```
        // SAFETY: `message` is a valid writable MSG for the call.
        let received: BOOL = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if received.0 <= 0 {
            // What:     Leaves the loop on WM_QUIT or a wait error.
            // Why:      No more messages should be dispatched after the stop request.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // break;
            // ```
            break;
        }
        // What:     Translates and dispatches this message to the apartment's windows or COM.
        // Why:      DispatchMessageW is where COM runs its queued method calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // translateMessage(message); dispatchMessageW(message);
        // ```
        // SAFETY: `message` was filled by GetMessageW above.
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    // What:     Revokes the registered class object.
    // Why:      After this call Windows starts a new `-Embedding` process instead of reaching this server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // coRevokeClassObject(cookie);
    // ```
    // SAFETY: `cookie` came from the successful registration above.
    unsafe {
        let _ = CoRevokeClassObject(cookie);
    }
    // What:     Ends COM on this thread.
    // Why:      This thread leaves and must release its COM apartment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // coUninitialize();
    // ```
    // SAFETY: this thread called CoInitializeEx successfully above.
    unsafe {
        CoUninitialize();
    }
}

/// What:
///     `DropTargetServer::stop` posts `WM_QUIT` to the COM thread and joins it.
///     `self` is consumed so a stopped server cannot be used again.
/// Why:
///     The player calls this as part of giving up its name at quit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stop(): void
/// ```
impl DropTargetServer {
    /// What:
    ///     `stop_inner` posts the quit message once and joins the thread.
    /// Why:
    ///     Both an explicit stop and a dropped handle must leave the class object unregistered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private stopInner(): void { ... }
    /// ```
    fn stop_inner(&mut self) {
        // What:     `join` takes the join handle out so a second call does nothing.
        // Why:      Drop runs after an explicit stop consumes the handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const join = this.join; this.join = null;
        // ```
        let Some(join) = self.join.take() else {
            // What:     Returns when the thread was already stopped.
            // Why:      The stop work happens once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        };
        // What:     Counts every stopped server while tests run.
        // Why:      The late-registration test proves a server that registers after release is stopped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stoppedServers += 1;
        // ```
        #[cfg(test)]
        STOPPED_SERVER_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        // What:     Posts `WM_QUIT` to the COM thread.
        // Why:      `GetMessageW` then returns zero and the thread revokes its registration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // postThreadMessageW(this.threadId, WM_QUIT, 0, 0);
        // ```
        // SAFETY: the thread id belongs to this live server thread.
        let posted = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Err(error) = posted {
            // What:     Logs that the quit message did not reach the COM thread.
            // Why:      The join below still reports whether the thread ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`could not ask the drop target thread to stop: ${error.message}`);
            // ```
            tracing::warn!(%error, "could not ask the drop target thread to stop");
        }
        // What:     `finished` is the thread's join result.
        // Why:      The registration is revoked before this returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = join.join();
        // ```
        let finished = join.join();
        if finished.is_err() {
            // What:     Logs a COM thread that panicked while stopping.
            // Why:      The fault stays visible even though the process is ending the server.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn('the drop target thread panicked while stopping');
            // ```
            tracing::warn!("the drop target thread panicked while stopping");
        }
    }

    /// What:
    ///     `stop` stops the COM thread and consumes the handle.
    /// Why:
    ///     The holder and the -Embedding start call it when they give up or replace the server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stop(): void { this.stopInner(); }
    /// ```
    pub(crate) fn stop(mut self) {
        // What:     Runs the one stop path.
        // Why:      Posting and joining happen once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stopInner();
        // ```
        self.stop_inner();
    }
}

/// What:
///     `DropTargetServer`'s drop stops the COM thread when a caller forgets to.
/// Why:
///     The class id must not stay registered after the handle that owns it is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // finalizer calling stop()
/// ```
impl Drop for DropTargetServer {
    /// What:
    ///     `drop` calls `stop_inner`.
    /// Why:
    ///     The server thread is joined before its handle disappears.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finalize() { this.stopInner(); }
    /// ```
    fn drop(&mut self) {
        // What:     Runs the one stop path.
        // Why:      An explicit stop already took the join handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stopInner();
        // ```
        self.stop_inner();
    }
}

/// What:
///     `STOPPED_SERVER_COUNT` counts how many drop target servers `stop` stopped in test builds.
/// Why:
///     Tests can prove a late-registering server was stopped without inspecting COM tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stoppedServerCount = 0;
/// ```
#[cfg(test)]
pub(crate) static STOPPED_SERVER_COUNT: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// What:
///     `DropTargetServer::for_test` builds a handle around a given thread handle for tests.
///     `join` is the thread the stop path joins.
/// Why:
///     The late-registration test needs a server whose stop is observable without COM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forTest(join: JoinHandle): DropTargetServer { return new DropTargetServer(0, join); }
/// ```
#[cfg(test)]
impl DropTargetServer {
    /// What:
    ///     `for_test` builds a drop target server handle around `join`.
    /// Why:
    ///     Its stop increments `STOPPED_SERVER_COUNT` and joins the given thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static forTest(join: JoinHandle): DropTargetServer
    /// ```
    pub(crate) fn for_test(join: JoinHandle<()>) -> DropTargetServer {
        // What:     Returns the handle with thread id zero and the given join handle.
        // Why:      Posting a quit message fails harmlessly and the join returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DropTargetServer(0, join);
        // ```
        return DropTargetServer {
            thread_id: 0,
            join: Some(join),
        };
    }
}

/// Tests of the drop target server's bounded readiness wait.
/// Role of this sidecar:
/// a thread that never answers does not hold the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './drop_target_server_tests';
/// ```
#[cfg(test)]
#[path = "drop_target_server_tests.rs"]
mod tests;
