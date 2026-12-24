//! The folder watcher.
//!  It watches one folder recursively and,
//! on any debounced filesystem change,
//!  reports a `Change`:
//! the union of the paths the events named,
//!  or "everything" when events were lost (an overflow or an error) and after a registration.
//! A program that keeps a picture of the folder looks again only at the named paths,
//!  so it does not walk and stat the whole folder again for every event.
//!
//! Registering the watch walks every directory of the folder,
//! which took 28 to 45 seconds for one million music files,
//! so it runs on its own thread and `watch` only sends a request.
//! Events are debounced here,
//! not by a library,
//! because the library cannot tell a read of a directory from a change to it,
//! and a program's own walk of the folder reads every directory.

/// Path types for the watched folder.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use crate::change_set::Change;`.
/// What a burst of events means for the folder.
/// Why:
/// The debounce thread merges the events of a burst into one `Change`.
use crate::change_set::Change;
/// The paths of a change,
/// to name an appeared folder once more.
use crate::change_set::DirtyPaths;
/// What a walk tells the watcher,
/// and what the registration thread keeps of it.
use crate::as_read::{
    KnownFolders,
    Watched,
};

/// What:
///      `use crate::change_set::IgnoredFolders;`.
///  The two questions that say which folder names are never told.
/// Why:
///       The caller of the watcher gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type IgnoredFolders } from "./change_set";
/// ```
use crate::change_set::IgnoredFolders;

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
///  The quiet time after the last change before the change is told.
/// Why:
///       Coalesce bursts (copying an album,
/// an editor's atomic-rename temp files) into one call.
const DEBOUNCE_MS: u64 = 500;

/// What:
///      `const MAX_DEBOUNCE_MS: u64 = 5_000;`.
///  The longest a call is put off while changes keep arriving.
/// Why:
///       A long copy must still be told now and then,
/// instead of only once it ends.
const MAX_DEBOUNCE_MS: u64 = 5_000;

/// What:
///      `enum WatchRequest { .. }`.
///  The things the registration thread is asked to do.
/// Why:
///       The caller only sends a request,
/// so it never waits for a registration.
pub(crate) enum WatchRequest {
    /// Watch this folder as its program reads it,
    /// after unwatching the previous one.
    WatchAsRead {
        /// Which request of the kind this is.
        opening: u64,
        /// The new folder.
        root: PathBuf,
    },
    /// A folder is about to be listed.
    AboutToList {
        /// The `WatchAsRead` whose walk asks.
        opening: u64,
        /// The folder.
        folder: PathBuf,
        /// Told once the folder is watched.
        done: mpsc::Sender<()>,
    },
    /// An event named a path that may be a new folder.
    Appeared(
        /// The path.
        PathBuf,
    ),
    /// An event said a folder left its place.
    Left(
        /// The path it had.
        PathBuf,
    ),
    /// Take the watch away,
    /// for a drive that is leaving.
    Unwatch,
    /// Watch this root recursively,
    /// after unwatching the previous one.
    Watch(
        /// The new folder to watch.
        PathBuf,
    ),
    /// Stop the thread.
    Stop,
}

/// What:
///      `pub struct FolderWatcher { requests, registered }`.
///  A handle to the registration thread,
/// which owns the raw watcher.
/// Why:
///       A program holds one of these and re-points it whenever it moves to another folder.
/// Its own thread must not wait for the OS watch to be registered:
/// for one million music files that wait came before the first folder was scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderWatcher { requests: Channel<WatchRequest>; registered: Counter; }
/// ```
pub struct FolderWatcher {
    /// Requests to the registration thread.
    requests: mpsc::Sender<WatchRequest>,
    /// How many `watch` and `unwatch` requests the thread has handled,
    /// with the condition variable that announces each one.
    registered: Arc<(Mutex<u64>, Condvar)>,
    /// How many `watch_as_read` requests were made;
    /// the newest one's number.
    openings: u64,
}

