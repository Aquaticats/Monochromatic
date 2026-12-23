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
/// Import the launch entry and level shapes.
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    Level,
};
/// Import the look and report shapes.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    LookReport,
    ObservedFile,
};
/// Import the I/O types.
use std::io;
/// Import the queue,
/// channel,
/// mutex,
/// condition variable and atomic pieces shared with callers.
use std::collections::VecDeque;
/// Import the shared synchronization primitives.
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
/// Import the path translation between the opened folder and the cache root.
use crate::music_folder_paths::{
    to_cache_path,
    to_opened_path,
};
/// Import the opened-folder answer views.
use crate::music_folder_library_worker_views::{
    open_summary_from_library,
    opened_fact_paths,
    opened_levels,
};
/// Import the test opening view.
#[cfg(test)]
use crate::music_folder_library_worker_views::open_summary;

/// What a worker publishes once opening finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenSlot = { ready: boolean; result?: OpenSummary | Error };
/// ```
#[cfg(test)]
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
#[derive(Clone, Debug)]
pub(crate) struct OpenSummary {
    /// Sorted list the launch shows,
    /// with paths below the opened folder.
    pub(crate) launch_list: Vec<LaunchEntry>,
    /// Each live path carrying a level,
    /// with paths below the opened folder.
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
///   | { kind: "opened"; summary?: OpenSummary; errorKind?: string }
///   | { kind: "looked"; levels: [Uint8Array, Level][]; changed: Uint8Array[];
///       written: number; failureKind?: string; kept: Uint8Array[] };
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
        /// Levels below the opened folder after the look and takeover.
        levels: Vec<(Vec<u8>, Level)>,
        /// Paths below the opened folder whose old level must leave the table.
        changed: Vec<Vec<u8>>,
        /// Number of records the single flush wrote.
        written: usize,
        /// Error kind when the write failed,
        /// kept in memory for the next task.
        failure_kind: Option<io::ErrorKind>,
        /// Paths below the opened folder of records the failed flush kept.
        kept: Vec<Vec<u8>>,
    },
}

/// One request the worker thread serves in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { kind: "look"; look: FolderLook; day: number } | { kind: "flush" };
/// ```
enum Request {
    /// Apply one look,
    /// take over changed foreign files and flush once.
    Look {
        /// The walk's names,
        /// sizes and times below the opened folder.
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
    #[cfg(test)]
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
    #[cfg(test)]
    pub(crate) fn start(
        cache: Box<dyn CacheFolder>,
        app: Box<dyn AppFolder>,
        identity: truepeak_core::CacheIdentity,
        opened_prefix: Vec<u8>,
    ) -> MusicFolderLibraryWorker {
        return Self::start_with(identity, opened_prefix, move || return Ok((cache, app)));
    }

    /// Start the worker thread and let it build the two folder traits on that thread.
    /// Why:
    /// Android reads its writer number through a provider call that may hang,
    /// so that call must run on this worker and never on the caller's thread.
    pub(crate) fn start_with<L>(
        identity: truepeak_core::CacheIdentity,
        opened_prefix: Vec<u8>,
        load: L,
    ) -> MusicFolderLibraryWorker
    where
        L: FnOnce() -> io::Result<(Box<dyn CacheFolder>, Box<dyn AppFolder>)> + Send + 'static,
    {
        let (sender, receiver) = mpsc::channel::<Request>();
        #[cfg(test)]
        let open: Arc<(Mutex<OpenSlot>, Condvar)> = Arc::new((
            Mutex::new(OpenSlot {
                ready: false,
                result: None,
            }),
            Condvar::new(),
        ));
        let events: Arc<(Mutex<VecDeque<Event>>, Condvar)> =
            Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
        #[cfg(test)]
        let thread_open = Arc::clone(&open);
        let thread_events = Arc::clone(&events);
        let join: JoinHandle<()> = thread::Builder::new()
            .name("music-folder-library".to_owned())
            .spawn(move || {
                let opened = load().and_then(|(cache, app)| {
                    return MusicFolderLibrary::open(cache, app, identity);
                });
                let error_kind = match &opened {
                    Ok(_) => None,
                    Err(error) => Some(error.kind()),
                };
                #[cfg(test)]
                {
                    let slot = match &opened {
                        Ok((_, answer)) => Ok(open_summary(answer, &opened_prefix)),
                        Err(error) => Err(io::Error::new(error.kind(), error.to_string())),
                    };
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
                        error_kind,
                    });
                    cond.notify_all();
                    return;
                };
                {
                    let (lock, cond) = &*thread_events;
                    let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    guard.push_back(Event::Opened {
                        summary: Some(open_summary_from_library(&library, &opened_prefix)),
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
                            let cache_look = FolderLook {
                                opened_folder: opened_prefix.clone(),
                                files: look
                                    .files
                                    .iter()
                                    .map(|file| return ObservedFile {
                                        path: to_cache_path(&opened_prefix, &file.path),
                                        size: file.size,
                                        time_nanos: file.time_nanos,
                                    })
                                    .collect(),
                                ended_without_error: look.ended_without_error,
                            };
                            let report: LookReport = library.apply_look(&cache_look, day);
                            let present = cache_look.files.clone();
                            if let Err(error) = library.take_over(&present) {
                                tracing::warn!(?error, "could not take over another device's facts file");
                            }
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
                            let mut changed: Vec<Vec<u8>> = Vec::new();
                            for path in report.changed.iter().chain(report.dropped.iter()) {
                                if let Some(opened_path) = to_opened_path(&opened_prefix, path) {
                                    changed.push(opened_path);
                                }
                            }
                            let (lock, cond) = &*thread_events;
                            let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            guard.push_back(Event::Looked {
                                levels: opened_levels(&opened_prefix, library.levels()),
                                changed,
                                written: flush.written.len(),
                                failure_kind,
                                kept: opened_fact_paths(&opened_prefix, &flush.kept),
                            });
                            cond.notify_all();
                        }
                        Request::Flush => {
                            let flush: FlushResult = library.flush_facts();
                            let failure_kind = flush.failure.as_ref().map(|failure| return failure.error.kind());
                            let (lock, cond) = &*thread_events;
                            let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            guard.push_back(Event::Looked {
                                levels: opened_levels(&opened_prefix, library.levels()),
                                changed: Vec::new(),
                                written: flush.written.len(),
                                failure_kind,
                                kept: opened_fact_paths(&opened_prefix, &flush.kept),
                            });
                            cond.notify_all();
                        }
                    }
                }
            })
            .expect("music-folder library thread starts");
        return MusicFolderLibraryWorker {
            sender,
            #[cfg(test)]
            open,
            events,
            _join: join,
        };
    }

    /// Wait for the opening answer and return it.
    #[cfg(test)]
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
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
    }

    /// Send one flush request and return without waiting.
    pub(crate) fn send_flush(&self) -> io::Result<()> {
        return self
            .sender
            .send(Request::Flush)
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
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
        let (lock, _cond) = &*self.events;
        let mut guard = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        return guard.pop_front();
    }
}
