//! The desktop app's worker thread over the shared music-folder library cache.
//!
//! What:
//! `MusicFolderLibrary` owns a thread that implements the shared folder traits on real paths,
//! joins them with `cache_folder_for`,
//! `hold_writer_number` and `folder_write_failure`,
//! and answers messages from the controller,
//! engine and window by sending events back.
//! Why:
//! every disk operation runs on this owned worker and never on the caller's thread,
//! a hung folder therefore never stops playback,
//! and the shared rules live in `truepeak_core` for Android to use as well.

/// The real cache-folder implementation.
mod desktop_cache_folder;
/// The real app-folder notes and writer-number lock implementation.
mod desktop_app_folder;
/// Public request,
/// answer and failure shapes.
mod service_types;
/// The worker message loop.
mod worker;
/// Opening a library after the worker before it has stopped.
mod open_after;
/// The worker operations that answer requests.
mod worker_operations;
/// The worker handlers for changes,
/// measured batches and carry-over.
mod worker_extra;
/// The handle requests for changes and measured batches.
mod change_requests;
/// What the worker tells the controller:
/// everything once,
/// then the changes.
mod worker_changes;
/// The two shapes of an answer's library data.
pub use self::service_types::{FactChanges, PreparedLibrary};

/// Closing the handle and waiting for its worker.
mod closing;
/// Path conversion helpers for the worker.
mod worker_paths;

/// Re-export the cache identity.
pub use truepeak_core::CacheIdentity;
/// Re-export the public request and result shapes.
pub use self::service_types::{
    FlushResult,
    ListeningFlushResult,
    LookIntegration,
    MusicFolderEvent,
    OpenAnswer,
    OpenRequest,
};
/// Re-export the test hooks for tests.
#[cfg(test)]
pub(crate) use self::service_types::DesktopTestHooks;
/// Import the desktop cache folder finder and writer-number lock.
use crate::music_folder_cache::{
    find_cache_folder,
    hold_writer_number,
};
/// What:
/// imports `` so music folder library service can reach the shared types and helpers it names.
use truepeak_core::music_folder_library::{
    self as shared,
    AppFolder,
    CacheFolder,
};
/// What:
/// imports `truepeak_core::Decision` so music folder library service can reach the shared types and helpers it names.
use truepeak_core::Decision;
/// What:
/// imports `truepeak_core::appended_records::ListeningState` so music folder library service can reach the shared types and helpers it names.
use truepeak_core::appended_records::ListeningState;
/// What:
/// imports `` so music folder library service can reach the shared types and helpers it names.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};
/// What:
/// imports `std::io` so music folder library service can reach the shared types and helpers it names.
use std::io;
/// What:
/// imports `std::path::PathBuf` so music folder library service can reach the shared types and helpers it names.
use std::path::PathBuf;
/// What:
/// imports `std::sync::mpsc` so music folder library service can reach the shared types and helpers it names.
use std::sync::mpsc;
/// What:
/// imports `` so music folder library service can reach the shared types and helpers it names.
use std::sync::{
    Arc,
    Mutex,
};
/// What:
/// imports `` so music folder library service can reach the shared types and helpers it names.
use std::thread::{
    self,
    JoinHandle,
};
/// What:
/// imports `` so music folder library service can reach the shared types and helpers it names.
use std::time::{
    Duration,
};
/// What:
/// imports `self::worker::Request` so music folder library service can reach the shared types and helpers it names.
use self::worker::Request;
/// What:
/// imports `self::worker_operations::Worker` so music folder library service can reach the shared types and helpers it names.
use self::worker_operations::Worker;
/// Re-export the two path conversion helpers the controller uses.
pub(crate) use self::worker_paths::{
    path_below_root,
    path_from_below_root,
};

/// What:
///     `fn holds_an_entry(folder: &Path) -> bool` asks for the first entry of a folder.
/// Why:
///     Only a folder with something in it is given a mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAnEntry = (folder: string): boolean => opendirSync(folder).readSync() !== null;
/// ```
fn holds_an_entry(folder: &std::path::Path) -> bool {
    // What:     `match` picks by the outcome of listing; `Ok` carries the entries and `Err` the failure.
    //           `next().is_some()` asks for one entry.
    // Why:      A folder that cannot be listed gets no mark.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return opendirSync(folder).readSync() !== null; } catch { return false; }
    // ```
    match std::fs::read_dir(folder) {
        Ok(mut entries) => return entries.next().is_some(),
        Err(_) => return false,
    }
}

