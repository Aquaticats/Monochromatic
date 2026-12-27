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
/// Import the path map of files known to have no sound.
use std::collections::HashMap;
/// Import borrowed paths.
use std::path::Path;
/// Import shared ownership.
use std::sync::{
    Arc,
    Mutex,
};
/// The measured level of a file.
use truepeak_core::Decision;

/// Why a file was not measured.
pub(crate) struct Unmeasured {
    /// What went wrong,
    /// for the log.
    pub(crate) cause: String,
    /// Whether the system does not let the player read the file.
    pub(crate) denied: bool,
    /// Whether the file opened and has no sound,
    /// so nothing is told and it is not retried unchanged.
    pub(crate) no_sound: bool,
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
        return match crate::truepeak::resolve_full_with_cause(path) {
            Ok(decision) => Ok(decision),
            Err(failure) => Err(Unmeasured {
                cause: failure.error.to_string(),
                denied: monochromatic_drive_answer::system_denies_reading(path),
                no_sound: failure.no_sound,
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
    /// Files already measured as having no sound,
    /// with the size and time they had then.
    silent_files: Mutex<HashMap<std::path::PathBuf, (u64, i128)>>,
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
            silent_files: Mutex::new(HashMap::new()),
        };
    }

    /// Whether this unchanged file is already known to have no sound.
    pub(crate) fn known_silent(
        &self,
        path: &Path,
        size: u64,
        time_nanos: i128,
    ) -> bool {
        let known = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.silent_files);
        let Some(record) = known.get(path) else {
            return false;
        };
        return *record == (size, time_nanos);
    }

    /// Remembers a file as having no sound at this size and time.
    pub(crate) fn note_silent(
        &self,
        path: &Path,
        size: u64,
        time_nanos: i128,
    ) {
        let mut known =
            crate::mutex_poison_recovery::lock_recovering_from_poison(&self.silent_files);
        known.insert(path.to_path_buf(), (size, time_nanos));
    }

    /// Forgets a file that opened and measured,
    /// so a later version can be tried.
    pub(crate) fn forget_silent(
        &self,
        path: &Path,
    ) {
        let mut known =
            crate::mutex_poison_recovery::lock_recovering_from_poison(&self.silent_files);
        known.remove(path);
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
