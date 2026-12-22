//! The wfwc Windows Service.
//!
//! What:
//!     This crate's binary is `wfwc-svc.exe`,
//!     the LocalSystem service that reconciles folder firewall rules and serves the CLI's named pipe.
//!     Its entry point either registers with the Windows Service Control Manager or runs a console copy of the same loop.
//! Why:
//!     The service must keep running after the installer exits,
//!     and `--console` gives a way to watch the same code without installing it.
//!
//! Two ways to run:
//!
//! * under the SCM,
//!   which is how it is installed (`wfwc service install`);
//! * with `--console`,
//!   which runs the same supervisor loop in a terminal with logging to stdout.
//!   Debugging a service purely through a log file is needlessly painful,
//!   and this costs one branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // if (process.argv.includes("--console")) runConsole(); else startServiceDispatcher();
//! ```

/// The Event Log wrapper module.
/// What:
///     `eventlog` is this crate's small Event Log writer,
///     exposing `info`,
/// `error` and `warn` plus the event IDs.
/// Why:
///     Splitting the unsafe Event Log calls into a module keeps the service logic able to report lifecycle and failure events
///     without repeating the Win32 sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as eventlog from './eventlog.ts';
/// ```
mod eventlog;

/// The logging setup module.
/// What:
///     `logging` configures the `tracing` subscriber and returns the `LogGuard` that keeps file logging alive.
/// Why:
///     The service has two sinks but one logging setup,
///     and the guard must be held by both entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as logging from './logging.ts';
/// ```
mod logging;

/// The named-pipe server module.
/// What:
///     `pipe` owns the LocalSystem-only named-pipe thread and dispatches CLI requests without touching COM.
/// Why:
///     The CLI needs a status and sync channel that reaches the service safely from another process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipe from './pipe.ts';
/// ```
mod pipe;

/// The supervisor loop module.
/// What:
///     `runtime` owns the single COM thread,
/// the periodic sweep,
/// the filesystem watcher and the stop channel.
/// Why:
///     All firewall operations must stay on one apartment thread,
///     and this module is that thread's coordinator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime from './runtime.ts';
/// ```
mod runtime;

/// The filesystem watcher module.
/// What:
///     `watcher` arms recursive OS watches and debounces changes into one wake-up.
/// Why:
///     Live events shorten the delay between an executable appearing and its rule existing,
///     while the periodic sweep still guarantees correctness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as watcher from './watcher.ts';
/// ```
mod watcher;

/// Import the Windows UTF-16 string type used for the service name.
/// What:
///     `std::ffi::OsString` is an owned platform-native string,
///     used because Windows command-line arguments are UTF-16 and need not be valid UTF-8.
///     Its sibling `String` requires valid UTF-8,
///     while `OsStr` is the borrowed view.
/// Why:
///     The service entry point receives its arguments as `Vec<OsString>`,
///     fixed by the `windows-service` dispatcher signature even though this service ignores them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv is already string[]; Windows native arguments map to OsString here.
/// ```
use std::ffi::OsString;

/// Import the mutex that guards the console stop sender.
/// What:
///     `std::sync::Mutex` is a lock that gives exclusive access to a value across threads.
///     Its siblings are `RwLock` for many readers and atomics for lock-free scalars.
/// Why:
///     The OS console callback is a bare function with no captured state,
///     so the `Sender` must live in a `static` and be reached through a `Mutex`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No static mutable global in Node; a module-level variable serves one thread.
/// ```
use std::sync::Mutex;

/// Import the cross-thread channel sender and constructor.
/// What:
///     `std::sync::mpsc` is Rust's multi-producer single-consumer channel module.
///     `Sender<T>` is the cloning sender end and `channel()` creates the connected pair.
///     Their sibling `Receiver<T>` is the single consuming end.
/// Why:
///     The SCM handler runs on another thread and can only signal by sending a `Wake` value,
///     so the channel carries stop and filesystem wake-ups to the supervisor thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { port1, port2 } = new MessageChannel(); // one cloneable sender side, one receiver side
/// ```
use std::sync::mpsc::{
    Sender,
    channel,
};

