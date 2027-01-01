//! What:
//!  A wake-up for the first change in a directory.
//! Why:
//!  A waiting gate learns of a released slot at once instead of by polling,
//!  while a missing directory or closed watch stays silent for the caller's bounded re-check.
//!  The watch uses Linux inotify through the declared `rustix` dependency.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { watchDirectoryChanges } from './directory-watch.ts';
//! ```

/// Import the typed inotify calls and flags.
use rustix::fs::inotify;
/// Import the error number with the nonblocking empty-read result.
use rustix::io::Errno;
/// Import maybe-uninitialized storage for the inotify event buffer.
use std::mem::MaybeUninit;
/// Import shared state reference counting and atomic close flag.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the short poll interval of the nonblocking watch thread.
use std::time::Duration;
/// Import the watch channel used to tell every waiter that a change happened.
use tokio::sync::watch;

/// What:
///  `WATCH_POLL_INTERVAL` is how often the nonblocking inotify reader checks its close flag.
/// Why:
///  The descriptor stays nonblocking so a close ends the thread promptly without a second signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // persistent watcher until close()
/// ```
const WATCH_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
///  `WATCH_BUFFER_BYTES` is the size of one inotify event read buffer.
/// Why:
///  One directory event fits comfortably and no unbounded buffer is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node:fs watch buffer
/// ```
const WATCH_BUFFER_BYTES: usize = 512;

/// What:
///  `WatchState` is the shared flag and channel of one directory watch.
/// Why:
///  The watch handle and its reader thread both see the close flag while waiters subscribe to the channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { changed: Promise<void>; closed: boolean };
/// ```
struct WatchState {
    /// Channel set to true on the first change.
    changed: watch::Sender<bool>,
    /// True after close;
    /// the reader thread then stops.
    closed: AtomicBool,
}

/// What:
///  `DirectoryWatch` reports the first change in one directory and can be closed.
/// Why:
///  The watch is established before the caller looks,
///  so a change between the look and the wait is not lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectoryWatch = { changed: Promise<void>; close(): void };
/// ```
#[derive(Clone)]
pub struct DirectoryWatch {
    /// Shared channel and close flag of this watch.
    state: Arc<WatchState>,
}

/// What:
///  `impl DirectoryWatch` waits for the first directory change and closes the watch.
/// Why:
///  A caller races the change against its own bounded re-check timer and stops the watch when done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await watch.changed; watch.close();
/// ```
impl DirectoryWatch {
    /// What:
    ///  `changed(&self)` returns a future that settles on the first change and stays pending otherwise.
    /// Why:
    ///  A waiter can race the change against its own bounded re-check timer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await watch.changed;
    /// ```
    pub fn changed(&self) -> impl std::future::Future<Output = ()> + Send + 'static {
        // What: Subscribe a fresh receiver to the watch channel.
        // Why:  The caller may await the changed value more than once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const receiver = watch.state.changed.subscribe();
        // ```
        let mut receiver = self.state.changed.subscribe();
        // What: Return a future that waits for the true value.
        // Why:  A closed or unwatched channel remains pending instead of resolving.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (async () => { while (!receiver.get()) await receiver.changed(); })();
        // ```
        return async move {
            loop {
                if *receiver.borrow() {
                    // What: Resolve when the first change was reported.
                    // Why:  The caller looks at the directory again.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return;
                    // ```
                    return;
                }
                // What: Wait for the channel value or its sender to change.
                // Why:  No polling happens in the waiter.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await receiver.changed();
                // ```
                if receiver.changed().await.is_err() {
                    // What: Stay pending forever when the sender is gone.
                    // Why:  A closed or unwatched directory must not wake the caller.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // await new Promise(() => {});
                    // ```
                    std::future::pending::<()>().await;
                }
            }
        };
    }

    /// What:
    ///  `close(&self)` stops the watch and leaves its changed future pending.
    /// Why:
    ///  Closing twice is harmless and later directory changes are ignored.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watch.close();
    /// ```
    pub fn close(&self) {
        // What: Mark the watch closed for the reader thread and waiters.
        // Why:  The thread exits on its next poll and no further change is sent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // watcher.close();
        // ```
        self.state.closed.store(true, Ordering::SeqCst);
    }
}

/// What:
///  Closes the directory watch when its value leaves scope.
/// Why:
///  A scope guard behaves like TypeScript `using`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void { close(); }
/// ```
impl Drop for DirectoryWatch {
    /// What:
    ///  Closes the directory watch when its value leaves scope.
    /// Why:
    ///  A scope guard behaves like TypeScript `using`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void { close(); }
    /// ```
    fn drop(&mut self) {
        // What: Mark the shared watch closed.
        // Why:  The reader thread stops without another explicit dispose call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.close();
        // ```
        self.close();
    }
}

