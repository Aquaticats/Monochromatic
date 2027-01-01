//! The message loop and failure-notice conversion of the desktop worker.

/// What:
/// imports `truepeak_core::Decision` so worker can reach the shared types and helpers it names.
use truepeak_core::Decision;
/// What:
/// imports `truepeak_core::appended_records::ListeningState` so worker can reach the shared types and helpers it names.
use truepeak_core::appended_records::ListeningState;
/// What:
/// imports `` so worker can reach the shared types and helpers it names.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

/// One request the handle sends to its worker thread.
pub(crate) enum Request {
    /// Apply one folder look,
    /// take over changed other files and flush once.
    Look {
        /// What:
        /// `look` holds FolderLook for worker.
        look: FolderLook,
        /// What:
        /// `unread` holds the paths below the opened folder that the system denied.
        unread: Vec<Vec<u8>>,
        /// What:
        /// `day` holds u32 for worker.
        day: u32,
    },
    /// Apply one folder look and hold its records for a later flush.
    ApplyLook {
        /// What:
        /// `look` holds FolderLook for worker.
        look: FolderLook,
        /// What:
        /// `day` holds u32 for worker.
        day: u32,
    },
    /// Apply watcher-reported files added,
    /// changed and removed,
    /// holding their records for the next write.
    Changes {
        /// What:
        /// `changed` holds the added or changed observed files.
        changed: Vec<ObservedFile>,
        /// What:
        /// `removed` holds the paths the watcher reported gone.
        removed: Vec<Vec<u8>>,
        /// What:
        /// `day` holds the whole-day number for the gone marker.
        day: u32,
    },
    /// Record many measured levels and hold their facts.
    RecordMeasurements {
        /// What:
        /// `files` holds each observed file with its measured decision.
        files: Vec<(ObservedFile, Decision)>,
    },
    /// Record one measured level and hold its fact.
    RecordMeasurement {
        /// What:
        /// `file` holds ObservedFile for worker.
        file: ObservedFile,
        /// What:
        /// `decision` holds Decision for worker.
        decision: Decision,
        /// What:
        /// `content_id` holds Option<u128> for worker.
        content_id: Option<u128>,
    },
    /// Read other devices' changed facts files.
    TakeOver {
        /// What:
        /// `present` holds Vec<ObservedFile> for worker.
        present: Vec<ObservedFile>,
    },
    /// Say that every request sent before this one is done.
    Barrier {
        /// Where to say it.
        reached: std::sync::mpsc::Sender<()>,
    },
    /// Write every held fact change.
    FlushFacts,
    /// Replaces the clock the pace of writes is measured by.
    #[cfg(test)]
    SetClock(
        /// The clock to take.
        Box<dyn Fn() -> std::time::Instant + Send>,
    ),
    /// Write one last track and position.
    WriteListening {
        /// What:
        /// `state` holds ListeningState for worker.
        state: ListeningState,
    },
    /// Read the current launch list from memory.
    LaunchList,
    /// Read the current levels from memory.
    Levels,
    /// Read this device's last listening state from memory.
    LastListening,
    /// Read the writer number this copy holds.
    WriterNumber,
}

/// What:
/// the methods of `impl Request` used while worker runs.
impl Request {
    /// Name the request for the quit log when the worker does not stop in time.
    pub(crate) fn label(&self) -> &'static str {
        return match self {
            Request::Look {
                ..
            } => "look",
            Request::ApplyLook {
                ..
            } => "apply_look",
            Request::Changes {
                ..
            } => "changes",
            Request::RecordMeasurements {
                ..
            } => "record_measurements",
            Request::RecordMeasurement {
                ..
            } => "record_measurement",
            Request::TakeOver {
                ..
            } => "take_over",
            Request::Barrier {
                ..
            } => "barrier",
            Request::FlushFacts => "flush_facts",
            #[cfg(test)]
            Request::SetClock(..) => "set_clock",
            Request::WriteListening {
                ..
            } => "write_listening_state",
            Request::LaunchList => "launch_list",
            Request::Levels => "levels",
            Request::LastListening => "last_listening_state",
            Request::WriterNumber => "writer_number",
        };
    }
}
