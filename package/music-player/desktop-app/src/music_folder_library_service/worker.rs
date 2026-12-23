//! The message loop and failure-notice conversion of the desktop worker.

/// What:
/// imports `super::*` so worker can reach the shared types and helpers it names.
use super::*;
/// What:
/// imports `super::service_types::LookIntegration` so worker can reach the shared types and helpers it names.
use super::service_types::LookIntegration;
/// What:
/// imports `` so worker can reach the shared types and helpers it names.
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    folder_write_failure_notice,
};
/// What:
/// imports `` so worker can reach the shared types and helpers it names.
use truepeak_core::music_folder_library::{
    self as shared,
    WriteFailure,
};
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
    LaunchEntry,
    Level,
    LookReport,
    ObservedFile,
    TakeOverReport,
};
/// What:
/// imports `std::ffi::OsString` so worker can reach the shared types and helpers it names.
use std::ffi::OsString;
/// What:
/// imports `` so worker can reach the shared types and helpers it names.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// imports `std::sync::mpsc` so worker can reach the shared types and helpers it names.
use std::sync::mpsc;

/// One request the handle sends to its worker thread.
pub(crate) enum Request {
    /// Apply one folder look,
    /// take over changed other files and flush once.
    Look {
/// What:
/// `look` holds FolderLook for worker.
        look: FolderLook,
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
    /// Write every held fact change.
    FlushFacts,
    /// Write one last track and position.
    WriteListening {
/// What:
/// `state` holds ListeningState for worker.
        state: ListeningState,
    },
    /// Carry private-cache levels into the folder and attempt one flush.
    CarryOver {
/// What:
/// `levels` holds Vec<Measurement> for worker.
        levels: Vec<Measurement>,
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
            Request::RecordMeasurement {
                ..
            } => "record_measurement",
            Request::TakeOver {
                ..
            } => "take_over",
            Request::FlushFacts => "flush_facts",
            Request::WriteListening {
                ..
            } => "write_listening_state",
            Request::CarryOver {
                ..
            } => "carry_over_private_levels",
            Request::LaunchList => "launch_list",
            Request::Levels => "levels",
            Request::LastListening => "last_listening_state",
            Request::WriterNumber => "writer_number",
        };
    }
}
