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

/// The handle requests for changes and measured batches.
mod change_requests;
/// The real app-folder notes and writer-number lock implementation.
mod desktop_app_folder;
/// The real cache-folder implementation.
mod desktop_cache_folder;
/// Opening a library after the worker before it has stopped.
mod open_after;
/// Public request,
/// answer and failure shapes.
mod service_types;
/// The worker message loop.
mod worker;
/// What the worker tells the controller:
/// everything once,
/// then the changes.
mod worker_changes;
/// The worker handlers for changes,
/// measured batches and carry-over.
mod worker_extra;
/// The worker operations that answer requests.
mod worker_operations;
/// The two shapes of an answer's library data.
pub use self::service_types::{
    FactChanges,
    PreparedLibrary,
};

/// Closing the handle and waiting for its worker.
mod closing;
/// Path conversion helpers for the worker.
mod worker_paths;

/// What:
///     `mod before_the_cache;` declares the sibling file with what the opening asks and answers before the
///     cache is looked through.
/// Why:
///     This file stays under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as beforeTheCache from "./music_folder_library_service/before_the_cache";
/// ```
mod before_the_cache;

/// Imports the call that tells a test which question the drive is asked next.
/// What:
///     `#[cfg(test)]` compiles the import into test builds alone.
/// Why:
///     A test holds or delays one question by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { questionOfTheDrive } from "./music_folder_library_service/before_the_cache";
/// ```
#[cfg(test)]
use self::before_the_cache::question_of_the_drive;
/// Imports the three functions of that file which the opening calls.
/// What:
///     `self::before_the_cache::{..}` names items of the sibling declared by `mod`.
/// Why:
///     The opening reads as one list of steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerWithoutACache, holdsAnEntry, savedFolderIs } from "./music_folder_library_service/before_the_cache";
/// ```
use self::before_the_cache::{
    answer_without_a_cache,
    library_key_of,
    mark_of_the_library,
    prefix_below_the_library,
    saved_folder_is,
};

/// Re-export the test hooks for tests.
#[cfg(test)]
pub(crate) use self::service_types::DesktopTestHooks;
/// Re-export the public request and result shapes.
pub use self::service_types::{
    FlushResult,
    ListeningFlushResult,
    LookIntegration,
    MusicFolderEvent,
    OpenAnswer,
    OpenRequest,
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
/// Import the desktop cache folder finder and writer-number lock.
use crate::music_folder_cache::{
    find_cache_folder,
    hold_writer_number,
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
use std::time::Duration;
/// Re-export the cache identity.
pub use truepeak_core::CacheIdentity;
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
/// imports `` so music folder library service can reach the shared types and helpers it names.
use truepeak_core::music_folder_library::{
    self as shared,
    AppFolder,
    CacheFolder,
};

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
    /// Disconnected once the worker has served its last request,
    /// before it frees what it held.
    served: mpsc::Receiver<()>,
    /// The thread that dropped this handle,
    /// so a test can see the old worker was not dropped on its own caller's thread.
    #[cfg(test)]
    closed_on: Arc<Mutex<Option<thread::ThreadId>>>,
    /// How long dropping this handle waits for the worker in a test.
    #[cfg(test)]
    drop_wait: Duration,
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
        return Self::start(
            request,
            wake,
            None,
            #[cfg(test)]
            None,
        );
    }

    /// Start the worker thread and return its handle immediately.
    fn start(
        request: OpenRequest,
        wake: thread::Thread,
        previous: Option<MusicFolderLibrary>,
        #[cfg(test)] hooks: Option<Arc<DesktopTestHooks>>,
    ) -> MusicFolderLibrary {
        // A test on the plain disk waits until the worker has ended: on a busy machine that can take longer than the
        // app waits, and the next opening would then find the writer number taken and read nothing of the first one.
        // A test with a drive of its own waits as long as the app does, because that drive may never answer.
        #[cfg(test)]
        let drop_wait: Duration = if hooks.is_some() {
            SHUTDOWN_WAIT
        } else {
            monochromatic_waiting_in_tests::A_HANG
        };
        let (sender, receiver) = mpsc::channel::<Request>();
        let (events_tx, events_rx) = mpsc::channel::<MusicFolderEvent>();
        let current_work: Arc<Mutex<&'static str>> = Arc::new(Mutex::new("opening"));
        let thread_work: Arc<Mutex<&'static str>> = Arc::clone(&current_work);
        // Numbered here, in the order the folders were opened: the worker may reach its drive much later.
        let number: u64 = crate::drive_of_the_folder::number_this_opening();
        // What:     The sending end is held by the worker's thread and never sends; dropping it is the message.
        // Why:      A close waits for the requests to be served, not for a large library to be freed.
        let (serving, served) = mpsc::channel::<()>();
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
            let saved_folder_is_opened: bool = saved_folder_is(&request, &opened_canonical);
            // What:     Without a cache folder an answer with no list is sent now, and the opening goes on.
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
                let answer: OpenAnswer = answer_without_a_cache(
                    saved_folder_is_opened,
                    cache_folder.clone(),
                    held.number(),
                );
                let _ = events_tx.send(MusicFolderEvent::NoCacheFolder(answer));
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
            let opened_prefix: Vec<u8> = prefix_below_the_library(&cache_folder, &opened_canonical);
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
            let mark: Option<String> = mark_of_the_library(&cache_folder, &request.opened_folder);
            // Test seam: the mark's question is answered; no question of the drive is asked by this call.
            #[cfg(test)]
            question_of_the_drive(&hooks, "mark_was_read");
            // The record is of the chosen folder's drive, so a visit to another folder leaves it alone (D171).
            if request.saved_folder.is_none() || saved_folder_is_opened {
                drop(crate::drive_of_the_folder::remember_beside_the_opening(
                    number,
                    request.app_folder.clone(),
                    request.opened_folder.clone(),
                    mark.clone(),
                    crate::drive_of_the_folder::ThisComputer,
                ));
            }
            let library_key: PathBuf = library_key_of(mark, &cache_folder);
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
                last_listening_state: worker
                    .opened_listening_state(shared_answer.last_listening_state),
                writer_number: shared_answer.writer_number,
                damaged_start: shared_answer.damaged_start,
                newer_format: shared_answer.newer_format,
            };
            if worker
                .events
                .send(MusicFolderEvent::Opened(Ok(answer)))
                .is_err()
            {
                return;
            }
            wake.unpark();
            if let Ok(mut work) = thread_work.lock() {
                *work = "idle";
            }
            worker.run(receiver, thread_work, wake);
            // Said before `worker` is freed at the end of this block.
            drop(serving);
        });
        return MusicFolderLibrary {
            sender: Some(sender),
            join: Some(join),
            events: events_rx,
            current_work,
            served,
            #[cfg(test)]
            closed_on: Arc::new(Mutex::new(None)),
            #[cfg(test)]
            drop_wait,
        };
    }

    /// Send one request without waiting for its answer.
    fn send(
        &self,
        request: Request,
    ) -> io::Result<()> {
        let sender = match self.sender.as_ref() {
            Some(sender) => sender,
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "the music-folder handle is closed",
                ));
            }
        };
        if sender.send(request).is_err() {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "the music-folder worker stopped",
            ));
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
}

/// Sending one request to the worker thread.
#[path = "music_folder_library_service_requests.rs"]
mod requests;

/// Unit tests over real folders under the build directory's test scratch.
#[cfg(test)]
#[path = "music_folder_library_service_tests.rs"]
mod tests;