/// What:
///     `fn question_of_the_drive(hooks: &Option<Arc<DesktopTestHooks>>, question: &str)` calls a test's
///     folder callback with the name of the question the worker is about to ask.
///     `#[cfg(test)]` compiles it into test builds alone.
/// Why:
///     A test holds or delays one question of a slow drive by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questionOfTheDrive = (hooks: Hooks | undefined, question: string) => hooks?.onCacheOperation?.(question);
/// ```
#[cfg(test)]
fn question_of_the_drive(hooks: &Option<Arc<DesktopTestHooks>>, question: &str) {
    // Both `Some` patterns must hold before the callback, lent by `&`, is called.
    if let Some(present) = hooks
        && let Some(callback) = &present.on_cache_operation
    {
        callback(question);
    }
}

/// How long dropping the handle waits for the worker before leaving it running.
/// Why:
/// the owner's brief lets quitting wait only for a bounded time and asks the log to say what was left.
const SHUTDOWN_WAIT: Duration = Duration::from_millis(250);

/// How often the bounded drop checks whether the worker stopped.
/// Why:
/// a short poll keeps quitting responsive without a busy loop.
const SHUTDOWN_POLL: Duration = Duration::from_millis(5);

/// The open desktop library handle owning its worker thread.
pub struct MusicFolderLibrary {
    /// Sender of messages to the worker thread.
    sender: Option<mpsc::Sender<Request>>,
    /// The worker thread joined when the handle drops,
    /// within the bounded wait.
    join: Option<JoinHandle<()>>,
    /// Events the worker sent back for the caller to handle.
    events: mpsc::Receiver<MusicFolderEvent>,
    /// The operation the worker is doing now or last did.
    current_work: Arc<Mutex<&'static str>>,
}

