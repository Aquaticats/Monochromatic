//! The Source Root file watcher.
//!  It watches the current Source Root recursively and,
//! on any debounced filesystem change,
//!  reports a `Change`:
//! the union of the paths the events named,
//!  or "everything" when events were lost (an overflow or an error) and after a registration.
//!  The queue is still the scan of the root,
//!  but D113 refreshes only the named paths,
//!  so the library is not walked and stat'ed again for every event.
//! See `doc/decision/music-player-live-update-rescan.md`.
//!
//! Registering the watch walks every directory of the root,
//! which took 28 to 45 seconds at one million tracks,
//! so it runs on its own thread and `watch` only sends a request.
//! Events are debounced here,
//! not by a library,
//! because the library cannot tell a read of a directory from a change to it,
//! and the rescan's own walk reads every directory.

/// Path types for the watched root.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use crate::change_set::Change;`.
/// What a burst of events means for the library.
/// Why:
/// The debounce thread merges the events of a burst into one `Change`.
use crate::change_set::Change;

/// Time spans and clocks for the debounce window.
use std::time::{
    Duration,
    Instant,
};

/// Channels,
/// a shared counter with its wake-up,
/// and the two threads.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    mpsc,
};
/// Imports the thread module that runs the watcher.
use std::thread;

/// What:
///      `use notify_debouncer_mini::notify::{...};`.
///  The raw watcher,
/// its event type and the recursive mode,
/// from the `notify` crate the debouncer re-exports.
/// Why:
///       Events are filtered by kind before they count as a change,
/// which the debouncer's own events do not allow.
use notify_debouncer_mini::notify::{
    Event,
    RecommendedWatcher,
    RecursiveMode,
    Watcher,
    recommended_watcher,
};

/// What:
///      `const DEBOUNCE_MS: u64 = 500;`.
///  The quiet time after the last change before a rescan is requested.
/// Why:
///       Coalesce bursts (copying an album,
/// an editor's atomic-rename temp files) into one rescan.
const DEBOUNCE_MS: u64 = 500;

/// What:
///      `const MAX_DEBOUNCE_MS: u64 = 5_000;`.
///  The longest a rescan is put off while changes keep arriving.
/// Why:
///       A long copy must still refresh the library now and then,
/// instead of only once it ends.
const MAX_DEBOUNCE_MS: u64 = 5_000;

/// What:
///      `enum WatchRequest { Watch(PathBuf), Stop }`.
///  The two things the registration thread is asked to do.
/// Why:
///       The caller only sends a request,
/// so it never waits for a registration.
enum WatchRequest {
    /// Take the watch away,
    /// for a drive that is leaving.
    Unwatch,
    /// Watch this root recursively,
    /// after unwatching the previous one.
    Watch(
        /// The new Source Root.
        PathBuf,
    ),
    /// Stop the thread.
    Stop,
}

/// What:
///      `pub(crate) struct SourceWatcher { requests, registered }`.
///  A handle to the registration thread,
/// which owns the raw watcher.
/// Why:
///       The controller holds one of these and re-points it whenever the Source Root changes.
/// The engine thread must not wait for the OS watch to be registered:
/// at one million tracks that wait came before the first folder was scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceWatcher { requests: Channel<WatchRequest>; registered: Counter; }
/// ```
pub(crate) struct SourceWatcher {
    /// Requests to the registration thread.
    requests: mpsc::Sender<WatchRequest>,
    /// How many watches the thread has finished registering,
    /// with the condition variable that announces each one.
    /// Only tests wait for it.
    #[cfg(test)]
    registered: Arc<(Mutex<u64>, Condvar)>,
}