/// Import the duration type used for service wait hints.
/// What:
///     `std::time::Duration` is a non-negative span of time held as seconds and nanoseconds.
///     Its siblings are `Instant` for a moment on the monotonic clock and `SystemTime` for wall-clock time.
/// Why:
///     The SCM's `ServiceStatus.wait_hint` takes a `Duration`,
///     so the thirty-second wait before Running must be built as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout(fn, 30000) uses milliseconds; there is no separate Duration type.
/// ```
use std::time::Duration;

/// Import the two tracing macros the entry points use.
/// What:
///     `tracing` is Rust's structured logging facade.
///     `error!` writes an error-level event and `info!` writes an informational event.
///     Their siblings `warn!` and `debug!` exist in the same macro family.
/// Why:
///     Both entry points report their lifecycle through the subscriber `logging::init` installed,
///     and the macros defer formatting until a subscriber is interested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.error(...) and console.info(...)
/// ```
use tracing::{
    error,
    info,
};

/// Import the Windows service status and control types.
/// What:
///     `windows_service::service` is the safe Rust model of Windows service status.
///     `ServiceControl` enumerates SCM control requests,
///     `ServiceControlAccept` is the bit set of accepted controls,
///     `ServiceExitCode` is the Win32 or service exit code,
///     `ServiceState` enumerates Running,
/// StartPending and Stopped,
///     `ServiceStatus` is the struct reported to the SCM,
///     and `ServiceType` names the service kind.
/// Why:
///     `run_service` must build `ServiceStatus` values and match `ServiceControl` values to answer the SCM correctly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { ServiceStatus, ServiceControl } from 'node-windows';
/// ```
use windows_service::service::{
    ServiceControl,
    ServiceControlAccept,
    ServiceExitCode,
    ServiceState,
    ServiceStatus,
    ServiceType,
};

/// Import the control handler registrar and its result enum.
/// What:
///     `windows_service::service_control_handler` is the module that registers the SCM callback.
///     `register` installs the handler and returns a status handle,
///     while `ServiceControlHandlerResult` is the enum the handler returns to the SCM.
///     The sibling `self` imports the module itself for the `register` call.
/// Why:
///     The registration must happen once before reporting StartPending,
///     and the callback must return the exact Win32 result variant for each control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { registerControlHandler } from 'node-windows';
/// ```
use windows_service::service_control_handler::{
    self,
    ServiceControlHandlerResult,
};

/// Import the service macro and dispatcher entry point.
/// What:
///     `define_windows_service!` generates the fixed-signature `extern "system"` entry point the SCM calls.
///     Its sibling `service_dispatcher` provides `start`,
/// which hands the current thread to the SCM.
/// Why:
///     The OS fixes the entry-point signature,
///     so the macro supplies the wrapper and `start` runs the dispatcher loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent; a native service entry point is an ABI-level callback.
/// ```
use windows_service::{
    define_windows_service,
    service_dispatcher,
};

/// Import this crate's wake-up enum from the runtime module.
/// What:
///     `runtime::Wake` is the enum sent over the channel to tell the supervisor loop to stop or sweep again.
///     The import is from the same binary crate,
///     so its TypeScript equivalent is the sibling module's exported type.
/// Why:
///     The control handler,
/// the pipe server and the filesystem watcher all send the same enum,
///     so naming it once keeps their channel types identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Wake } from './runtime.ts';
/// ```
use runtime::Wake;

/// What:
///     `SERVICE_NAME` is the service's Win32 name,
///     a borrowed `&str` literal `"wfwc"`.
///     Its sibling `String` is an owned growable text buffer,
///     while `&str` is a read-only slice compiled into the binary.
/// Why:
///     Must match the name used by `wfwc service install`.
///     Both the SCM registration and the dispatcher lookup use this one constant,
///     so the installed service and the running binary cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_NAME = "wfwc";
/// ```
pub const SERVICE_NAME: &str = "wfwc";

/// What:
///     `SERVICE_TYPE` is the `ServiceType` value `OWN_PROCESS`,
///     meaning the service runs in its own process rather than sharing a host.
///     The sibling variants include `WIN32_SHARE_PROCESS` and kernel drivers,
///     while `OWN_PROCESS` is the choice for a standalone executable such as `wfwc-svc.exe`.
/// Why:
///     Services that run in their own process report `OWN_PROCESS`.
///     Reporting the wrong type makes the SCM's accounting wrong in ways that surface much later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_TYPE = ServiceType.OWN_PROCESS;
/// ```
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

