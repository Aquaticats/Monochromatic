//! Worker operations and request handling for the music-folder library service.

/// Import the set of the files seen for the first time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;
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
    /// Paths below the cache root whose rows the next answer carries.
    pub(crate) touched: std::collections::BTreeSet<Vec<u8>>,
    /// How many of the records still waiting for a write the controller was already told.
    pub(crate) kept_told: usize,
    /// Files of levels on this computer that the next write of the folder that works makes needless.
    pub(crate) owed: Vec<super::levels_not_yet_in_the_folder::Kept>,
    /// Where levels kept by an earlier end of the player lie and which measuring code they must be of,
    /// until a whole look has applied them.
    pub(crate) kept_levels: Option<(PathBuf, truepeak_core::CacheIdentity)>,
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
        &mut self,
        result: shared::FlushResult,
    ) -> FlushResult {
        // A failed write hands back every record that still waits.
        // Only the ones the controller was not told yet go on,
        // or the answers of an unwritable folder would grow with each batch.
        let mut kept = result.kept;
        if result.failure.is_some() {
            let new_ones = kept.split_off(self.kept_told.min(kept.len()));
            self.kept_told += new_ones.len();
            kept = new_ones;
        } else {
            self.kept_told = 0;
            // `std::mem::take` hands over the list and leaves an empty one.
            super::levels_not_yet_in_the_folder::forget(std::mem::take(&mut self.owed));
        }
        return FlushResult {
            written: result.written,
            failure: self.notice_option(result.failure),
            kept,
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
        self.note_report(&report);
        self.record_kept_levels(&look.files, look.ended_without_error);
        return self.opened_report(report);
    }

    /// Run one look,
    /// its takeover and one flush,
    /// then report everything together.
    fn integrate_look(
        &mut self,
        look: FolderLook,
        unread: &[Vec<u8>],
        day: u32,
    ) -> io::Result<LookIntegration> {
        let cache_look: FolderLook = FolderLook {
            opened_folder: self.opened_prefix.clone(),
            files: self.observed_for_cache(&look.files),
            ended_without_error: look.ended_without_error,
        };
        // The empty name is the opened folder itself, which in the cache's names is its prefix.
        let mut unread_in_cache: Vec<Vec<u8>> = Vec::with_capacity(unread.len());
        for path in unread {
            if path.is_empty() {
                unread_in_cache.push(self.opened_prefix.clone());
            } else {
                unread_in_cache.push(self.to_cache_path(path.clone()));
            }
        }
        let report: LookReport = self.library.apply_look_leaving(&cache_look, &unread_in_cache, day);
        self.note_report(&report);
        // A file seen for the first time has nothing the controller could hold yet,
        // so it is not sent back one by one: a first look would otherwise hand over every track.
        let new_files: HashSet<&Vec<u8>> = report.new_files.iter().collect();
        for record in &report.records_to_add {
            if record.gain.is_none() && record.duration_secs.is_none() && new_files.contains(&record.path) {
                self.touched.remove(&record.path);
            }
        }
        self.record_kept_levels(&look.files, look.ended_without_error && unread.is_empty());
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
        self.note_takeover(&takeover);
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
            changes: self.drain_changes(),
        });
    }

    /// Remember which tracks a takeover changed.
    fn note_takeover(&mut self, report: &TakeOverReport) {
        for record in &report.records_to_add {
            self.touched.insert(record.path.clone());
        }
    }

    /// Serve one message on the worker thread.
    fn handle(
        &mut self,
        request: Request,
    ) {
        match request {
            Request::Look {
                look,
                unread,
                day,
            } => {
                let result = self.integrate_look(look, &unread, day);
                let _ = self.events.send(MusicFolderEvent::Looked(result));
            }
            Request::ApplyLook {
                look,
                day,
            } => {
                let report = self.apply_look_only(look, day);
                let changes = self.drain_changes();
                let _ = self.events.send(MusicFolderEvent::LookApplied(
                    Ok(report),
                    changes,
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
                self.touched.insert(observed.path);
                let _ = self.events.send(MusicFolderEvent::Measured(Ok(record)));
            }
            Request::TakeOver {
                present,
            } => {
                let files: Vec<ObservedFile> = self.observed_for_cache(&present);
                match self.library.take_over(&files) {
                    Ok(report) => {
                        self.note_takeover(&report);
                        let changes = self.drain_changes();
                        let _ = self.events.send(MusicFolderEvent::TookOver {
                            error: None,
                            report: Some(self.opened_takeover(report)),
                            changes,
                        });
                    }
                    Err(error) => {
                        let changes = self.drain_changes();
                        let _ = self.events.send(MusicFolderEvent::TookOver {
                            error: Some(error),
                            report: None,
                            changes,
                        });
                    }
                }
            }
            Request::Barrier {
                reached,
            } => {
                // The asker may have given up waiting.
                let _ = reached.send(());
            }
            Request::FlushFacts {
                kept,
            } => {
                self.owed.extend(kept.map(super::levels_not_yet_in_the_folder::Kept::sent));
                let shared_result = self.library.flush_facts();
                let result = self.facts_result(shared_result);
                let changes = self.drain_changes();
                let _ = self.events.send(MusicFolderEvent::Flushed {
                    result,
                    changes,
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
