//! The worker thread that owns one Android library cache and answers requests by message.
//!
//! What:
//! `MusicFolderLibraryWorker` starts one named thread that finds the folder,
//! claims it,
//! opens the shared `MusicFolderLibrary` and serves requests in the order they were sent.
//! Why:
//! a document provider can hang for minutes,
//! so no main-thread call,
//! cache actor call or
//! track start may wait for the folder;
//! the provider thread hangs while playback goes on.
//! Every method here returns at once,
//! except `wait_event`.

/// The library and its two folder traits.
use truepeak_core::music_folder_library::{
    AppFolder,
    CacheFolder,
    MusicFolderLibrary,
};
/// The walk's shape.
use truepeak_core::facts_of_a_library::FolderLook;
/// The I/O result type.
use std::io;
/// The flag that says a write was asked for.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// `Arc` shares a value between threads;
/// `mpsc` is a channel from many senders to one receiver.
use std::sync::{
    Arc,
    mpsc,
};
/// Starting a named thread.
use std::thread;
/// The answers and their queue.
use crate::music_folder_library_events::{
    Event,
    Events,
    problem_of,
};
/// The messages and the loop that serves them,
/// and the trait that answers a track's path below the opened folder.
use crate::music_folder_library_requests::{
    Measured,
    OpenedPathOf,
    Place,
    Request,
    Session,
};
/// The claim that keeps one folder to one owner,
/// and the question a waiting claim asks its caller.
use crate::music_folder_one_owner_per_folder::{
    FolderClaim,
    GiveUp,
    claim,
    wake_waiting_claims,
};

/// The two folders the library works on.
/// `Box<dyn Trait>` is "some value that implements the trait",
/// as a TS interface type.
pub(crate) type Folders = (Box<dyn CacheFolder>, Box<dyn AppFolder>);

/// Builds the two folders of one cache folder once its claim is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OpensFolders { openFolders(): Folders; }
/// ```
pub(crate) trait OpensFolders {
    /// Build the cache and app folders;
    /// the writer number is read here,
    /// after the claim.
    fn open_folders(self: Box<Self>) -> io::Result<Folders>;
}


/// What finding the folder told the owner's thread.
pub(crate) struct Located {
    /// Names the folder holding the cache;
    /// two owners with one key never work at once.
    pub(crate) folder_key: String,
    /// The opened folder's path below the folder holding the cache.
    pub(crate) opened_prefix: Vec<u8>,
    /// Builds the two folders.
    /// Run after the claim,
    /// so the writer number is the one the earlier owner left.
    pub(crate) folders: Box<dyn OpensFolders + Send>,
    /// Gives a track address's path below the opened folder.
    pub(crate) opened_path_of: Box<dyn OpenedPathOf>,
    /// What the pace of writes while measuring is timed by.
    /// The app gives the system's clock;
    /// a test gives one that stands still,
    /// so no write comes due by itself.
    pub(crate) clock: Box<dyn Fn() -> std::time::Instant + Send>,
}

/// What the handle and the thread both see.
#[derive(Default)]
struct Shared {
    /// Answers for the reading thread,
    /// and whether the owner was closed or ended.
    events: Events,
    /// Whether a measured level,
    /// a place or a flush was sent.
    write_sent: AtomicBool,
}

/// The no-longer-wanted question of the worker's shared state.
struct AbandonedWhenClosed<'a> {
    /// What the handle and the thread both see.
    shared: &'a Shared,
}

/// Answer whether the handle was closed or ended and no work is wanted.
impl GiveUp for AbandonedWhenClosed<'_> {
    fn give_up(&self) -> bool {
        return self.shared.abandoned();
    }
}

/// What the thread asks before it opens anything.
impl Shared {
    /// Closed with nothing to write:
    /// nothing needs the folder any more.
    fn abandoned(&self) -> bool {
        return self.events.is_closed() && !self.write_sent.load(Ordering::SeqCst);
    }
}

/// Ends the answers when the thread leaves,
/// by returning or by a panic.
struct EndsOnDrop {
    /// The shared state to end.
    shared: Arc<Shared>,
}

/// End the answers.
impl Drop for EndsOnDrop {
    /// Wake the reader so it does not wait for ever.
    fn drop(&mut self) {
        self.shared.events.end();
    }
}

/// Handle onto the worker thread.
pub(crate) struct MusicFolderLibraryWorker {
    /// Sender of requests to the worker thread.
    sender: mpsc::Sender<Request>,
    /// State shared with the thread.
    shared: Arc<Shared>,
}