/// What:
///     `main` is the process entry point.
///     It returns `Result<(), Box<dyn std::error::Error>>`:
///     `Result` is Rust's success-or-failure type (its sibling `Option` has no error payload),
///     `Box` is an owning heap pointer (its siblings `Rc` and `Arc` are shared ownership),
///     and `dyn Error` is any error value whose concrete type is erased at runtime.
///     `Box<dyn Error>` is used because the two paths may surface different error types.
/// Why:
///     Returning a `Result` lets Rust print an unexpected startup failure and exit non-zero,
///     while the normal console path returns success after `runtime::run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   if (process.argv.includes("--console")) { ... return; }
///   serviceDispatcher.start("wfwc");
/// }
/// ```
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // What:     `std::env::args()` iterates the process arguments as owned `String`s.
    //           `.any(|a| return a == "--console")` consumes the iterator with the closure `|a|`,
    //           returning `true` as soon as one argument equals the flag.
    // Why:      `--console` switches from the SCM path to the terminal path,
    //           and `any` stops at the first match without collecting the argument list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.argv.some((arg) => arg === "--console")) { ... }
    // ```
    if std::env::args().any(|a| return a == "--console") {
        // What:     `let _guard` binds the returned `LogGuard` while discarding its value's name uses.
        // Why:      Holding the guard in a local keeps file and console logging alive until `main` returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = init(true);
        // ```
        let _guard = logging::init(true);
        // Log that this is the terminal path and how to stop it.
        info!("running in console mode (not under the SCM); Ctrl+C to stop");

        // What:     `channel()` creates a connected `Sender`/`Receiver` pair and destructuring binds both ends.
        // Why:      The runtime loop waits on the receiver while the Ctrl+C handler and watcher send on cloned senders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { port1: tx, port2: rx } = new MessageChannel();
        // ```
        let (tx, rx) = channel();
        // What:     `tx.clone()` duplicates the sender handle rather than moving the original.
        // Why:      The console handler needs its own sender,
        //           while the runtime also needs the original sender to hand clones to its watcher.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // installCtrlC(tx);
        // ```
        install_ctrlc(tx.clone());
        // The sender is passed through so the runtime can hand clones to the
        // filesystem watcher it creates and re-creates as the watch list changes.
        // What:     `runtime::run(rx, tx, || info!("ready"))` starts the loop with a zero-argument closure.
        //           The closure `|| ...` is the ready callback called once the first sweep finishes.
        // Why:      The callback reports readiness in console mode after the initial sweep,
        //           and the closure has no captured state to print anything else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // run(rx, tx, () => console.info("ready"));
        // ```
        runtime::run(rx, tx, || info!("ready"));
        // What:     `Ok(())` constructs the success variant of `Result` carrying the unit value `()`.
        // Why:      Console mode finished cleanly, so `main` returns success to the OS.
        // Gotcha:   `()` is Rust's unit value, the one value of the empty tuple type, like `void`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    // Hands this thread to the SCM, which calls `service_main` on a thread of its
    // choosing. Returns only once the service has stopped.
    // What:     The `?` after `service_dispatcher::start(...)` unwraps the `Result`;
    //           on `Ok` it yields the value, and on `Err` it early-returns the error to `main`.
    // Why:      Dispatcher startup can fail,
    //           and a failed start should reach the process entry point instead of being ignored.
    // Gotcha:   `?` only casts the error through `From` into `Box<dyn Error>` because that conversion exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { serviceDispatcher.start(SERVICE_NAME); } catch (error) { throw error; }
    // ```
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)?;
    // What:     `Ok(())` returns the success variant again after the service has stopped.
    // Why:      The dispatcher returned normally, so the process exits with success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

// What:     `define_windows_service!(ffi_service_main, service_main)` is a macro invocation.
//           The macro writes the `extern "system"` entry point the SCM expects and forwards to `service_main`.
//           `extern "system"` selects the Windows calling convention for the generated function.
// Why:      The generated wrapper has the fixed ABI signature the OS calls,
//           and `service_main` keeps the ordinary Rust signature.
//
// In TS you'd write (pseudocode):
// ```ts
// // No equivalent: the OS calls a C-ABI function pointer supplied at registration time.
// ```
// Generates the `extern "system"` entry point the SCM expects and forwards to
// `service_main`. Written as a macro because the signature is fixed by the OS.
define_windows_service!(ffi_service_main, service_main);

