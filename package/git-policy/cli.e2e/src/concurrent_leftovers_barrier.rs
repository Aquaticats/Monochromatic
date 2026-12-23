//! What:
//!  Hook barriers and settle windows that pin scenario interleavings.
//! Why:
//!  A held marker blocks the hook or editor until release,
//!  and a settle window waits without a hook-visible marker;
//!  the marker paths and timeout bounds match the TypeScript fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { holdAt, releaseAt, reached, settleWithin } from './barrier-fixture.ts';
//! ```

/// Import the shared marker path helpers from the helper barrier module.
/// What:
///     `hold_path`,
/// `release_path` and `marker_path` build `<token>.<event>` file names.
/// Why:
///     The hook and editor programs already use these paths,
///     so the scenario side must create the exact same files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repository.markerDir, `${token}.${event}.hold`)
/// ```
use crate::commit_helper_marker_barrier::{
    hold_path,
    marker_path,
    release_path,
};
/// Import the filesystem write used by hold and release.
/// What:
///     `std::fs::write` creates or truncates an empty marker file.
/// Why:
///     A waiting helper checks only the file's existence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import boxed future types for the supplied marker waiter.
/// What:
///     `Future` is the asynchronous result type and `Pin` keeps the boxed future movable.
/// Why:
///     The process fixture is written separately,
///     so the waiter is supplied through a typed trait without this crate depending on its concrete type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForMarker({ path, timeoutMs, isSettled }): Promise<'marker' | 'settled' | 'timeout'>
/// ```
use std::future::Future;
/// Import pinning for boxed futures.
/// What:
///     `Pin` holds a boxed future in place so it can be awaited.
/// Why:
///     A trait method returning an asynchronous wait needs one boxed future type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<'marker' | 'settled' | 'timeout'>
/// ```
use std::pin::Pin;
/// Import borrowed and owned path types.
/// What:
///     `Path` borrows the marker directory and `PathBuf` owns each marker path.
/// Why:
///     The public functions accept borrowed paths while the waiter request owns its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Hook barrier bound for one wait,
///  in milliseconds.
/// Why:
///  The TypeScript barrier waits at most one minute for a marker or settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const BARRIER_TIMEOUT_MS = 60_000;
/// ```
pub const BARRIER_TIMEOUT_MILLISECONDS: u64 = 60_000;

/// What:
///  Marker path that never exists,
///  used to wait for settlement alone.
/// Why:
///  A settle window passes a missing marker so only the process ending or the timeout decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEVER_MARKER = '/nonexistent/e2e-settle-window';
/// ```
pub const NEVER_MARKER: &str = "/nonexistent/e2e-settle-window";

/// What:
///  The result of waiting for a marker or settlement.
/// Why:
///  Scenario setup branches on the marker arriving,
///  the process settling first or the deadline passing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkerWait = 'marker' | 'settled' | 'timeout';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkerWait {
    /// The marker file exists.
    Marker,
    /// The watched process settled first.
    Settled,
    /// The timeout passed before either outcome.
    Timeout,
}

/// Methods for reading a marker wait's captured word.
impl MarkerWait {
    /// What:
    ///  Return the lowercase word the TypeScript wait resolves with.
    /// Why:
    ///  Captured cases store `marker`,
    ///  `settled` and `timeout`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome // 'marker' | 'settled' | 'timeout'
    /// ```
    pub fn as_str(&self) -> &'static str {
        // What: Match each outcome to its reference word.
        // Why: Tests and callers compare the captured string values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this;
        // ```
        return match self {
            Self::Marker => "marker",
            Self::Settled => "settled",
            Self::Timeout => "timeout",
        };
    }
}

/// What:
///  One bounded marker wait request passed to the process fixture's waiter.
/// Why:
///  The barrier module knows the path and timeout,
///  while the process fixture owns marker polling and process settlement checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; timeoutMs: number; isSettled?: () => boolean }
/// ```
pub struct MarkerWaitRequest<'a> {
    /// Marker file path to wait for.
    pub path: PathBuf,
    /// Longest wait in milliseconds.
    pub timeout_milliseconds: u64,
    /// Callback reporting whether the watched process settled.
    pub is_settled: Box<dyn FnMut() -> bool + 'a>,
}

/// What:
///  The boxed future a supplied marker waiter returns.
/// Why:
///  The trait stays object safe without an async trait method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<'marker' | 'settled' | 'timeout'>
/// ```
pub type MarkerWaitFuture<'a> =
    Pin<Box<dyn Future<Output = Result<MarkerWait, String>> + 'a>>;

