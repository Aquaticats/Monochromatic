//! The desktop app's worker thread over the shared music-folder library cache.
//!
//! What:
//! `MusicFolderLibrary` owns a thread that implements the shared folder traits on real paths,
//! joins them with `cache_folder_for`,
//! `hold_writer_number` and `folder_write_failure`,
//! and answers messages from the controller,
//! engine and window.
//! Why:
//! every disk operation runs on this owned worker and never on the caller's thread,
//! while the shared rules live in `truepeak_core` for Android to use as well.

/// The real cache-folder implementation.
mod desktop_cache_folder;
/// The real app-folder notes and writer-number lock implementation.
mod desktop_app_folder;
/// Public request,
/// answer and failure shapes.
mod service_types;
/// The worker message loop.
mod worker;

/// Re-export the shared measurement shape.
pub use truepeak_core::music_folder_library::Measurement;
/// Re-export the cache identity.
pub use truepeak_core::CacheIdentity;
/// Re-export the public request and result shapes.
pub use self::service_types::{
    FlushResult,
    ListeningFlushResult,
    OpenAnswer,
    OpenRequest,
};
/// Re-export the test hooks for tests.
#[cfg(test)]
pub(crate) use self::service_types::DesktopTestHooks;
/// Import the desktop cache folder finder and writer-number lock.
use crate::music_folder_cache::{
    cache_folder_for,
    hold_writer_number,
};
use truepeak_core::music_folder_library::{
    self as shared,
    AppFolder,
    CacheFolder,
};
use truepeak_core::Decision;
use truepeak_core::appended_records::{
    ListeningState,
    TrackFact,
};
use truepeak_core::facts_of_a_library::{
    FolderLook,
    LaunchEntry,
    Level,
    LookReport,
    ObservedFile,
    TakeOverReport,
};
use std::io;
use std::sync::mpsc;
use std::thread::JoinHandle;
use self::worker::{
    Request,
    Worker,
};

/// The open desktop library handle owning its worker thread.
pub struct MusicFolderLibrary {
    /// Sender of messages to the worker thread.
    sender: Option<mpsc::Sender<Request>>,
    /// The worker thread joined when the handle drops.
    join: Option<JoinHandle<()>>,
}