/// What:
///     `service_main` is the function the SCM entry point calls with the service arguments.
///     It takes `_args: Vec<OsString>`,
///     an owned growable list of platform-native strings;
///     `_args` is underscore-prefixed to say the value is unused.
///     The siblings of `Vec` are the borrowed slice `&[OsString]` and fixed array `[OsString; N]`.
/// Why:
///     The dispatcher owns the argument list and the signature is fixed by the service macro,
///     so this function accepts the owned vector and ignores every element because `wfwc-svc` reads its config from disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceMain(args: string[]): void {
///   // args are unused.
/// }
/// ```
fn service_main(_args: Vec<OsString>) {
    // Initialize file logging under the SCM and keep the guard alive for this function's scope.
    let _guard = logging::init(false);

    // What:     `if let Err(e) = run_service()` runs the service body and binds the error variant `Err(e)`.
    //           `if let` is a one-arm `match` that runs its block only on the failing pattern.
    // Why:      The SCM has no text channel,
    //           so a startup or run failure must be caught here and written to the log instead of panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { runService(); } catch (e) { console.error(`service failed: ${e}`); }
    // ```
    if let Err(e) = run_service() {
        // The SCM gives no channel for a message, only a code, so the log file is
        // the only place this can be explained.
        // What:     `error!` logs the bound error value at error level.
        // Why:      The only remaining observer is the file log,
        //           because the SCM records only an opaque exit code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error("service failed:", e);
        // ```
        error!("service failed: {e}");
    }
}

