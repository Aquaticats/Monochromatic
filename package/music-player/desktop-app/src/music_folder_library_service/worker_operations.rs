//! Worker operations and request handling for the music-folder library service.

/// What:
/// imports `super::*` so worker operations can reach the shared types and helpers it names.
use super::*;
/// What:
/// imports `super::worker::Request` so worker operations can reach the shared types and helpers it names.
use super::worker::Request;
/// What:
/// imports `` so worker operations can reach the shared types and helpers it names.
use super::worker_paths::{
    path_below_root,
};

/// What:
/// imports `super::service_types::LookIntegration` so worker operations can reach the shared types and helpers it names.
use super::service_types::LookIntegration;
/// What:
/// imports `` so worker operations can reach the shared types and helpers it names.
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    folder_write_failure_notice,
};
/// What:
/// imports `` so worker operations can reach the shared types and helpers it names.
use truepeak_core::music_folder_library::{
    self as shared,
    WriteFailure,
};
/// What:
/// imports `truepeak_core::Decision` so worker operations can reach the shared types and helpers it names.
use truepeak_core::Decision;
/// What:
/// imports `truepeak_core::appended_records::ListeningState` so worker operations can reach the shared types and helpers it names.
use truepeak_core::appended_records::ListeningState;
/// What:
/// imports `` so worker operations can reach the shared types and helpers it names.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    LaunchEntry,
    Level,
    LookReport,
    ObservedFile,
    TakeOverReport,
};
/// What:
/// imports `std::ffi::OsString` so worker operations can reach the shared types and helpers it names.
use std::ffi::OsString;
/// What:
/// imports `` so worker operations can reach the shared types and helpers it names.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// imports `std::sync::mpsc` so worker operations can reach the shared types and helpers it names.
use std::sync::mpsc;

/// What the worker state owns besides the shared library.
/// Why:
/// the notice needs the cache or opened folder and path translation lets a folder
/// inside a library use the cache of the folder above.
pub(crate) struct Worker {
    /// Shared logic over the two trait implementations.
    pub(crate) library: shared::MusicFolderLibrary,
    /// The cache folder used for the failure notice.
    pub(crate) cache_folder: PathBuf,
    /// The opened folder used when the cache folder itself does not exist.
    pub(crate) opened_folder: PathBuf,
    /// The opened folder's path below the cache root,
    /// empty when the opened folder is the cache root.
    pub(crate) opened_prefix: Vec<u8>,
    /// Channel back to the handle.
    pub(crate) events: mpsc::Sender<MusicFolderEvent>,
}

/// What:
/// the methods of `impl Worker` used while worker operations runs.
impl Worker {
    /// Convert one shared write failure into the design's desktop notice.
    fn notice(
        &self,
        failure: WriteFailure,
    ) -> FolderWriteFailureNotice {
        let folder: &Path = if self.cache_folder.is_dir() {
            &self.cache_folder
        } else {
            &self.opened_folder
        };
        return folder_write_failure_notice(
            folder,
            &failure.error,
            failure.earlier_write_worked,
        );
    }

    /// Convert one shared facts flush result into the desktop result.
    fn facts_result(
        &self,
        result: shared::FlushResult,
    ) -> FlushResult {
        return FlushResult {
            written: result.written,
            failure: match result.failure { Some(failure) => Some(self.notice(failure)), None => None },
            kept: result.kept,
        };
    }

    /// Translate and apply one look without takeover or flush.
    fn apply_look_only(
        &mut self,
        look: FolderLook,
        day: u32,
    ) -> LookReport {
        let cache_look: FolderLook = FolderLook {
            opened_folder: self.opened_prefix.clone(),
            files: self.observed_for_cache(&look.files),
            ended_without_error: look.ended_without_error,
        };
        let report: LookReport = self.library.apply_look(&cache_look, day);
        return self.opened_report(report);
    }

    /// Run one look,
    /// its takeover and one flush,
    /// then report everything together.
    fn integrate_look(
        &mut self,
        look: FolderLook,
        day: u32,
    ) -> io::Result<LookIntegration> {
        let cache_look: FolderLook = FolderLook {
            opened_folder: self.opened_prefix.clone(),
            files: self.observed_for_cache(&look.files),
            ended_without_error: look.ended_without_error,
        };
        let report: LookReport = self.library.apply_look(&cache_look, day);
        let present: Vec<ObservedFile> = cache_look.files.clone();
        let takeover: TakeOverReport = self.library.take_over(&present)?;
        let shared_flush: shared::FlushResult = self.library.flush_facts();
        let flush: FlushResult = self.facts_result(shared_flush);
        let took_over: Option<TakeOverReport> = if takeover.records_to_add.is_empty() && flush.written.is_empty() && flush.failure.is_none() {
            None
        } else {
            Some(self.opened_takeover(takeover))
        };
        return Ok(LookIntegration {
            look: self.opened_report(report),
            takeover: took_over,
            flush: Some(flush),
            launch_list: self.opened_entries(self.library.launch_list()),
            levels: self.current_levels(),
        });
    }