/// Methods of the desktop library handle.
impl MusicFolderLibrary {
    /// What:
    /// `pub fn open(request: OpenRequest, wake: thread::Thread) -> MusicFolderLibrary`
    /// starts the worker thread and returns at once;
    /// the opening answer arrives as `MusicFolderEvent::Opened`.
    /// Why:
    /// no call of the controller,
    /// engine or window may wait for a slow cache folder.
    pub fn open(
        request: OpenRequest,
        wake: thread::Thread,
    ) -> MusicFolderLibrary {
        return Self::start(request, wake, None, #[cfg(test)] None);
    }

    /// Start the worker thread and return its handle immediately.
    fn start(
        request: OpenRequest,
        wake: thread::Thread,
        previous: Option<MusicFolderLibrary>,
        #[cfg(test)] hooks: Option<Arc<DesktopTestHooks>>,
    ) -> MusicFolderLibrary {
        let (sender, receiver) = mpsc::channel::<Request>();
        let (events_tx, events_rx) = mpsc::channel::<MusicFolderEvent>();
        let current_work: Arc<Mutex<&'static str>> = Arc::new(Mutex::new("opening"));
        let thread_work: Arc<Mutex<&'static str>> = Arc::clone(&current_work);
        // Numbered here, in the order the folders were opened: the worker may reach its drive much later.
        let number: u64 = crate::drive_of_the_folder::number_this_opening();
        let join: JoinHandle<()> = thread::spawn(move || {
            // The worker before this one is stopped here, not on the controller's thread.
            drop(previous);
            // Test seam: tell a test that the drive is about to be asked where the cache folder is.
            #[cfg(test)]
            question_of_the_drive(&hooks, "find_cache_folder");
            let found = match find_cache_folder(&request.opened_folder, &request.home_folder) {
                Ok(looked_up) => looked_up,
                Err(error) => {
                    let _ = events_tx.send(MusicFolderEvent::Opened(Err(error)));
                    wake.unpark();
                    return;
                }
            };
            let held = match hold_writer_number(&request.app_folder) {
                Ok(held) => held,
                Err(error) => {
                    let _ = events_tx.send(MusicFolderEvent::Opened(Err(error)));
                    wake.unpark();
                    return;
                }
            };
            // What:     `found.cache_folder` and `found.opened_canonical` move the two paths out of the record.
            // Why:      The lookup resolved the opened folder already, so the drive is not asked for it again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const { cacheFolder, openedCanonical, mayExist } = found;
            // ```
            let cache_folder: PathBuf = found.cache_folder;
            let opened_canonical: PathBuf = found.opened_canonical;
            // Both sides are resolved here, on the worker, because resolving asks the drive.
            // A saved folder spelled as the opened one is the same folder, and nobody is asked.
            let saved_folder_is_opened: bool = match request.saved_folder.as_ref() {
                Some(saved) => {
                    *saved == request.opened_folder
                        || *saved == opened_canonical
                        || matches!(std::fs::canonicalize(saved), Ok(resolved) if resolved == opened_canonical)
                }
                None => false,
            };
            // What:     Without a cache folder an answer with no list is sent now, and the opening goes on.
            //           `PreparedLibrary::default()` is the empty library; `None` is no listening state.
            // Why:      There is nothing to read, so the walk of the folder must not wait while the mark is written
            //           and the cache is looked through. What the walk and the player report meanwhile waits in the
            //           request channel and is written when the opening ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!mayExist) events.send({ kind: "noCacheFolder", answer: emptyAnswer });
            // ```
            if !found.may_exist {
                tracing::debug!(folder = %request.opened_folder.display(), "no cache folder yet; the walk goes ahead of making it");
                let _ = events_tx.send(MusicFolderEvent::NoCacheFolder(OpenAnswer {
                    saved_folder_is_opened,
                    cache_folder: cache_folder.clone(),
                    library: PreparedLibrary::default(),
                    last_listening_state: None,
                    writer_number: held.number(),
                    damaged_start: false,
                    newer_format: false,
                }));
                wake.unpark();
            }
            let mut folder = desktop_cache_folder::DesktopCacheFolder {
                cache_folder: cache_folder.clone(),
                opened_folder: request.opened_folder.clone(),
                listing_ahead: Mutex::new(None),
                #[cfg(test)]
                hooks: hooks.clone(),
            };
            // What:     `list_ahead` starts listing the cache folder on a thread of its own.
            //           It takes `&mut folder`, a loan that may change the value.
            // Why:      The listing and the library's mark do not depend on each other, so a kept list
            //           does not wait for one and then the other. A folder that is not there needs no listing ahead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (mayExist) folder.listingAhead = listFolder(cacheFolder);
            // ```
            if found.may_exist {
                folder.list_ahead();
            }
            let cache_root: PathBuf = match cache_folder.parent() {
                Some(parent) => PathBuf::from(parent),
                None => opened_canonical.clone(),
            };
            let opened_prefix: Vec<u8> = path_below_root(&cache_root, &opened_canonical)
                .unwrap_or_default();
            // What:     `ensure_mark` gives the library's mark, writing it when the folder has none and can be written.
            //           The drive is learnt on a thread of its own, so the opening goes on at once.
            // Why:      The next start recognizes the folder wherever its drive is mounted.
            // In TS you'd write (pseudocode):
            // ```ts
            // const mark = ensureMark(cacheFolder); rememberBesideTheOpening(appFolder, folder, mark);
            // ```
            // An empty folder is left empty: it is no library yet,
            // and it may be what an unplugged drive left at its mount point.
            // Test seam: the next question reads the library's mark.
            #[cfg(test)]
            question_of_the_drive(&hooks, "read_mark");
            let mark: Option<String> = if cache_folder.is_dir() || holds_an_entry(&request.opened_folder) {
                crate::drive_of_the_folder::ensure_mark(&cache_folder)
            } else {
                None
            };
            drop(crate::drive_of_the_folder::remember_beside_the_opening(
                number,
                request.app_folder.clone(),
                request.opened_folder.clone(),
                mark.clone(),
                crate::drive_of_the_folder::ThisComputer,
            ));
            // What:     The name under which this computer keeps what it last wrote into the library.
            //           `match` picks the mark when there is one.
            // Why:      A drive under another path stays the same library, so its writer number and facts file stay.
            // In TS you'd write (pseudocode):
            // ```ts
            // const libraryKey = mark ? `library-mark-${mark}` : cacheFolder;
            // ```
            let library_key: PathBuf = match mark {
                Some(text) => PathBuf::from(format!("library-mark-{text}")),
                None => cache_folder.clone(),
            };
            let app = desktop_app_folder::DesktopAppFolder {
                app_folder: request.app_folder.clone(),
                library_key,
                path_key: cache_folder.clone(),
                held,
            };
            let opened = shared::MusicFolderLibrary::open(
                Box::new(folder) as Box<dyn CacheFolder>,
                Box::new(app) as Box<dyn AppFolder>,
                request.identity,
            );
            let (library, shared_answer) = match opened {
                Ok(opened_library) => opened_library,
                Err(error) => {
                    let _ = events_tx.send(MusicFolderEvent::Opened(Err(error)));
                    wake.unpark();
                    return;
                }
            };
            let mut worker = Worker {
                library,
                cache_folder,
                opened_folder: request.opened_folder,
                opened_prefix,
                events: events_tx,
                touched: std::collections::BTreeSet::new(),
                kept_told: 0,
            };
            let entries = worker.opened_entries(shared_answer.launch_list);
            let answer = OpenAnswer {
                saved_folder_is_opened,
                cache_folder: worker.cache_folder.clone(),
                library: worker.prepare(entries),
                last_listening_state: worker.opened_listening_state(shared_answer.last_listening_state),
                writer_number: shared_answer.writer_number,
                damaged_start: shared_answer.damaged_start,
                newer_format: shared_answer.newer_format,
            };
            if worker.events.send(MusicFolderEvent::Opened(Ok(answer))).is_err() {
                return;
            }
            wake.unpark();
            if let Ok(mut work) = thread_work.lock() {
                *work = "idle";
            }
            worker.run(receiver, thread_work, wake);
        });
        return MusicFolderLibrary {
            sender: Some(sender),
            join: Some(join),
            events: events_rx,
            current_work,
        };
    }

    /// Send one request without waiting for its answer.
    fn send(
        &self,
        request: Request,
    ) -> io::Result<()> {
        let sender = match self.sender.as_ref() {
            Some(sender) => sender,
            None => return Err(io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder handle is closed")),
        };
        if sender.send(request).is_err() {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
        }
        return Ok(());
    }

    /// Drain every event that already arrived from the worker.
    pub fn take_events(&self) -> Vec<MusicFolderEvent> {
        let mut events: Vec<MusicFolderEvent> = Vec::new();
        loop {
            match self.events.try_recv() {
                Ok(event) => events.push(event),
                Err(_) => break,
            }
        }
        return events;
    }

    /// Apply one folder look on the worker without takeover or flush.
    pub fn apply_look(
        &self,
        look: FolderLook,
        day: u32,
    ) -> io::Result<()> {
        return self.send(Request::ApplyLook {
            look,
            day,
        });
    }

    /// Apply the look after a start,
    /// take over changed other files and flush once.
    pub fn look(
        &self,
        look: FolderLook,
        day: u32,
    ) -> io::Result<()> {
        return self.look_leaving(look, Vec::new(), day);
    }

    /// As `look`,
    /// where the files at or below `unread` (relative to the opened folder) could not be read,
    /// so none of them counts as gone.
    pub fn look_leaving(
        &self,
        look: FolderLook,
        unread: Vec<Vec<u8>>,
        day: u32,
    ) -> io::Result<()> {
        return self.send(Request::Look {
            look,
            unread,
            day,
        });
    }

    /// Record one measured level on the worker.
    pub fn record_measurement(
        &self,
        file: ObservedFile,
        decision: Decision,
        content_id: Option<u128>,
    ) -> io::Result<()> {
        return self.send(Request::RecordMeasurement {
            file,
            decision,
            content_id,
        });
    }

    /// Read other devices' changed facts files on the worker.
    pub fn take_over(
        &self,
        present: Vec<ObservedFile>,
    ) -> io::Result<()> {
        return self.send(Request::TakeOver {
            present,
        });
    }

    /// Write every held fact change on the worker.
    pub fn flush_facts(&self) -> io::Result<()> {
        return self.send(Request::FlushFacts);
    }

    /// Write one last track and position on the worker.
    pub fn write_listening_state(
        &self,
        state: ListeningState,
    ) -> io::Result<()> {
        return self.send(Request::WriteListening {
            state,
        });
    }

    /// Ask the worker for the current launch list;
    /// the answer arrives as an event.
    pub fn launch_list(&self) -> io::Result<()> {
        return self.send(Request::LaunchList);
    }

    /// Ask the worker for the current levels;
    /// the answer arrives as an event.
    pub fn levels(&self) -> io::Result<()> {
        return self.send(Request::Levels);
    }

    /// Ask the worker for this device's last listening state;
    /// the answer arrives as an event.
    pub fn last_listening_state(&self) -> io::Result<()> {
        return self.send(Request::LastListening);
    }

    /// Ask the worker for the writer number;
    /// the answer arrives as an event.
    pub fn writer_number(&self) -> io::Result<()> {
        return self.send(Request::WriterNumber);
    }
}

/// Unit tests over real folders under the build directory's test scratch.
#[cfg(test)]
#[path = "music_folder_library_service_tests.rs"]
mod tests;