/// What:
///     `run_service` registers the control handler,
///     reports StartPending then Running,
///     runs the supervisor loop and reports Stopped.
///     It returns `windows_service::Result<()>`,
///     which is the crate's alias for `Result<T, windows_service::Error>`;
///     its siblings `wfwc_core::Result` and `std::io::Result` are aliases over other error types,
///     while this one carries SCM status errors that the runtime must propagate.
/// Why:
///     Every SCM call in this sequence can fail,
///     and the `?` operator stops and reports the first failure rather than leaving the service in a false state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runService(): void {
///   // register handler, report pending, run, report running, report stopped.
/// }
/// ```
fn run_service() -> windows_service::Result<()> {
    // Create the wake-up channel shared by the pipe thread, the control handler and the runtime loop.
    let (tx, rx) = channel();
    // What:     `let handler_tx: Sender<Wake>` is an explicitly typed binding.
    //           The type `Sender<Wake>` is the cloned channel sender, and `<Wake>` is the element type.
    //           `tx.clone()` makes an independent sender handle rather than moving `tx`.
    // Why:      The status handler closure must own a sender and `runtime::run` also needs `tx`,
    //           so cloning keeps both sides alive after the handler is registered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handlerTx: Sender<Wake> = tx;
    // ```
    let handler_tx: Sender<Wake> = tx.clone();

    // The control handler runs on an SCM thread, NOT the worker thread. It must
    // return promptly and must not touch COM — all it does is signal.
    // What:     `service_control_handler::register` installs a `move |control|` callback closure.
    //           `move` transfers ownership of `handler_tx` into the closure,
    //           `|control|` is the parameter pattern for the incoming control enum,
    //           and the trailing `?` propagates a registration failure.
    // Why:      The SCM calls the handler on its own thread,
    //           and the closure must outlive `run_service`'s stack frame,
    //           so it takes ownership of its sender and shares nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statusHandle = registerServiceControlHandler(SERVICE_NAME, (control) => { ... });
    // ```
    let status_handle = service_control_handler::register(SERVICE_NAME, move |control| {
        // What:     `match control` is Rust's exhaustive pattern match on the `ServiceControl` enum.
        //           It reads the enum variant and runs the matching arm; a `_` arm covers every other variant.
        // Why:      The SCM sends different control codes,
        //           and each one needs an exact reply so a stop request becomes a `Wake::Stop` while unknown codes stay unimplemented.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (control) { ... }
        // ```
        match control {
            // Required of every service, even as a no-op. Omitting it makes the
            // SCM consider the service unresponsive.
            // What:     `ServiceControlHandlerResult::NoError` is the success enum variant for the interrogate arm.
            // Why:      Interrogate only checks liveness,
            //           so answering `NoError` is the whole required response.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case ServiceControl.Interrogate: return ServiceControlHandlerResult.NoError;
            // ```
            ServiceControl::Interrogate => return ServiceControlHandlerResult::NoError,

            // Preshutdown as well as Shutdown: preshutdown grants a longer
            // window during OS shutdown, which matters because a sweep in
            // progress may be midway through applying a plan.
            // What:     The `|` patterns match any of the three stop-related control variants in one arm.
            //           `let _ = handler_tx.send(Wake::Stop);` sends the stop enum value and discards the `Result`.
            //           `return ServiceControlHandlerResult::NoError;` replies success to the SCM.
            // Why:      All three controls mean "begin shutting down the service",
            //           and the handler only signals because the COM work belongs to the runtime thread.
            // Gotcha:   `let _ =` discards a send failure when the runtime has already exited,
            //           which is harmless because there is then nothing left to stop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case Stop: case Shutdown: case Preshutdown:
            //   handlerTx.postMessage({ kind: "stop" });
            //   return ServiceControlHandlerResult.NoError;
            // ```
            ServiceControl::Stop | ServiceControl::Shutdown | ServiceControl::Preshutdown => {
                let _ = handler_tx.send(Wake::Stop);
                return ServiceControlHandlerResult::NoError;
            }

            // What:     `_` matches every other control code and returns the unimplemented result variant.
            // Why:      Unsupported controls such as pause or continue must be reported as unimplemented rather than silently accepted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: return ServiceControlHandlerResult.NotImplemented;
            // ```
            _ => return ServiceControlHandlerResult::NotImplemented,
        }
    })?;

    // StartPending with a checkpoint, because the first sweep happens before we
    // report Running and can take a while on a large watch set — the SCM's
    // default timeout would otherwise kill a service that is working correctly.
    // What:     `let mut checkpoint = 0` declares a mutable binding.
    //           Its sibling `let checkpoint = 0` would be immutable,
    //           while `mut` allows the checkpoint counter to change on each StartPending report.
    // Why:      The SCM requires a fresh checkpoint number each time a waiting report is sent,
    //           so the counter must be writable across calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let checkpoint = 0;
    // ```
    let mut checkpoint = 0;
    // What:     `let report_pending = |step: &mut u32| -> windows_service::Result<()> { ... }` is a closure.
    //           `&mut u32` is a mutable borrow of the counter: the caller keeps ownership, the closure edits it in place.
    //           `-> windows_service::Result<()>` declares the closure's return type as the SCM result alias.
    // Why:      Every StartPending status shares the same body,
    //           and borrowing the counter lets the helper increment the caller's one value rather than own it.
    // Gotcha:   `&mut` is an exclusive borrow; only one caller can hold it at a time,
    //           and it cannot coexist with a shared `&` borrow of the same value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reportPending = (step: { value: number }): void => { ... };
    // ```
    let report_pending = |step: &mut u32| -> windows_service::Result<()> {
        // What:     `*step += 1` dereferences the mutable borrow to update the caller's counter.
        //           `*` reaches through the pointer-like reference to the value it points to.
        // Why:      The SCM expects a strictly increasing checkpoint on repeated StartPending reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // step.value += 1;
        // ```
        *step += 1;
        // Report the new StartPending state and let `?` propagate any SCM error.
        return status_handle.set_service_status(ServiceStatus {
            service_type: SERVICE_TYPE,
            current_state: ServiceState::StartPending,
            controls_accepted: ServiceControlAccept::empty(),
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: *step,
            wait_hint: Duration::from_secs(30),
            process_id: None,
        });
    };
    // What:     `report_pending(&mut checkpoint)?` lends the counter mutably to the closure and propagates its error.
    // Why:      The initial StartPending report tells the SCM the service is alive before the first sweep begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reportPending(checkpoint);
    // ```
    report_pending(&mut checkpoint)?;

    // Build the Running status with the accepted stop controls.
    let running = ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP
            | ServiceControlAccept::SHUTDOWN
            | ServiceControlAccept::PRESHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        // The SCM requires checkpoint and wait_hint to be zero in a non-pending
        // state; a stale value here makes the service look permanently starting.
        checkpoint: 0,
        wait_hint: Duration::default(),
        // What:     `process_id: None` uses `Option`'s absent variant, not a zero process id.
        // Why:      Windows fills in the process id itself,
        //           so the service leaves the optional field empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // processId: undefined,
        // ```
        process_id: None,
    };

    // What:     `let ready_handle = status_handle;` moves the status handle into a local for the closure.
    // Why:      The ready callback needs to report Running after the first sweep,
    //           and the final Stopped report still uses `status_handle` below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readyHandle = statusHandle;
    // ```
    let ready_handle = status_handle;
    // What:     `runtime::run(rx, tx, move || { ... })` starts the loop with a `move` closure.
    //           Inside, `let _ = ready_handle.set_service_status(running.clone());` clones the status value and discards the result.
    // Why:      `running` must be cloned because `set_service_status` consumes its value,
    //           and the ready callback runs once after the first sweep to tell the SCM the service is actually Running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // run(rx, tx, () => readyHandle.setServiceStatus({ ...running }));
    // ```
    runtime::run(rx, tx, move || {
        let _ = ready_handle.set_service_status(running.clone());
    });

    // What:     This final `set_service_status` reports the Stopped state and propagates any error with `?`.
    //           `ServiceControlAccept::empty()` is the empty bit set of accepted controls.
    // Why:      Once the loop exits the service must release the SCM's Running state,
    //           and a failure to report Stopped is the last SCM error the function can surface.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // statusHandle.setServiceStatus({ currentState: Stopped, ... });
    // ```
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        // Leave the optional process id empty for the same reason as the Running report.
        process_id: None,
    })?;

    // What:     `Ok(())` returns the success variant from `run_service`.
    // Why:      The SCM accepted the Stopped report, so the service finished its shutdown cleanly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `STOP_TX` is the process-wide storage for the console mode stop sender.
