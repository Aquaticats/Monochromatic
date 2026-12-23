//! Worker operations and request handling for the music-folder library service.

/// What:
/// imports `super::*` so worker operations can reach the shared types and helpers it names.
use super::*;
/// What:
/// imports `super::worker::Request` so worker operations can reach the shared types and helpers it names.
use super::worker::Request;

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
/// imports `truepeak_core::appended_records::ListeningState` so worker operations can reach the shared types and helpers it names.
use truepeak_core::appended_records::ListeningState;
/// What:
/// imports `` so worker operations can reach the shared types and helpers it names.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    LookReport,
    ObservedFile,
    TakeOverReport,
};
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

    /// Convert an optional shared write failure into its desktop notice.
    fn notice_option(
        &self,
        failure: Option<WriteFailure>,
    ) -> Option<FolderWriteFailureNotice> {
        let notice_failure = failure?;
        return Some(self.notice(notice_failure));
    }

    /// Convert one shared facts flush result into the desktop result.
    pub(crate) fn facts_result(
        &self,
        result: shared::FlushResult,
    ) -> FlushResult {
        return FlushResult {
            written: result.written,
            failure: self.notice_option(result.failure),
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
        let takeover: TakeOverReport = match self.library.take_over(&present) {
            Ok(found) => found,
            // What:     Go on with an empty report after a failure.
            // Why:      A hidden folder that cannot be listed at this moment must not keep this device from writing
            //           its own file, because measuring waits for the answer about that write.
            //           One file that cannot be read is passed over before it gets here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (error) { log.warn("...", error); takeover = emptyReport(); }
            // ```
            Err(error) => {
                tracing::warn!(?error, "the hidden folder could not be listed for other devices' facts; this device's own are written all the same");
                TakeOverReport::default()
            }
        };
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
            Request::Changes {
                changed,
                removed,
                day,
            } => self.handle_changes(changed, removed, day),
            Request::RecordMeasurements {
                files,
            } => self.handle_record_measurements(files),
            Request::RecordMeasurement {
                file,
                decision,
                content_id,
            } => {
                let observed = self.observe_for_cache(&file);
                let record = self.library.record_measurement(&observed, decision, content_id);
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
                let cache_state = ListeningState {
                    path: self.to_cache_path(state.path),
                    position_secs: state.position_secs,
                    written_at_nanos: state.written_at_nanos,
                };
                let shared_result: shared::ListeningFlushResult =
                    self.library.write_listening_state(cache_state);
                let result = ListeningFlushResult {
                    written: shared_result.written,
                    failure: self.notice_option(shared_result.failure),
                    kept: shared_result.kept,
                };
                let _ = self.events.send(MusicFolderEvent::ListeningWritten(result));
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
                let state = self.opened_listening_state(self.library.last_listening_state().cloned());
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