/// What:
///      `impl FolderWatcher { ... }`.
///  The constructor and the re-point method.
/// Why:
///       Create the watcher and its two threads,
/// and watch a given root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderWatcher { static new() {} watch() {} }
/// ```
impl FolderWatcher {
    /// What:
    ///      `pub fn new<F>(ignored: IgnoredFolders, on_change: F) -> Option<FolderWatcher>`,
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
    /// static new(ignored: IgnoredFolders, onChange: (change: Change) => void): FolderWatcher | null { ... }
    /// ```
    pub fn new<F>(
        ignored: IgnoredFolders,
        on_change: F,
    ) -> Option<FolderWatcher>
    where
        F: Fn(Change) + Send + 'static,
    {
        let (changes, quiet_for) = mpsc::channel::<Change>();
        let catch_up: mpsc::Sender<Change> = changes.clone();
        // What:     `mpsc::channel::<PathBuf>()` makes a channel of folders: `opened_sender` puts one in,
        //           `opened_folders` takes them out.
        // Why:      The event callback must know which folder is watched, to tell an ignored folder below it from a folder
        //           of such a name that is itself watched. A channel needs no lock.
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
        let (requests, inbox) = mpsc::channel::<WatchRequest>();
        // `.clone()` makes a second sender into the same channel, for the event callback.
        let follow: mpsc::Sender<WatchRequest> = requests.clone();
        let watcher: RecommendedWatcher = recommended_watcher(
            move |result: notify_debouncer_mini::notify::Result<Event>| {
                // `try_iter` hands out what the channel holds now, without waiting; the last one is the watched folder.
                for root in opened_folders.try_iter() {
                    opened = root;
                }
                // `if let .. && let ..` runs the block when the event is a change
                // and something of it is left outside the ignored folders.
                if let Some(change) = Change::of_event(&result)
                    && let Some(told) = crate::change_set::without_ignored(change, &opened, ignored)
                {
                    // Folders that come and go are watched and unwatched, where each is watched by itself.
                    if crate::as_read::ONE_FOLDER_AT_A_TIME
                        && let Ok(event) = &result
                        && let Change::Paths(dirty) = &told
                    {
                        let mut paths: Vec<PathBuf> = Vec::new();
                        for (path, _structural) in dirty.sorted() {
                            paths.push(path);
                        }
                        crate::as_read::follow_folders(event, &paths, &follow);
                    }
                    let _sent = changes.send(told);
                }
            },
        )
        .ok()?;
        let registered: Arc<(Mutex<u64>, Condvar)> = Arc::new((Mutex::new(0), Condvar::new()));
        let thread_registered: Arc<(Mutex<u64>, Condvar)> = Arc::clone(&registered);
        let _debounce = thread::spawn(move || debounce_loop(quiet_for, on_change));
        let _registration = thread::spawn(move || {
            watch_loop(watcher, inbox, thread_registered, catch_up, opened_sender)
        });
        return Some(FolderWatcher {
            requests,
            registered,
            openings: 0,
        });
    }

    /// Watch `root` and what lies below it as the program itself reads it:
    /// the program calls `KnownFolders::about_to_list` before it lists each folder,
    /// and no catch-up report of everything is made.
    /// A folder the program never tells is not watched where folders are watched one by one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchAsRead(root: string): KnownFolders
    /// ```
    pub fn watch_as_read(
        &mut self,
        root: &Path,
    ) -> KnownFolders {
        self.openings += 1;
        let _sent = self.requests.send(WatchRequest::WatchAsRead {
            opening: self.openings,
            root: root.to_path_buf(),
        });
        // `Arc::default()` is a shared flag that is not set.
        return KnownFolders {
            requests: self.requests.clone(),
            opening: self.openings,
            registered: Arc::default(),
        };
    }

