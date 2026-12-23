//! The worker thread that owns one Android library cache and answers requests by message.
//!
//! What:
//! `MusicFolderLibraryWorker` starts one named thread that opens the shared
//! `MusicFolderLibrary` over `AndroidCacheFolder` and `AndroidAppFolder`.
//! Callers send a look and the answer arrives in a shared event queue;
//! the open answer is published once opening ends.
//! Why:
//! a document provider can hang for minutes,
//! so no main-thread call,
//! cache actor call or
//! track start may wait for the folder;
//! the provider thread hangs while playback goes on.

/// Import the shared library and its answer shapes.
use truepeak_core::music_folder_library::{
    AppFolder,
    CacheFolder,
    FlushResult,
    MusicFolderLibrary,
};
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    Level,
};
/// Import the look and report shapes.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    LookReport,
};
/// Import the I/O types.
use std::io;
/// Import the queue,
/// channel,
/// mutex,
/// condition variable and atomic pieces shared with callers.
use std::collections::VecDeque;
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    mpsc,
};
/// Import the thread join handle.
use std::thread::{
    self,
    JoinHandle,
};

/// What a worker publishes once opening finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenSlot = { ready: boolean; result?: OpenSummary | Error };
/// ```
struct OpenSlot {
    /// Whether opening finished.
    ready: bool,
    /// The opening answer or error once [ready].
    result: Option<io::Result<OpenSummary>>,
}

/// The public opening answer copied from the shared library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenSummary = { launchList: LaunchEntry[]; levels: [Uint8Array, Level][]; damagedStart: boolean; newerFormat: boolean };
/// ```
#[derive(Clone)]
pub(crate) struct OpenSummary {
    /// Sorted list the launch shows.
    pub(crate) launch_list: Vec<LaunchEntry>,
    /// Each live path carrying a level.
    pub(crate) levels: Vec<(Vec<u8>, Level)>,
    /// Whether the own facts file had a damaged start.
    pub(crate) damaged_start: bool,
    /// Whether the own facts file had a newer format.
    pub(crate) newer_format: bool,
}

/// One event the worker publishes to its caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Event =
///   | { kind: "opened"; summary?: OpenSummary; error?: string }
///   | { kind: "looked"; levels: [Uint8Array, Level][]; written: number; failureKind?: string };
/// ```
pub(crate) enum Event {
    /// Opening finished,
    /// with its answer or error.
    Opened {
        /// The opening answer when opening succeeded.
        summary: Option<OpenSummary>,
        /// The error kind when opening failed.
        error_kind: Option<io::ErrorKind>,
    },
    /// A look,
    /// takeover and flush finished.
    Looked {
        /// Levels after the look and takeover.
        levels: Vec<(Vec<u8>, Level)>,
        /// Number of records the single flush wrote.
        written: usize,
        /// Error kind when the write failed,
        /// kept in memory for the next task.
        failure_kind: Option<io::ErrorKind>,
    },
}

/// One request the worker thread serves in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { kind: "look"; look: FolderLook; day: number };
/// ```
enum Request {
    /// Apply one look,
    /// take over changed foreign files and flush once.
    Look {
        /// The walk's names,
        /// sizes and times.
        look: FolderLook,
        /// Day number for the gone rule.
        day: u32,
    },
    /// Write whatever facts are held in memory.
    Flush,
}

/// Handle onto the worker thread and its shared opening state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MusicFolderLibraryWorker {
///   sender: Sender<Request>; events: SharedEventQueue; open: SharedOpenSlot; join?: JoinHandle<()>;
///   waitEvent(): Event; look(look, day): void; flush(): void;
/// }
/// ```
pub(crate) struct MusicFolderLibraryWorker {
    /// Sender of requests to the worker thread.
    sender: mpsc::Sender<Request>,
    /// Shared opening state with its condition variable.
    open: Arc<(Mutex<OpenSlot>, Condvar)>,
    /// Events published by the worker with a condition variable.
    events: Arc<(Mutex<VecDeque<Event>>, Condvar)>,
    /// Join handle detached on drop;
    /// never joined because a provider may hang.
    _join: JoinHandle<()>,
}