/// What:
///  The bounded marker wait the process fixture supplies.
/// Why:
///  `reached` and `settleWithin` delegate marker polling to that sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForMarker({ path, timeoutMs, isSettled })
/// ```
pub trait MarkerWaiter {
    /// What:
    ///  Wait until the marker exists,
    ///  the watched process settles or the timeout passes.
    /// Why:
    ///  The barrier wrapper supplies the path,
    ///  timeout and settlement callback and maps the result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForMarker(request): Promise<'marker' | 'settled' | 'timeout'>
    /// ```
    fn wait_for_marker<'a>(
        &'a mut self,
        request: MarkerWaitRequest<'a>,
    ) -> MarkerWaitFuture<'a>;
}

/// What:
///  Arms a hook barrier so the named event blocks until released.
/// Why:
///  Creating the hold file before the event makes the hook or editor wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await holdAt({ repository, token, event: 'pre-commit' });
/// ```
pub async fn hold_at(
    markers: &Path,
    token: &str,
    event: &str,
) -> Result<(), String> {
    // What: Write an empty hold file at the shared marker path.
    // Why: The helper waits for the matching release file to appear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(repository.markerDir, `${token}.${event}.hold`), '');
    // ```
    return fs::write(hold_path(markers, token, event), "").map_err(|error| {
        return error.to_string();
    });
}

/// What:
///  Releases a hook barrier.
/// Why:
///  Creating the release file lets the held hook or editor continue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await releaseAt({ repository, token, event: 'pre-commit' });
/// ```
pub async fn release_at(
    markers: &Path,
    token: &str,
    event: &str,
) -> Result<(), String> {
    // What: Write an empty release file at the shared marker path.
    // Why: The waiting helper observes this file's existence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(repository.markerDir, `${token}.${event}.release`), '');
    // ```
    return fs::write(release_path(markers, token, event), "").map_err(|error| {
        return error.to_string();
    });
}

/// What:
///  Waits until an attempt's hook reaches an event or the attempt settles.
/// Why:
///  Scenario setup verifies the marker arrived before releasing or killing an attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reached({ repository, token, running, event: 'pre-commit' });
/// ```
pub async fn reached<'a, W>(
    markers: &Path,
    token: &str,
    event: &str,
    is_settled: impl FnMut() -> bool + 'a,
    waiter: &'a mut W,
) -> Result<MarkerWait, String>
where
    W: MarkerWaiter + ?Sized,
{
    // What: Build the request with the event's marker path and the barrier timeout.
    // Why: The process waiter polls this exact path for the reference bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await waitForMarker({
    //   path: join(repository.markerDir, `${token}.${event}`),
    //   timeoutMs: BARRIER_TIMEOUT_MS,
    //   isSettled: running.isSettled,
    // });
    // ```
    let request: MarkerWaitRequest<'a> = MarkerWaitRequest {
        path: marker_path(markers, token, event),
        timeout_milliseconds: BARRIER_TIMEOUT_MILLISECONDS,
        is_settled: Box::new(is_settled),
    };
    // What: Delegate the bounded wait and return its outcome.
    // Why: The outcome word is part of the scenario's assertions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome;
    // ```
    return waiter.wait_for_marker(request).await;
}

/// What:
///  Waits until a process settles or a window passes,
///  whichever comes first.
/// Why:
///  A second agent may capture at invocation and then wait for the hook lock,
///  so the harness gives it this window before releasing the first agent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settleWithin({ running: second.running, windowMs: 1500 });
/// ```
pub async fn settle_within<'a, W>(
    is_settled: impl FnMut() -> bool + 'a,
    window_milliseconds: u64,
    waiter: &'a mut W,
) -> Result<bool, String>
where
    W: MarkerWaiter + ?Sized,
{
    // What: Build a request for a marker path that never exists.
    // Why: Only settlement or the timeout can end the wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await waitForMarker({
    //   path: '/nonexistent/e2e-settle-window',
    //   timeoutMs: windowMs,
    //   isSettled: running.isSettled,
    // });
    // ```
    let request: MarkerWaitRequest<'a> = MarkerWaitRequest {
        path: PathBuf::from(NEVER_MARKER),
        timeout_milliseconds: window_milliseconds,
        is_settled: Box::new(is_settled),
    };
    // What: Delegate the bounded wait.
    // Why: The supplied waiter owns the polling and settlement checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await waitForMarker(request);
    // ```
    let outcome: MarkerWait = waiter.wait_for_marker(request).await?;
    // What: Report true only when the process settled.
    // Why: Any other outcome means the window passed without settlement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome === 'settled';
    // ```
    return Ok(outcome == MarkerWait::Settled);
}

/// What:
///  Unit and fixture controls for barrier marker wrappers.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_leftovers_barrier_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_leftovers_barrier_tests.rs"]
mod tests;