/// Methods of the worker handle.
impl MusicFolderLibraryWorker {
    /// Start the worker thread and return at once;
    /// `load` finds the folder on that thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startWith(identity: CacheIdentity, load: () => Located): Worker
    /// ```
    pub(crate) fn start_with(
        identity: truepeak_core::CacheIdentity,
        load: impl FnOnce() -> io::Result<Located> + Send + 'static,
    ) -> MusicFolderLibraryWorker {
        let (sender, receiver) = mpsc::channel::<Request>();
        let shared: Arc<Shared> = Arc::new(Shared::default());
        // What:     `Arc::clone` makes a second reference to the same value for the thread.
        let theirs: Arc<Shared> = Arc::clone(&shared);
        // What:     `move` hands the listed values to the thread, which runs the closure.
        let spawned = thread::Builder::new()
            .name("music-folder-library".to_owned())
            .spawn(move || serve(identity, load, receiver, theirs));
        if let Err(error) = spawned {
            tracing::warn!(%error, "could not start the music folder's thread");
            shared.events.push(Event::Opened(Err(problem_of(&error, false, 0))));
            shared.events.end();
        }
        return MusicFolderLibraryWorker {
            sender,
            shared,
        };
    }

    /// Send one request unless the owner was closed.
    fn send(&self, request: Request) {
        if self.shared.events.is_closed() {
            return;
        }
        // What:     `is_err` is true when the thread is gone and nobody will receive.
        if self.sender.send(request).is_err() {
            tracing::warn!("the music folder's thread has ended; the request is dropped");
        }
    }

    /// Send one request that writes.
    fn send_write(&self, request: Request) {
        if !self.shared.events.is_closed() {
            self.shared.write_sent.store(true, Ordering::SeqCst);
        }
        self.send(request);
    }

    /// Apply one walk,
    /// take over other devices' changed files and write once.
    pub(crate) fn send_look(
        &self,
        look: FolderLook,
        day: u32,
    ) {
        self.send(Request::Look {
            look,
            day,
        });
    }

    /// Hold one measured level for the next flush.
    /// The cache actor and JNI both call this with what they have in hand.
    pub(crate) fn record_measured(&self, measured: Measured) {
        self.send_write(Request::Record(measured));
    }

    /// Write the last track and position.
    pub(crate) fn write_listening_state(&self, place: Place) {
        self.send_write(Request::Listen(place));
    }

    /// Write whatever waits.
    pub(crate) fn send_flush(&self) {
        self.send_write(Request::Flush);
    }

    /// Close:
    /// the reader gets `None` at once,
    /// later calls do nothing,
    /// and the thread writes what waits and ends.
    pub(crate) fn close(&self) {
        if self.shared.events.is_closed() {
            return;
        }
        self.shared.events.close();
        // The thread may be gone already, which needs no answer.
        let _ = self.sender.send(Request::Close);
        wake_waiting_claims();
    }

    /// Wait until the thread ended,
    /// so a test can read what it wrote.
    #[cfg(test)]
    pub(crate) fn wait_until_ended(&self) {
        self.shared.events.wait_until_ended();
    }

    /// Wait for the next answer,
    /// or `None` when none can come.
    pub(crate) fn wait_event(&self) -> Option<Event> {
        return self.shared.events.wait();
    }
}

/// The owner thread's whole life.
fn serve(
    identity: truepeak_core::CacheIdentity,
    load: impl FnOnce() -> io::Result<Located>,
    receiver: mpsc::Receiver<Request>,
    shared: Arc<Shared>,
) {
    // What:     A value whose only job is its `Drop`; it lives to the end of this function.
    let _ends: EndsOnDrop = EndsOnDrop { shared: Arc::clone(&shared) };
    if shared.abandoned() {
        return;
    }
    // What:     `let ... else` leaves the function when the pattern does not match.
    let located: Located = match load() {
        Ok(located) => located,
        Err(error) => {
            shared.events.push(Event::Opened(Err(problem_of(&error, false, 0))));
            return;
        }
    };
    let held: Option<FolderClaim> = claim(
        &located.folder_key,
        AbandonedWhenClosed {
            shared: &shared,
        },
    );
    if held.is_none() {
        return;
    }
    // What:     `Instant::now()` reads a clock that only goes forward, like `performance.now()`.
    // Why:      A start waits for this read, so the log says how long it took.
    let began: std::time::Instant = std::time::Instant::now();
    // What:     `match` opens the library from the two folders, or passes the folder error on unchanged.
    // Why:      The two folders must be built before the library that writes through them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = (() => { const [cache, app] = located.folders.openFolders(); return openLibrary(cache, app, identity); })();
    // ```
    let opened = match located.folders.open_folders() {
        Ok((cache, app)) => MusicFolderLibrary::open(cache, app, identity),
        Err(error) => Err(error),
    };
    // `mut` lets the next step change the library.
    let mut library: MusicFolderLibrary = match opened {
        Ok((library, _)) => library,
        Err(error) => {
            shared.events.push(Event::Opened(Err(problem_of(&error, false, 0))));
            return;
        }
    };
    library.set_clock(located.clock);
    let mut session: Session = Session::new(library, located.opened_prefix, located.opened_path_of);
    let read_ms: u128 = began.elapsed().as_millis();
    // What:     `session.summary()` copies the rows out of the library for the answer.
    let summary = session.summary();
    tracing::info!(
        tracks = summary.launch_list.len(),
        read_ms,
        summary_ms = began.elapsed().as_millis() - read_ms,
        "read the music folder's file"
    );
    shared.events.push(Event::Opened(Ok(summary)));
    session.run(&receiver, &shared.events);
}
