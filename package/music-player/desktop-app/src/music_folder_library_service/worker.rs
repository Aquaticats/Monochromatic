//! The message loop and failure-notice conversion of the desktop worker.

use super::*;
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    folder_write_failure_notice,
};
use truepeak_core::music_folder_library::{
    self as shared,
    WriteFailure,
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
use std::path::{
    Path,
    PathBuf,
};

/// One request the handle sends to its worker thread.
pub(crate) enum Request {
    /// Apply one folder look and hold its records for the next flush.
    ApplyLook {
        look: FolderLook,
        day: u32,
        reply: mpsc::SyncSender<io::Result<LookReport>>,
    },
    /// Record one measured level and hold its fact.
    RecordMeasurement {
        file: ObservedFile,
        decision: Decision,
        content_id: Option<u128>,
        reply: mpsc::SyncSender<io::Result<Option<TrackFact>>>,
    },
    /// Read other devices' changed facts files.
    TakeOver {
        present: Vec<ObservedFile>,
        reply: mpsc::SyncSender<io::Result<TakeOverReport>>,
    },
    /// Write every held fact change.
    FlushFacts {
        reply: mpsc::SyncSender<FlushResult>,
    },
    /// Write one last track and position.
    WriteListening {
        state: ListeningState,
        reply: mpsc::SyncSender<ListeningFlushResult>,
    },
    /// Carry private-cache levels into the folder and attempt one flush.
    CarryOver {
        levels: Vec<Measurement>,
        reply: mpsc::SyncSender<FlushResult>,
    },
    /// Read the current launch list from memory.
    LaunchList {
        reply: mpsc::SyncSender<Vec<LaunchEntry>>,
    },
    /// Read the current levels from memory.
    Levels {
        reply: mpsc::SyncSender<Vec<(Vec<u8>, Level)>>,
    },
    /// Read this device's last listening state from memory.
    LastListening {
        reply: mpsc::SyncSender<Option<ListeningState>>,
    },
    /// Read the writer number this copy holds.
    WriterNumber {
        reply: mpsc::SyncSender<u64>,
    },
}

/// The worker state owned by the background thread.
pub(crate) struct Worker {
    /// Shared logic over the two trait implementations.
    pub(crate) library: shared::MusicFolderLibrary,
    /// The cache folder used for the failure notice.
    pub(crate) cache_folder: PathBuf,
    /// The opened folder used when the cache folder itself does not exist.
    pub(crate) opened_folder: PathBuf,
}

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
            failure: result.failure.map(|failure| return self.notice(failure)),
            kept: result.kept,
        };
    }

    /// Serve one message on the worker thread.
    fn handle(
        &mut self,
        request: Request,
    ) {
        match request {
            Request::ApplyLook {
                look,
                day,
                reply,
            } => {
                let report = self.library.apply_look(&look, day);
                let _ = reply.send(Ok(report));
            }
            Request::RecordMeasurement {
                file,
                decision,
                content_id,
                reply,
            } => {
                let record = self.library.record_measurement(&file, decision, content_id);
                let _ = reply.send(Ok(record));
            }
            Request::TakeOver {
                present,
                reply,
            } => {
                let result = self.library.take_over(&present);
                let _ = reply.send(result);
            }
            Request::FlushFacts {
                reply,
            } => {
                let shared_result = self.library.flush_facts();
                let _ = reply.send(self.facts_result(shared_result));
            }
            Request::WriteListening {
                state,
                reply,
            } => {
                let shared_result: shared::ListeningFlushResult =
                    self.library.write_listening_state(state);
                let result = ListeningFlushResult {
                    written: shared_result.written,
                    failure: shared_result
                        .failure
                        .map(|failure| return self.notice(failure)),
                    kept: shared_result.kept,
                };
                let _ = reply.send(result);
            }
            Request::CarryOver {
                levels,
                reply,
            } => {
                let _added = self.library.carry_over_private_levels(&levels);
                let shared_result = self.library.flush_facts();
                let _ = reply.send(self.facts_result(shared_result));
            }
            Request::LaunchList {
                reply,
            } => {
                let _ = reply.send(self.library.launch_list());
            }
            Request::Levels {
                reply,
            } => {
                let _ = reply.send(self.library.levels());
            }
            Request::LastListening {
                reply,
            } => {
                let _ = reply.send(self.library.last_listening_state().cloned());
            }
            Request::WriterNumber {
                reply,
            } => {
                let _ = reply.send(self.library.writer_number());
            }
        }
    }

    /// Run until the handle drops its sender.
    pub(crate) fn run(
        &mut self,
        receiver: mpsc::Receiver<Request>,
    ) {
        while let Ok(request) = receiver.recv() {
            self.handle(request);
        }
    }
}