/// What:
///      `impl SourceWatcher { ... }`.
///  The constructor and the re-point method.
/// Why:
///       Create the watcher and its two threads,
/// and watch a given root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceWatcher { static new() {} watch() {} }
/// ```
impl SourceWatcher {
    /// What:
    ///      `pub(crate) fn new<F>(on_change: F) -> Option<SourceWatcher>`,
    /// where `F: Fn(Change)`.
    ///  Create the watcher,
    /// the debounce thread that calls `on_change`,
    /// and the registration thread,
    /// or `None`
    ///  when the OS watcher cannot start.
    /// Why:
    ///       The watcher is created here so a failure is reported to the caller,
    /// then moved to its thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(onChange: (change: Change) => void): SourceWatcher | null { ... }
    /// ```
    pub(crate) fn new<F>(on_change: F) -> Option<SourceWatcher>
    where
        F: Fn(Change) + Send + 'static,
    {
        let (changes, quiet_for) = mpsc::channel::<Change>();
        let catch_up: mpsc::Sender<Change> = changes.clone();
        // What:     `mpsc::channel::<PathBuf>()` makes a channel of folders: `opened_sender` puts one in,
        //           `opened_folders` takes them out.
        // Why:      The event callback must know which folder is watched, to tell a trash below it from a folder that was
        //           opened inside a trash. A channel needs no lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const openedFolders: string[] = [];
        // ```
        let (opened_sender, opened_folders) = mpsc::channel::<PathBuf>();
        // What:     `let mut opened: PathBuf = PathBuf::new();` is a changeable, at first empty path.
        // Why:      The callback keeps the newest watched folder in it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let opened = "";
        // ```
        let mut opened: PathBuf = PathBuf::new();
        let watcher: RecommendedWatcher = recommended_watcher(
            move |result: notify_debouncer_mini::notify::Result<Event>| {
                // `try_iter` hands out what the channel holds now, without waiting; the last one is the watched folder.
                for root in opened_folders.try_iter() {
                    opened = root;
                }
                // `if let .. && let ..` runs the block when the event is a change
                // and something of it is left outside the trash.
                if let Some(change) = Change::of_event(&result)
                    && let Some(told) = crate::change_set::outside_trash(change, &opened)
                {
                    let _sent = changes.send(told);
                }
            },
        )
        .ok()?;
        let (requests, inbox) = mpsc::channel::<WatchRequest>();
        let registered: Arc<(Mutex<u64>, Condvar)> = Arc::new((Mutex::new(0), Condvar::new()));
        let thread_registered: Arc<(Mutex<u64>, Condvar)> = Arc::clone(&registered);
        let _debounce = thread::spawn(move || debounce_loop(quiet_for, on_change));
        let _registration =
            thread::spawn(move || watch_loop(watcher, inbox, thread_registered, catch_up, opened_sender));
        return Some(SourceWatcher {
            requests,
            #[cfg(test)]
            registered,
        });
    }

    /// What:
    ///      `pub(crate) fn watch(&mut self, root: &Path)`.
    ///  Ask the registration thread to watch `root` recursively,
    /// after unwatching any previously-watched root,
    ///  and return at once.
    /// Why:
    ///       Re-point the single watch when the Source Root changes (open,
    /// restore).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watch(root: string): void { this.requests.send({ kind: "watch", root }); }
    /// ```
    pub(crate) fn watch(
        &mut self,
        root: &Path,
    ) {
        tracing::info!(root = %root.display(), "watch requested; the registration thread registers it");
        let _sent = self.requests.send(WatchRequest::Watch(root.to_path_buf()));
    }

    /// Stop watching until the next `watch`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unwatch(): void
    /// ```
    pub(crate) fn unwatch(&mut self) {
        let _sent = self.requests.send(WatchRequest::Unwatch);
    }

    /// What:
    ///      `pub(crate) fn wait_until_registered(&self, count: u64, patience: Duration) -> bool`.
    ///  Wait until the thread has finished registering `count` watches.
    /// Why:
    ///       A change made before the registration finishes is not seen,
    /// so tests that change files wait for it first.
    #[cfg(test)]
    pub(crate) fn wait_until_registered(
        &self,
        count: u64,
        patience: Duration,
    ) -> bool {
        let (finished, wake) = &*self.registered;
        let before = finished
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (after, _timeout) = wake
            .wait_timeout_while(before, patience, |done| return *done < count)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return *after >= count;
    }
}