/// Methods of the desktop library handle.
impl MusicFolderLibrary {
    /// What:
    /// `pub fn open(request: OpenRequest) -> io::Result<(MusicFolderLibrary, OpenAnswer)>`
    /// starts the worker thread,
    /// finds the cache folder,
    /// holds a writer number and reads the own two files.
    /// Why:
    /// the launch answer is ready before the window draws,
    /// and every disk step happened on the owned thread.
    pub fn open(request: OpenRequest) -> io::Result<(MusicFolderLibrary, OpenAnswer)> {
        return Self::start(request, #[cfg(test)] None);
    }

    /// Test constructor with callbacks run on the worker thread.
    #[cfg(test)]
    pub(crate) fn open_with_hooks(
        request: OpenRequest,
        hooks: std::sync::Arc<DesktopTestHooks>,
    ) -> io::Result<(MusicFolderLibrary, OpenAnswer)> {
        return Self::start(request, Some(hooks));
    }

    /// Start the worker thread and wait for its open answer.
    fn start(
        request: OpenRequest,
        #[cfg(test)] hooks: Option<std::sync::Arc<DesktopTestHooks>>,
    ) -> io::Result<(MusicFolderLibrary, OpenAnswer)> {
        let (sender, receiver) = mpsc::channel::<Request>();
        let (answer_tx, answer_rx) = mpsc::sync_channel::<io::Result<OpenAnswer>>(1);
        let join = std::thread::spawn(move || {
            let cache_folder = match cache_folder_for(&request.opened_folder, &request.home_folder) {
                Ok(folder) => folder,
                Err(error) => {
                    let _ = answer_tx.send(Err(error));
                    return;
                }
            };
            let held = match hold_writer_number(&request.app_folder) {
                Ok(held) => held,
                Err(error) => {
                    let _ = answer_tx.send(Err(error));
                    return;
                }
            };
            let folder = desktop_cache_folder::DesktopCacheFolder {
                cache_folder: cache_folder.clone(),
                opened_folder: request.opened_folder.clone(),
                #[cfg(test)]
                hooks,
            };
            let app = desktop_app_folder::DesktopAppFolder {
                app_folder: request.app_folder.clone(),
                library_key: cache_folder.clone(),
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
                    let _ = answer_tx.send(Err(error));
                    return;
                }
            };
            let answer = OpenAnswer {
                cache_folder: cache_folder.clone(),
                launch_list: shared_answer.launch_list,
                levels: shared_answer.levels,
                last_listening_state: shared_answer.last_listening_state,
                writer_number: shared_answer.writer_number,
                damaged_start: shared_answer.damaged_start,
                newer_format: shared_answer.newer_format,
            };
            if answer_tx.send(Ok(answer)).is_err() {
                return;
            }
            let mut worker = Worker {
                library,
                cache_folder,
                opened_folder: request.opened_folder,
            };
            worker.run(receiver);
        });
        let answer = match answer_rx.recv() {
            Ok(Ok(answer)) => answer,
            Ok(Err(error)) => {
                let _ = join.join();
                return Err(error);
            }
            Err(_) => {
                let _ = join.join();
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "the music-folder worker stopped before opening",
                ));
            }
        };
        return Ok((
            MusicFolderLibrary {
                sender: Some(sender),
                join: Some(join),
            },
            answer,
        ));
    }

    /// Send one request and wait for its answer.
    fn ask<T>(
        &self,
        build: impl FnOnce(mpsc::SyncSender<T>) -> Request,
        _: T,
    ) -> io::Result<T> {
        let (tx, rx) = mpsc::sync_channel::<T>(1);
        let sender = self.sender.as_ref().ok_or_else(|| {
            return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder handle is closed");
        })?;
        sender
            .send(build(tx))
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"))?;
        return rx
            .recv()
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
    }

    /// Apply one folder look on the worker.
    pub fn apply_look(
        &self,
        look: FolderLook,
        day: u32,
    ) -> io::Result<LookReport> {
        return self.ask(
            |reply| return Request::ApplyLook {
                look,
                day,
                reply,
            },
            Ok(LookReport::default()) as io::Result<LookReport>,
        )?;
    }

    /// Record one measured level on the worker.
    pub fn record_measurement(
        &self,
        file: ObservedFile,
        decision: Decision,
        content_id: Option<u128>,
    ) -> io::Result<Option<TrackFact>> {
        return self.ask(
            |reply| return Request::RecordMeasurement {
                file,
                decision,
                content_id,
                reply,
            },
            Ok(None) as io::Result<Option<TrackFact>>,
        )?;
    }

    /// Read other devices' changed facts files on the worker.
    pub fn take_over(
        &self,
        present: Vec<ObservedFile>,
    ) -> io::Result<TakeOverReport> {
        return self.ask(
            |reply| return Request::TakeOver {
                present,
                reply,
            },
            Ok(TakeOverReport::default()) as io::Result<TakeOverReport>,
        )?;
    }

    /// Write every held fact change on the worker.
    pub fn flush_facts(&self) -> io::Result<FlushResult> {
        let (tx, rx) = mpsc::sync_channel::<FlushResult>(1);
        let sender = self.sender.as_ref().ok_or_else(|| {
            return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder handle is closed");
        })?;
        sender
            .send(Request::FlushFacts {
                reply: tx,
            })
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"))?;
        return rx
            .recv()
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
    }

    /// Write one last track and position on the worker.
    pub fn write_listening_state(
        &self,
        state: ListeningState,
    ) -> io::Result<ListeningFlushResult> {
        let (tx, rx) = mpsc::sync_channel::<ListeningFlushResult>(1);
        let sender = self.sender.as_ref().ok_or_else(|| {
            return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder handle is closed");
        })?;
        sender
            .send(Request::WriteListening {
                state,
                reply: tx,
            })
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"))?;
        return rx
            .recv()
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
    }

    /// Queue private-cache levels and attempt one facts flush on the worker.
    pub fn carry_over_private_levels(
        &self,
        levels: Vec<Measurement>,
    ) -> io::Result<FlushResult> {
        let (tx, rx) = mpsc::sync_channel::<FlushResult>(1);
        let sender = self.sender.as_ref().ok_or_else(|| {
            return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder handle is closed");
        })?;
        sender
            .send(Request::CarryOver {
                levels,
                reply: tx,
            })
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"))?;
        return rx
            .recv()
            .map_err(|_| return io::Error::new(io::ErrorKind::BrokenPipe, "the music-folder worker stopped"));
    }

    /// Read the current launch list from the worker.
    pub fn launch_list(&self) -> io::Result<Vec<LaunchEntry>> {
        return self.ask(
            |reply| return Request::LaunchList {
                reply,
            },
            Vec::new(),
        );
    }

    /// Read the current levels from the worker.
    pub fn levels(&self) -> io::Result<Vec<(Vec<u8>, Level)>> {
        return self.ask(
            |reply| return Request::Levels {
                reply,
            },
            Vec::new(),
        );
    }

    /// Read this device's last listening state from the worker.
    pub fn last_listening_state(&self) -> io::Result<Option<ListeningState>> {
        return self.ask(
            |reply| return Request::LastListening {
                reply,
            },
            None,
        );
    }

    /// Read the writer number this copy holds.
    pub fn writer_number(&self) -> io::Result<u64> {
        return self.ask(
            |reply| return Request::WriterNumber {
                reply,
            },
            0,
        );
    }
}

/// Stop the worker and release its writer-number lock when the handle drops.
impl Drop for MusicFolderLibrary {
    /// Drop the sender,
    /// join the thread and let the held lock close.
    fn drop(&mut self) {
        self.sender.take();
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Unit tests over real folders under the build directory's test scratch.
#[cfg(test)]
#[path = "music_folder_library_service_tests.rs"]
mod tests;