    /// What:
    ///      `pub fn watch(&mut self, root: &Path)`.
    ///  Ask the registration thread to watch `root` recursively,
    /// after unwatching any previously-watched root,
    ///  and return at once.
    /// Why:
    ///       Re-point the single watch when the program moves to another folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watch(root: string): void { this.requests.send({ kind: "watch", root }); }
    /// ```
    pub fn watch(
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
    pub fn unwatch(&mut self) {
        let _sent = self.requests.send(WatchRequest::Unwatch);
    }

    /// What:
    ///      `pub fn wait_until_handled(&self, count: u64, patience: Duration) -> bool`.
    ///  Wait until the thread has handled `count` requests of `watch` and `unwatch`.
    /// Why:
    ///       A change made before the registration finishes is not seen,
    /// so a program that changes files right after `watch`,
    ///      as a test does,
    ///      waits for it first.
    /// `count` is how many such requests this watcher has been given;
    /// a watch that failed counts too.
    pub fn wait_until_handled(
        &self,
        count: u64,
        patience: Duration,
    ) -> bool {
        // `&*self.registered` looks through the shared pointer at the pair, which is taken apart into the count and the
        // bell that rings when it changes.
        let (finished, wake) = &*self.registered;
        // The moment to give up; `Instant` is a point on a clock that never runs backwards.
        let deadline: Instant = Instant::now() + patience;
        // `lock()` makes this thread the only one that holds the count; a lock left by a panicked thread is taken all
        // the same. `mut` lets the variable be given the count again after each wait.
        let mut handled = finished
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // `*handled` reads the number behind the lock.
        while *handled < count {
            // The time left, and zero rather than less than zero once the moment has passed.
            let left: Duration = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            // `wait_timeout` lets the count go, sleeps until the bell rings or the time is up, and takes the count
            // again; `.0` is the count of the answered pair.
            handled = wake
                .wait_timeout(handled, left)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
        return true;
    }
}

/// Teardown of `FolderWatcher`.
impl Drop for FolderWatcher {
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
///       Production passes the channel from `FolderWatcher::new` unchanged.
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
        // Why:      A slow settle explains a late report in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // logger.debug({ waitedMs: performance.now() - first }, "folder change settled; it is reported");
        // ```
        tracing::debug!(
            waited_ms = first.elapsed().as_millis(),
            "folder change settled; it is reported"
        );
        // What:     `on_change(gathered);`. Report the merged change once.
        // Why:      One burst becomes one call.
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
///      `fn count_handled(registered)`.
///  Add one to the count of handled requests and wake whoever waits for it.
/// Why:
///       Both a watch and an unwatch are counted,
/// so a caller can tell when each took effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countHandled(registered: Counter): void
/// ```
fn count_handled(registered: &(Mutex<u64>, Condvar)) {
    // `registered` is a borrow of the pair, which is taken apart into its two halves.
    let (finished, wake) = registered;
    // `lock()` gives the one holder of the count; a lock left behind by a panicked thread is taken all the same.
    *finished
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
    wake.notify_all();
}

/// What:
///      `fn watch_loop(watcher, inbox, registered, catch_up)`.
///  The registration thread:
/// registers each requested root,
/// counts it,
/// and reports "everything" once it is registered.
/// Why:
///       Keeps the slow recursive registration off the caller's thread.
/// A change made while the registration was still running (28 seconds for one million music files,
/// after the music player had finished walking them) was not seen by the watch,
/// so one report of "everything" after the registration catches it up.
/// It cannot start a loop,
/// because the reads of a program that then walks the folder are not changes.
fn watch_loop(
    mut watcher: RecommendedWatcher,
    inbox: mpsc::Receiver<WatchRequest>,
    registered: Arc<(Mutex<u64>, Condvar)>,
    catch_up: mpsc::Sender<Change>,
    opened_sender: mpsc::Sender<PathBuf>,
) {
    let mut watched: Option<PathBuf> = None;
    // The folder watched as its program reads it, when the newest watch is of that kind.
    let mut as_read: Option<Watched> = None;
    for request in inbox {
        let root: PathBuf = match request {
            WatchRequest::Unwatch => {
                if let Some(previous) = watched.take() {
                    let _unwatched = watcher.unwatch(&previous);
                }
                if let Some(previous) = as_read.take() {
                    previous.unwatch_all(&mut watcher);
                }
                count_handled(&registered);
                continue;
            }
            WatchRequest::Watch(root) => root,
            WatchRequest::WatchAsRead { opening, root } => {
                if let Some(previous) = watched.take() {
                    let _unwatched = watcher.unwatch(&previous);
                }
                if let Some(previous) = as_read.take() {
                    previous.unwatch_all(&mut watcher);
                }
                let _told = opened_sender.send(root.clone());
                let mode: RecursiveMode =
                    if crate::as_read::ONE_FOLDER_AT_A_TIME { RecursiveMode::NonRecursive } else { RecursiveMode::Recursive };
                match watcher.watch(&root, mode) {
                    Ok(()) => tracing::info!(root = %root.display(), "watching the folder as it is read"),
                    Err(error) => tracing::warn!(root = %root.display(), error = %error, "watch failed"),
                }
                as_read = Some(Watched::new(opening, root));
                count_handled(&registered);
                continue;
            }
            WatchRequest::AboutToList { opening, folder, done } => {
                if crate::as_read::ONE_FOLDER_AT_A_TIME
                    && let Some(current) = as_read.as_mut()
                    && current.opening == opening
                {
                    current.folder_is_read(&mut watcher, folder);
                }
                let _told = done.send(());
                continue;
            }
            WatchRequest::Appeared(path) => {
                // What came into the folder before its watch stood is told by naming it once more.
                if let Some(current) = as_read.as_mut()
                    && current.folder_appeared(&mut watcher, path.clone())
                {
                    let _sent = catch_up.send(Change::Paths(DirtyPaths::single(path, true)));
                }
                continue;
            }
            WatchRequest::Left(path) => {
                if let Some(current) = as_read.as_mut() {
                    current.folder_left(&mut watcher, &path);
                }
                continue;
            }
            WatchRequest::Stop => return,
        };
        if let Some(previous) = watched.take() {
            let _unwatched = watcher.unwatch(&previous);
        }
        if let Some(previous) = as_read.take() {
            previous.unwatch_all(&mut watcher);
        }
        // Told before the watch is registered, so no event of this folder is read against the previous one.
        // `.clone()` copies the path, because `root` is used again.
        let _told = opened_sender.send(root.clone());
        let started: Instant = Instant::now();
        match watcher.watch(&root, RecursiveMode::Recursive) {
            Ok(()) => {
                tracing::info!(root = %root.display(), elapsed_ms = started.elapsed().as_millis(), "watch registered; everything is reported once to catch up");
                watched = Some(root);
                let _sent = catch_up.send(Change::Everything);
            }
            Err(error) => tracing::warn!(root = %root.display(), error = %error, "watch failed"),
        }
        count_handled(&registered);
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