/// Teardown of `SourceWatcher`.
impl Drop for SourceWatcher {
    /// What:
    ///      `fn drop(&mut self)`.
    ///  Ask the registration thread to stop,
    /// without waiting for it.
    /// Why:
    ///       A registration still running would hold shutdown for as long as it takes;
    /// the thread ends when it is done,
    ///  and its watcher closing ends the debounce thread.
    fn drop(&mut self) {
        let _sent = self.requests.send(WatchRequest::Stop);
    }
}

/// What:
///      `trait QuietEvents` is the two reads the debounce loop makes:
///  a blocking read for the first change of a burst,
///  and a bounded wait for the next one.
/// Why:
///       Production reads the watcher's channel with real time;
///  a test scripts both answers so the order of events and the quiet timeout are deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface QuietEvents {
///   next(): Change;
///   nextWithin(patience: number): Change | "timeout" | "closed";
/// }
/// ```
trait QuietEvents {
    /// What:
    ///      `fn next(&mut self) -> Result<Change, mpsc::RecvTimeoutError>`.
    ///  Block until the next change arrives,
    ///  or answer `Disconnected` (the error case of `Result`,
    ///  sibling of `Ok`) when the sender closed.
    /// Why:
    ///       The debounce loop needs the first change of a burst before it can start its quiet window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next(): Change;
    /// ```
    fn next(&mut self) -> Result<Change, mpsc::RecvTimeoutError>;

    /// What:
    ///      `fn next_within(&mut self, patience: Duration) -> Result<Change, mpsc::RecvTimeoutError>`.
    ///  Wait at most `patience` for another change,
    ///  answering `Timeout` when none came or `Disconnected` when the sender closed.
    /// Why:
    ///       This is the quiet window that ends a burst;
    ///  a test scripts its answer instead of waiting on a clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextWithin(patience: number): Change | "timeout" | "closed";
    /// ```
    fn next_within(
        &mut self,
        patience: Duration,
    ) -> Result<Change, mpsc::RecvTimeoutError>;
}

/// What:
///      `impl QuietEvents for mpsc::Receiver<Change>`.
///  Reads a real watcher channel with the real quiet timeout.
/// Why:
///       Production passes the channel from `SourceWatcher::new` unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a real channel implementing QuietEvents
/// ```
impl QuietEvents for mpsc::Receiver<Change> {
    /// What:
    ///      `fn next(&mut self) -> Result<Change, mpsc::RecvTimeoutError>`.
    ///  Block for the next change,
    ///  turning the channel's own close error into `Disconnected`.
    /// Why:
    ///       The debounce loop distinguishes a close from a timeout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next(): Change { /* wait; on close return "closed" */ }
    /// ```
    fn next(&mut self) -> Result<Change, mpsc::RecvTimeoutError> {
        // What:     `return match self.recv() { ... };`. Take the channel's answer:
        //           `Ok(change)` keeps the change; `Err(_closed)` becomes `Disconnected`.
        // Why:      All callers need the one `RecvTimeoutError` shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return channel.receiveOr("closed");
        // ```
        return match self.recv() {
            // What:     `Ok(change) => Ok(change)`. A real change arrived.
            // Why:      Hand it to the debounce loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return change;
            // ```
            Ok(change) => Ok(change),
            // What:     `Err(_closed) => Err(mpsc::RecvTimeoutError::Disconnected)`. The sender
            //           is gone.
            // Why:      The debounce loop ends when the watcher closes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return "closed";
            // ```
            Err(_closed) => Err(mpsc::RecvTimeoutError::Disconnected),
        };
    }

    /// What:
    ///      `fn next_within(&mut self, patience: Duration) -> Result<Change, mpsc::RecvTimeoutError>`.
    ///  Wait up to `patience` for another change.
    /// Why:
    ///       This is the real quiet window of the watcher.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextWithin(patience: number): Change | "timeout" | "closed" { return channel.receiveWithin(patience); }
    /// ```
    fn next_within(
        &mut self,
        patience: Duration,
    ) -> Result<Change, mpsc::RecvTimeoutError> {
        // What:     `return self.recv_timeout(patience);`. Wait on the channel's own timer.
        // Why:      The real debounce still ends after the same quiet time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.receiveWithin(patience);
        // ```
        return self.recv_timeout(patience);
    }
}