/// What:
///  `silent_watch()` builds a watch that can never report a change.
/// Why:
///  A missing or unwatchable directory leaves the caller's bounded re-check to decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { changed: new Promise(() => {}), close: () => {} };
/// ```
fn silent_watch() -> DirectoryWatch {
    // What: Create the channel with its false value and drop the initial receiver.
    // Why:  Subscribers still see the sender while the watch lives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { promise } = Promise.withResolvers<void>();
    // ```
    let (sender, _initial_receiver) = watch::channel(false);
    // What: Wrap the sender and close flag in shared state.
    // Why:  The handle keeps the sender alive so waiters stay pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = { changed: sender, closed: false };
    // ```
    let state = Arc::new(WatchState {
        changed: sender,
        closed: AtomicBool::new(false),
    });
    return DirectoryWatch {
        state,
    };
}

/// What:
///  `run_reader(state, inotify_fd)` polls the inotify descriptor until a change or close.
/// Why:
///  The nonblocking loop sees the close flag promptly without a blocking read leak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watcher.on('change', () => resolve());
/// ```
fn run_reader(
    state: Arc<WatchState>,
    inotify_fd: rustix::fd::OwnedFd,
) {
    // What: Create the maybe-uninitialized byte buffer for inotify events.
    // Why:  The kernel fills the buffer through the rustix reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = Buffer.alloc(512);
    // ```
    let mut buffer: [MaybeUninit<u8>; WATCH_BUFFER_BYTES] =
        [MaybeUninit::uninit(); WATCH_BUFFER_BYTES];
    loop {
        if state.closed.load(Ordering::SeqCst) {
            // What: Stop when the watch was closed.
            // Why:  No later change should wake a closed watch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (closed) return;
            // ```
            return;
        }
        // What: Read pending inotify events without blocking.
        // Why:  One event is enough to report the first directory change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const event = read(fd, buffer);
        // ```
        let mut reader = inotify::Reader::new(&inotify_fd, &mut buffer);
        match reader.next() {
            Ok(_event) => {
                if !state.closed.load(Ordering::SeqCst) {
                    // What: Publish the first change to every waiter.
                    // Why:  The caller looks at the directory again.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // resolve();
                    // ```
                    let _previous: bool = state.changed.send_replace(true);
                }
                return;
            }
            Err(error) if error == Errno::WOULDBLOCK => {
                // What: Sleep one poll interval when no event is pending.
                // Why:  The close flag is checked again soon without spinning.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // idle until the next event
                // ```
                std::thread::sleep(WATCH_POLL_INTERVAL);
            }
            Err(_error) => return,
        }
    }
}

/// What:
///  `watch_directory_changes(directory)` starts watching one directory for its first change.
/// Why:
///  The kernel watch is added before return so a change after the caller's look is still seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = watchDirectoryChanges(directory);
/// ```
pub fn watch_directory_changes(directory: &str) -> DirectoryWatch {
    // What: Create the nonblocking inotify object.
    // Why:  The reader thread polls it without blocking on close.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watcher = watch(directory, { persistent: false });
    // ```
    let inotify_fd =
        match inotify::init(inotify::CreateFlags::NONBLOCK | inotify::CreateFlags::CLOEXEC) {
            Ok(found) => found,
            Err(_error) => return silent_watch(),
        };
    // What: Add the directory watch before returning to the caller.
    // Why:  A change between the caller's look and its wait must not be lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // watcher.on('change', resolve);
    // ```
    if inotify::add_watch(&inotify_fd, directory, inotify::WatchFlags::ALL_EVENTS).is_err() {
        return silent_watch();
    }
    // What: Create the watch channel with its false value.
    // Why:  The thread sets it to true on the first change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { promise, resolve } = Promise.withResolvers<void>();
    // ```
    let (sender, _initial_receiver) = watch::channel(false);
    // What: Share the channel and close flag between handle and thread.
    // Why:  close and the reader thread must see one state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = { changed: sender, closed: false };
    // ```
    let state = Arc::new(WatchState {
        changed: sender,
        closed: AtomicBool::new(false),
    });
    // What: Give the reader thread its own reference.
    // Why:  The thread outlives this function call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threadState = state;
    // ```
    let thread_state: Arc<WatchState> = Arc::clone(&state);
    // What: Start the reader thread that polls the inotify descriptor.
    // Why:  Waiting does not block the event loop or caller thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // node watch runs on its own handle
    // ```
    let started = std::thread::Builder::new()
        .name(String::from("campaign-directory-watch"))
        .spawn(move || run_reader(thread_state, inotify_fd));
    if started.is_err() {
        return silent_watch();
    }
    // What: Return the watch handle sharing the same state.
    // Why:  Its changed future and close method drive this watch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { changed: promise, close };
    // ```
    return DirectoryWatch {
        state,
    };
}