    /// Serve one message on the worker thread.
    fn handle(
        &mut self,
        request: Request,
    ) {
        match request {
            Request::Look {
                look,
                day,
            } => {
                let result = self.integrate_look(look, day);
                let _ = self.events.send(MusicFolderEvent::Looked(result));
            }
            Request::ApplyLook {
                look,
                day,
            } => {
                let report = self.apply_look_only(look, day);
                let _ = self.events.send(MusicFolderEvent::LookApplied(
                    Ok(report),
                    self.current_levels(),
                ));
            }
            Request::RecordMeasurement {
                file,
                decision,
                content_id,
            } => {
                let file = self.observe_for_cache(&file);
                let record = self.library.record_measurement(&file, decision, content_id);
                let _ = self.events.send(MusicFolderEvent::Measured(Ok(record)));
            }
            Request::TakeOver {
                present,
            } => {
                let files: Vec<ObservedFile> = self.observed_for_cache(&present);
                match self.library.take_over(&files) {
                    Ok(report) => {
                        let _ = self.events.send(MusicFolderEvent::TookOver {
                            error: None,
                            report: Some(self.opened_takeover(report)),
                            levels: self.current_levels(),
                        });
                    }
                    Err(error) => {
                        let _ = self.events.send(MusicFolderEvent::TookOver {
                            error: Some(error),
                            report: None,
                            levels: self.current_levels(),
                        });
                    }
                }
            }
            Request::FlushFacts => {
                let shared_result = self.library.flush_facts();
                let result = self.facts_result(shared_result);
                let _ = self.events.send(MusicFolderEvent::Flushed {
                    result,
                    levels: self.current_levels(),
                });
            }
            Request::WriteListening {
                state,
            } => {
                let shared_result: shared::ListeningFlushResult =
                    self.library.write_listening_state(state);
                let result = ListeningFlushResult {
                    written: shared_result.written,
                    failure: match shared_result.failure {
                        Some(failure) => Some(self.notice(failure)),
                        None => None,
                    },
                    kept: shared_result.kept,
                };
                let _ = self.events.send(MusicFolderEvent::ListeningWritten(result));
            }
            Request::CarryOver {
                levels,
            } => {
                let _added = self.library.carry_over_private_levels(&levels);
                let shared_result = self.library.flush_facts();
                let result = self.facts_result(shared_result);
                let _ = self.events.send(MusicFolderEvent::CarriedOver {
                    result,
                    levels: self.current_levels(),
                });
            }
            Request::LaunchList => {
                let _ = self.events.send(MusicFolderEvent::LaunchList(
                    self.opened_entries(self.library.launch_list()),
                ));
            }
            Request::Levels => {
                let _ = self.events.send(MusicFolderEvent::Levels(self.current_levels()));
            }
            Request::LastListening => {
                let state = match self.library.last_listening_state().cloned() {
                    Some(state) => Some(ListeningState {
                        path: self.to_opened_path(&state.path).unwrap_or_default(),
                        position_secs: state.position_secs,
                        written_at_nanos: state.written_at_nanos,
                    }),
                    None => None,
                };
                let _ = self.events.send(MusicFolderEvent::LastListening(state));
            }
            Request::WriterNumber => {
                let _ = self.events.send(MusicFolderEvent::WriterNumber(self.library.writer_number()));
            }
        }
    }

    /// Run until the handle drops its sender.
    pub(crate) fn run(
        &mut self,
        receiver: mpsc::Receiver<Request>,
        current_work: std::sync::Arc<std::sync::Mutex<&'static str>>,
        wake: std::thread::Thread,
    ) {
        while let Ok(request) = receiver.recv() {
            if let Ok(mut work) = current_work.lock() {
                *work = request.label();
            }
            self.handle(request);
            wake.unpark();
            if let Ok(mut work) = current_work.lock() {
                *work = "idle";
            }
        }
    }
}