///     Its type `Mutex<Option<Sender<Wake>>>` nests three concepts:
///     `Mutex` gives exclusive access across threads,
///     `Option` can hold either nothing or one sender,
///     and `Sender<Wake>` is the channel's cloning send end.
///     `Mutex::new(None)` constructs the lock with the empty optional value.
/// Why:
///     Where the console handler sends its stop signal.
///
///     A `static` rather than a captured closure because the OS calls the handler
///     through a bare `extern "system"` function pointer,
///     which can carry no context.
///     `Sender` is `Send` but not `Sync`,
///     so the `Mutex` is what makes it legal to reach from the handler thread — not defensive locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stopTx: Sender<Wake> | undefined;
/// ```
static STOP_TX: Mutex<Option<Sender<Wake>>> = Mutex::new(None);

/// What:
///     `install_ctrlc` stores the console stop sender and registers the OS Ctrl+C handler.
///     It takes `tx: Sender<Wake>` by value because the static must own the sender after this call.
/// Why:
///     Route Ctrl+C in `--console` mode to the same stop path the SCM uses,
///     so console mode exercises the real shutdown sequence rather than a shortcut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installCtrlC(tx: Sender<Wake>): void {
///   stopTx = tx;
///   process.on("SIGINT", consoleHandler);
/// }
/// ```
fn install_ctrlc(tx: Sender<Wake>) {
    // What:     `if let Ok(mut slot) = STOP_TX.lock()` acquires the mutex and binds the guard if not poisoned.
    // Why:      The static lock can only fail if another holder panicked,
    //           and in that case there is no console handler state worth installing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slot = stopTx;
    // if (slot !== undefined) { ... }
    // ```
    if let Ok(mut slot) = STOP_TX.lock() {
        // What:     `*slot = Some(tx)` writes through the mutex guard's dereference and wraps the sender in `Some`.
        //           `Some(tx)` is the present variant of `Option`, since this sender is now installed.
        // Why:      The OS callback will read this slot later on its own thread,
        //           so it must hold the one owned sender created for console mode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stopTx = tx;
        // ```
        *slot = Some(tx);
    }
    // SAFETY: `console_handler` is a valid function pointer of the required
    // signature with 'static lifetime. TRUE adds it to the handler list.
    // What:     The `unsafe` block calls `SetConsoleCtrlHandler(Some(console_handler), 1)`.
    //           `Some(console_handler)` uses `Option`'s present variant to pass the function pointer,
    //           and `1` is the Win32 TRUE value that adds the handler.
    // Why:      The extern declaration is FFI, so the call must be marked `unsafe`;
    //           the handler stays registered until process exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.on("SIGINT", consoleHandler);
    // ```
    unsafe {
        SetConsoleCtrlHandler(Some(console_handler), 1);
    }
}