/// What:
///      `fn debounce_loop_with(quiet_for, on_change)`.
///  The debounce loop over any `QuietEvents` source:
/// after a change it waits for `DEBOUNCE_MS` without another (at most `MAX_DEBOUNCE_MS`),
///  then calls `on_change` once with the union of what it saw.
/// Why:
///       Keeping the loop over a trait lets a test script the events and the timeout
///  while production and the scripted test run the same merge code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debounceLoopWith(quietFor: QuietEvents, onChange: (change: Change) => void): void { ... }
/// ```
fn debounce_loop_with<E: QuietEvents, F: Fn(Change)>(
    mut quiet_for: E,
    on_change: F,
) {
    // What:     `loop { ... }`. Read the first change of a burst, or leave when the sender closes.
    // Why:      The debounce thread lives until the watcher's channel closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { const first = quietFor.next(); if (first === "closed") return; ... }
    // ```
    loop {
        // What:     `let first_change: Change = match quiet_for.next() { ... };`. Block for the
        //           first change or leave on a close.
        // Why:      A burst starts with one change; a close ends the thread cleanly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = quietFor.next();
        // if (first === "closed") return;
        // ```
        let first_change: Change = match quiet_for.next() {
            Ok(change) => change,
            Err(_closed) => return,
        };
        // What:     `let mut gathered: Change = first_change;`. Start the union with the first
        //           change; `mut` allows merging later ones into it.
        // Why:      The burst's report is one merged change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let gathered = first;
        // ```
        let mut gathered: Change = first_change;
        // What:     `let first: Instant = Instant::now();`. Remember when the quiet wait started.
        // Why:      The maximum wait is measured from the first change of the burst.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = performance.now();
        // ```
        let first: Instant = Instant::now();
        // What:     `loop { ... }`. Wait for more changes until the quiet time passes or the
        //           maximum wait is reached.
        // Why:      A burst becomes one change, and a continuous stream still reports now and then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What:     `let waited: Duration = first.elapsed();`. Time since the burst began.
            // Why:      The maximum debounce bound counts from there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const waited = performance.now() - first;
            // ```
            let waited: Duration = first.elapsed();
            // What:     `let patience: Duration = ...`. The shorter of the quiet window and the
            //           remaining maximum wait.
            // Why:      A long burst still reports at the maximum wait.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const patience = Math.min(DEBOUNCE_MS, MAX_DEBOUNCE_MS - waited);
            // ```
            let patience: Duration = Duration::from_millis(DEBOUNCE_MS)
                .min(Duration::from_millis(MAX_DEBOUNCE_MS).saturating_sub(waited));
            // What:     `if patience.is_zero() { break; }`. Stop waiting once the maximum is met.
            // Why:      Emit what was gathered instead of waiting forever.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (patience <= 0) break;
            // ```
            if patience.is_zero() {
                break;
            }
            // What:     `match quiet_for.next_within(patience) { ... }`. Wait for another change;
            //           merge it, stop on a timeout, or leave on a close.
            // Why:      This is the quiet-time decision at the heart of the debounce.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = quietFor.nextWithin(patience);
            // if (next === "closed") return;
            // if (next === "timeout") break;
            // gathered = merge(gathered, next);
            // ```
            match quiet_for.next_within(patience) {
                // What:     `Ok(change) => gathered = gathered.merge(change)`. Add the new
                //           paths or "everything" to the union.
                // Why:      The debounce reports the union of the burst.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // gathered = merge(gathered, change);
                // ```
                Ok(change) => gathered = gathered.merge(change),
                // What:     `Err(mpsc::RecvTimeoutError::Timeout) => break`. No event for the
                //           patience span, so the burst is over.
                // Why:      This is the quiet moment that emits the report.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // break;
                // ```
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                // What:     `Err(mpsc::RecvTimeoutError::Disconnected) => return`. The sender
                //           closed during the burst.
                // Why:      No watcher remains to report to.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return;
                // ```
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
        // What:     `tracing::debug!(...)`. Log how long the burst took to settle.
        // Why:      A slow settle explains a delayed refresh in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // logger.debug({ waitedMs: performance.now() - first }, "source change settled; a refresh is requested");
        // ```
        tracing::debug!(
            waited_ms = first.elapsed().as_millis(),
            "source change settled; a refresh is requested"
        );
        // What:     `on_change(gathered);`. Report the merged change once.
        // Why:      One burst becomes one refresh request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // onChange(gathered);
        // ```
        on_change(gathered);
    }
}

/// What:
///      `fn debounce_loop(quiet_for, on_change)`.
///  The debounce thread over the watcher's real channel:
/// after a change it waits for `DEBOUNCE_MS` without another (at most `MAX_DEBOUNCE_MS`),
///  then calls `on_change` once with the union of what it saw.
/// Why:
///       Production uses the real channel;
///  the loop itself lives in `debounce_loop_with`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debounceLoop(quietFor: Receiver<Change>, onChange: (change: Change) => void): void {
///   debounceLoopWith(quietFor, onChange);
/// }
/// ```
fn debounce_loop<F: Fn(Change)>(
    quiet_for: mpsc::Receiver<Change>,
    on_change: F,
) {
    // What:     `debounce_loop_with(quiet_for, on_change);`. Run the shared loop over the
    //           real channel and its real quiet timeout.
    // Why:      No behavior differs from the production path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // debounceLoopWith(quiet_for, on_change);
    // ```
    debounce_loop_with(quiet_for, on_change);
}

/// What:
///      `fn watch_loop(watcher, inbox, registered, catch_up)`.
///  The registration thread:
/// registers each requested root,
/// counts it,
/// and asks for one rescan once it is registered.
/// Why:
///       Keeps the slow recursive registration off the engine thread.
/// A change made while the registration was still running (28 seconds at one million tracks,
/// after the scan had finished) was not seen by the watch,
/// so one rescan
///  after the registration catches it up.
/// It cannot start a loop,
/// because the rescan's own reads are not changes.
fn watch_loop(
    mut watcher: RecommendedWatcher,
    inbox: mpsc::Receiver<WatchRequest>,
    registered: Arc<(Mutex<u64>, Condvar)>,
    catch_up: mpsc::Sender<Change>,
    opened_sender: mpsc::Sender<PathBuf>,
) {
    let mut watched: Option<PathBuf> = None;
    for request in inbox {
        let root: PathBuf = match request {
            WatchRequest::Unwatch => {
                if let Some(previous) = watched.take() {
                    let _unwatched = watcher.unwatch(&previous);
                }
                continue;
            }
            WatchRequest::Watch(root) => root,
            WatchRequest::Stop => return,
        };
        if let Some(previous) = watched.take() {
            let _unwatched = watcher.unwatch(&previous);
        }
        // Told before the watch is registered, so no event of this folder is read against the previous one.
        // `.clone()` copies the path, because `root` is used again.
        let _told = opened_sender.send(root.clone());
        let started: Instant = Instant::now();
        match watcher.watch(&root, RecursiveMode::Recursive) {
            Ok(()) => {
                tracing::info!(root = %root.display(), elapsed_ms = started.elapsed().as_millis(), "watch registered; one rescan catches up");
                watched = Some(root);
                let _sent = catch_up.send(Change::Everything);
            }
            Err(error) => tracing::warn!(root = %root.display(), error = %error, "watch failed"),
        }
        let (finished, wake) = &*registered;
        *finished
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
        wake.notify_all();
    }
}

/// What:
///      `#[cfg(test)] #[path = "watch_tests.rs"] mod tests;`.
///  Pull the integration test in from the sibling file `watch_tests.rs`;
///  test builds only.
/// Why:
///       Keep `watch.rs` to production code;
///  the test lives beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // watch_tests.rs is watch.unit.test.ts beside watch.ts
/// ```
#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
