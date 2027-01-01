//! Time-bounded session-bus steps for the synchronous start of a program.
//!
//! zbus 6 has no blocking API.
//! A synchronous thread drives the async API with `zbus::block_on`,
//! which runs zbus's own zruntime on the calling thread until the future is done,
//! and a helper thread keeps a live connection answering between calls.
//! Nothing here waits without a bound:
//! every connect and every call races the zruntime timer of the calling thread,
//! and every connection also carries `method_timeout`,
//! so a call ends in `ErrorKind::TimedOut` at the same bound.

/// Imports the future trait that a bounded step drives to completion.
/// What:
///     `Future` is a value that is awaited and later resolves to a value or an error.
/// Why:
///     Every bounded step wraps one async bus operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Future<T> = Promise<T>;
/// ```
use std::future::Future;
/// Imports the I/O error type and its kind that report a step that ran out of time.
/// What:
///     `IoError` is the standard library's operating-system error;
///     `ErrorKind` is its coarse category.
/// Why:
///     A timed-out step is reported as an I/O error of kind `TimedOut`,
///     as zbus reports its own timeouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a thrown Error with a code property.
/// ```
use std::io::{
    Error as IoError,
    ErrorKind,
};
/// Imports the length of time that bounds each step.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The caller names the bound of every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Imports the connection type that the bounded connect returns and the bounded call borrows.
/// What:
///     `Connection` is one open link to the session bus,
///     shared by its clones and driven by zbus's own runtime.
/// Why:
///     The crate builds one connection,
/// serves on it,
/// calls on it and releases on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection } from 'dbus';
/// ```
use zbus::Connection;
/// Imports the connection builder that opens a bus connection.
/// What:
///     `Builder` collects the address,
///     the served objects and the method timeout,
///     then builds the connection.
/// Why:
///     `connect` sets the method timeout on the builder it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connection } from 'dbus';
/// ```
use zbus::connection::Builder;
/// Imports the shared runtime on which the synchronous threads drive the async calls.
/// What:
///     `SharedRuntime` is zruntime's per-thread runtime and its timer.
/// Why:
///     `SharedRuntime::timeout` is the timer that ends a stalled step at the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SharedRuntime } from 'zruntime';
/// ```
use zruntime::SharedRuntime;

/// What:
///     `within` awaits `work` and ends it with a `TimedOut` error after `bound`.
///     `T` is whatever the step answers.
/// Why:
///     The future is dropped at the deadline,
///     so a stalled step leaves no thread behind.
///     It must run inside `zbus::block_on`,
///     because the timer belongs to the runtime that call drives.
///
/// # Errors
/// The step's own error,
/// or `zbus::Error::InputOutput` of kind `TimedOut` after `bound`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function within<T>(bound: number, work: Promise<T>): Promise<T> { ... }
/// ```
pub(crate) async fn within<T>(
    bound: Duration,
    work: impl Future<Output = zbus::Result<T>>,
) -> zbus::Result<T> {
    // What:     `SharedRuntime::current()?` gets the runtime the `block_on` drives;
    //           the `?` returns an I/O error when the operating system gives none.
    // Why:      Its timer is driven by the same call that drives the connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = await SharedRuntime.current();
    // ```
    let runtime: SharedRuntime = SharedRuntime::current()?;
    // What:     `runtime.timeout(bound, work).await` resolves to `Ok(outcome)` when the step
    //           finishes within `bound`, or `Err(timedOut)` when the timer fires first.
    // Why:      This is the race that ends a stalled step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raced = await raceWithTimeout(bound, work);
    // ```
    let raced = runtime.timeout(bound, work).await;
    // What:     `match` picks the finished step or the timeout,
    //           wrapping the timeout in the I/O error kind zbus uses for its own.
    // Why:      Callers check one error shape for every timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (raced.ok) return raced.value;
    // throw new IoError('TimedOut', `the D-Bus step did not finish within ${bound}`);
    // ```
    return match raced {
        Ok(outcome) => outcome,
        Err(timed_out) => Err(zbus::Error::from(IoError::new(
            ErrorKind::TimedOut,
            format!("the D-Bus step did not finish within {bound:?}: {timed_out}"),
        ))),
    };
}

/// What:
///     `step` runs `work` to completion on the calling thread,
///     ending it with a `TimedOut` error after `bound`.
/// Why:
///     The start is a synchronous thread;
///     `zbus::block_on` returns only when its future does.
///
/// # Errors
/// As `within`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function step<T>(bound: number, work: Promise<T>): T { ... }
/// ```
pub(crate) fn step<T>(
    bound: Duration,
    work: impl Future<Output = zbus::Result<T>>,
) -> zbus::Result<T> {
    // What:     `zbus::block_on` drives the runtime on this thread until the bounded future resolves.
    // Why:      A synchronous caller gets the value or the error without an async runtime of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return blockOn(within(bound, work));
    // ```
    return zbus::block_on(within(bound, work));
}

/// What:
///     `connect` builds the connection `builder` describes,
///     with `bound` as both its method-call bound and the bound on the connect itself.
/// Why:
///     A connection built without `method_timeout` waits for a reply with no limit;
///     built inside `block_on`,
///     it is served by the calling thread during a call and by zbus's helper thread between calls.
///
/// # Errors
/// As `within`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connect(builder: Builder, bound: number): Connection { ... }
/// ```
pub(crate) fn connect(
    builder: Builder<'_>,
    bound: Duration,
) -> zbus::Result<Connection> {
    // What:     `builder.method_timeout(bound).build()` is the async connect with the reply bound set.
    // Why:      A later call on this connection that waits for a reply times out at the same bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return blockOn(within(bound, builder.withMethodTimeout(bound).build()));
    // ```
    return zbus::block_on(within(bound, builder.method_timeout(bound).build()));
}