/// What:
///     `console_handler` is the `extern "system"` callback Windows calls when the console closes or Ctrl+C arrives.
///     `extern "system"` is the Windows ABI,
///     `u32` is the unsigned control code argument
///     (its siblings `u64`,
///     `usize` and `i32` are wider or signed),
///     and `i32` is the Win32 BOOL return value (its siblings are `bool` and `u32`).
///     The body locks `STOP_TX`,
///     reads the optional sender and sends `Wake::Stop`.
/// Why:
///     Console mode needs Ctrl+C to follow the same stop path as an SCM stop request,
///     and returning `1` suppresses the OS's immediate terminate-the-process default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function consoleHandler(ctrlType: number): number {
///   if (stopTx !== undefined) stopTx.postMessage({ kind: "stop" });
///   return 1;
/// }
/// ```
unsafe extern "system" fn console_handler(_ctrl_type: u32) -> i32 {
    // What:     This `if let` chains two patterns with `&&`.
    //           `STOP_TX.lock()` returns a guard, matched by `Ok(slot)`;
    //           `slot.as_ref()` borrows the `Option`'s contents as a reference, matched by `Some(tx)`.
    // Why:      The handler runs on an arbitrary OS thread,
    //           so it must tolerate a poisoned lock or an uninstalled sender and simply do nothing.
    // Gotcha:   `.as_ref()` does not clone the sender; `tx` is a borrowed `&Sender`, valid only while `slot` is held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stopTx !== undefined) { stopTx.postMessage({ kind: "stop" }); }
    // ```
    if let Ok(slot) = STOP_TX.lock()
        && let Some(tx) = slot.as_ref()
    {
        // Send the stop wake-up and ignore a send error when the runtime is already gone.
        let _ = tx.send(Wake::Stop);
    }
    // TRUE: handled, so the default "terminate the process now" behaviour is
    // suppressed and the loop gets to shut down cleanly.
    // What:     Returning the integer `1` is the Win32 TRUE answer to the console control.
    // Why:      A handled control suppresses the OS default of killing the process immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 1;
    // ```
    return 1;
}

// `SetConsoleCtrlHandler`, declared directly rather than pulling `windows-sys`
// into this binary for one call. Note the second parameter: TRUE adds the
// handler, FALSE removes it — a one-argument declaration would corrupt the stack.
// What:     This `unsafe extern "system"` block declares a raw FFI function from the Windows kernel libraries.
//           `SetConsoleCtrlHandler` registers or removes a callback for console control events.
// Why:      Declaring the one call directly avoids adding a second Win32 bindings crate to this binary.
//
// In TS you'd write (pseudocode):
// ```ts
// // No direct declaration; Node exposes process.on("SIGINT", ...) instead.
// ```
unsafe extern "system" {
    /// What:
    ///     `SetConsoleCtrlHandler` is the raw Win32 function that adds or removes a console control callback.
    ///     Its first parameter is `Option<unsafe extern "system" fn(u32) -> i32>`:
    ///     `Option` lets Win32 accept a null function pointer,
    ///     and the function pointer type carries the system ABI.
    ///     Its second parameter `add: i32` is TRUE to add and FALSE to remove the handler.
    /// Why:
    ///     `install_ctrlc` needs this one call to route Ctrl+C into the service's stop channel,
    ///     and the signature must keep both parameters so the Win32 calling convention does not corrupt the stack.
    /// Gotcha:
    ///     A declaration with one parameter would make the second argument unread by the function and corrupt the stack.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// declare function SetConsoleCtrlHandler(handler: ((code: number) => number) | undefined, add: number): number;
    /// ```
    fn SetConsoleCtrlHandler(
        handler: Option<unsafe extern "system" fn(u32) -> i32>,
        add: i32,
    ) -> i32;
}
