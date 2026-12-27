//! What every sweep of one controller shares:
//! the files taken,
//! the turns to read,
//! and the drive.

/// The turns to read.
use super::reading_turns::{
    ReadingTurns,
    STALLED_AFTER,
};
/// The files already taken.
use super::tracks_taken_by_sweeps::TracksTaken;
/// The size and time a measurement is stored with.
use crate::sweep_report::FileStamp;
/// The sign that what is heard goes first.
use crate::what_is_heard_goes_first::HeardFirst;
/// Import borrowed paths.
use std::path::Path;
/// Import shared ownership.
use std::sync::Arc;
/// The measured level of a file.
use truepeak_core::Decision;

/// Why a file was not measured.
pub(crate) struct Unmeasured {
    /// What went wrong,
    /// for the log.
    pub(crate) cause: String,
    /// Whether the system does not let the player read the file.
    pub(crate) denied: bool,
}

/// The questions a sweep asks of the storage,
/// so that a test can put a drive in memory in its place.
pub(crate) trait Drive: Send + Sync {
    /// Fingerprint and stamp,
    /// or nothing when the file cannot be looked at.
    fn stamp(
        &self,
        path: &Path,
    ) -> Option<(u64, FileStamp)>;
    /// Reads the whole file and measures it.
    fn measure(
        &self,
        path: &Path,
    ) -> Result<Decision, Unmeasured>;
    /// Length from the header,
    /// for a file that could not be measured.
    fn duration_secs(
        &self,
        path: &Path,
    ) -> Option<f64>;
}

/// The real file system.
struct FileSystem;

/// The file system's answers come from the parts that already give them.
impl Drive for FileSystem {
    /// Size,
    /// time and fingerprint from the file system.
    fn stamp(
        &self,
        path: &Path,
    ) -> Option<(u64, FileStamp)> {
        return crate::peakcache::fingerprint_with_stamp(path);
    }

    /// The whole-file scan.
    fn measure(
        &self,
        path: &Path,
    ) -> Result<Decision, Unmeasured> {
        // What:     `match` on success or failure, turning the error into its text and whether the system refused.
        // Why:      The text is for the log; a refusal is not reported. The measuring's error keeps no kind, so the
        //           file is asked once more here, on the thread that tried to read it.
        return match crate::truepeak::resolve_full(path) {
            Ok(decision) => Ok(decision),
            Err(error) => Err(Unmeasured {
                cause: error.to_string(),
                denied: monochromatic_drive_answer::system_denies_reading(path),
            }),
        };
    }

    /// The header probe.
    fn duration_secs(
        &self,
        path: &Path,
    ) -> Option<f64> {
        return crate::duration_probe::probe_duration_secs(path);
    }
}

/// The shared state.
pub(crate) struct SharedBySweeps {
    /// Which files are taken and which sweep is the newest.
    pub(crate) taken: TracksTaken,
    /// Who may read now.
    pub(crate) turns: Arc<ReadingTurns>,
    /// The storage asked.
    pub(crate) drive: Arc<dyn Drive>,
}

/// Building the shared state.
impl SharedBySweeps {
    /// State over a given drive,
    /// sign and limits.
    pub(crate) fn new(
        drive: Arc<dyn Drive>,
        heard: Arc<HeardFirst>,
        most_readers: usize,
        stalled_after: std::time::Duration,
        now: Arc<dyn Fn() -> std::time::Instant + Send + Sync>,
    ) -> SharedBySweeps {
        return SharedBySweeps {
            taken: TracksTaken::default(),
            turns: Arc::new(ReadingTurns::new(most_readers, heard, stalled_after, now)),
            drive,
        };
    }
}

/// The state of the running program:
/// the file system,
/// the shared sign and at most one reader per core.
impl Default for SharedBySweeps {
    /// The running program's state.
    fn default() -> Self {
        return SharedBySweeps::new(
            Arc::new(FileSystem),
            HeardFirst::shared(),
            super::cores(),
            STALLED_AFTER,
            Arc::new(std::time::Instant::now),
        );
    }
}