/// Methods of the worker handle.
impl MusicFolderLibraryWorker {
    /// Start the worker thread with the two folder trait objects.
    pub(crate) fn start(
        cache: Box<dyn CacheFolder>,
        app: Box<dyn AppFolder>,
        identity: truepeak_core::CacheIdentity,
    ) -> MusicFolderLibraryWorker {
        let (sender, receiver) = mpsc::channel::<Request>();
        let open: Arc<(Mutex<OpenSlot>, Condvar)> = Arc::new((
            Mutex::new(OpenSlot {
                ready: false,
                result: None,
            }),
            Condvar::new(),
        ));
        let events: Arc<(Mutex<VecDeque<Event>>, Condvar)> =
            Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
        let thread_open = Arc::clone(&open);
        let thread_events = Arc::clone(&events);
        let join: JoinHandle<()> = thread::Builder::new()
            .name("music-folder-library".to_owned())
            .spawn(move || {
                let opened = MusicFolderLibrary::open(cache, app, identity);
                let slot = match &opened {
                    Ok((_, answer)) => Ok(OpenSummary {
                        launch_list: answer.launch_list.clone(),
                        levels: answer.levels.clone(),
                        damaged_start: answer.damaged_start,
                        newer_format: answer.newer_format,
                    }),
                    Err(error) => Err(io::Error::new(error.kind(), error.to_string())),
                };
                {
                    let (lock, cond) = &*thread_open;
                    let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    guard.ready = true;
                    guard.result = Some(slot);
                    cond.notify_all();
                }
                let Ok((mut library, _)) = opened else {
                    let (lock, cond) = &*thread_events;
                    let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    guard.push_back(Event::Opened {
                        summary: None,
                        error_kind: Some(io::ErrorKind::Other),
                    });
                    cond.notify_all();
                    return;
                };
                {
                    let (lock, cond) = &*thread_events;
                    let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    guard.push_back(Event::Opened {
                        summary: Some(OpenSummary {
                            launch_list: library.launch_list(),
                            levels: library.levels(),
                            damaged_start: library.damaged_start(),
                            newer_format: library.newer_format(),
                        }),
                        error_kind: None,
                    });
                    cond.notify_all();
                }
                while let Ok(request) = receiver.recv() {
                    match request {
                        Request::Look {
                            look,
                            day,
                        } => {
                            let _report: LookReport = library.apply_look(&look, day);
                            let present = look.files.clone();
                            let _ = library.take_over(&present).map_err(|error| {
                                tracing::warn!(?error, "could not take over another device's facts file");
                                error
                            });
                            let flush: FlushResult = library.flush_facts();
                            let failure_kind = match flush.failure.as_ref() {
                                Some(failure) => {
                                    tracing::warn!(
                                        kind = ?failure.error.kind(),
                                        earlier_write_worked = failure.earlier_write_worked,
                                        kept = flush.kept.len(),
                                        "music-folder facts flush failed; kept in memory for the next task"
                                    );
                                    Some(failure.error.kind())
                                }
                                None => None,
                            };
                            let (lock, cond) = &*thread_events;
                            let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            guard.push_back(Event::Looked {
                                levels: library.levels(),
                                written: flush.written.len(),
                                failure_kind,
                            });
                            cond.notify_all();
                        }
                        Request::Flush => {
                            let flush: FlushResult = library.flush_facts();
                            let failure_kind = flush.failure.as_ref().map(|failure| return failure.error.kind());
                            let (lock, cond) = &*thread_events;
                            let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            guard.push_back(Event::Looked {
                                levels: library.levels(),
                                written: flush.written.len(),
                                failure_kind,
                            });
                            cond.notify_all();
                        }
                    }
                }
            })
            .expect("music-folder library thread starts");
        return MusicFolderLibraryWorker {
            sender,
            open,
            events,
            _join: join,
        };
    }

    /// Wait for the opening answer and return it.
    pub(crate) fn wait_open(&self) -> io::Result<OpenSummary> {
        let (lock, cond) = &*self.open;
        let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while !guard.ready {
            guard = cond.wait(guard).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        return match guard.result.take() {
            Some(Ok(summary)) => Ok(summary),
            Some(Err(error)) => Err(error),
            None => Err(io::Error::other("the open answer was already taken")),
        };
    }

    /// Send one look request and return without waiting.
    pub(crate) fn send_look(
        &self,
        look: FolderLook,
        day: u32,
    ) -> io::Result<()> {
        return self
            .sender
            .send(Request::Look {
                look,
                day,
            })
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
    }

    /// Send one flush request and return without waiting.
    pub(crate) fn send_flush(&self) -> io::Result<()> {
        return self
            .sender
            .send(Request::Flush)
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
    }

    /// Wait for the next event.
    pub(crate) fn wait_event(&self) -> Option<Event> {
        let (lock, cond) = &*self.events;
        let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while guard.is_empty() {
            guard = cond.wait(guard).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        return guard.pop_front();
    }

    /// Read one event already published,
    /// if any.
    pub(crate) fn try_event(&self) -> Option<Event> {
        let (lock, cond) = &*self.events;
        let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = cond;
        return guard.pop_front();
    }
}
