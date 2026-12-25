//! What a write into the music folder says about it:
//! whether the folder takes writes,
//! where new levels go meanwhile,
//! and what the notifier and Settings are told.

/// Import the names of the parent module of the writes.
use super::*;

/// Methods of the controller that act on a write's answer.
impl Controller {
    /// Handle one facts write result:
    /// tell the notifier and Settings,
    /// remember whether the folder can be written,
    /// keep levels in the private cache on failure,
    /// and measure missing levels when the folder can be written again.
    pub(crate) fn note_flush_outcome(
        &mut self,
        result: &crate::music_folder_library_service::FlushResult,
    ) {
        // A write that failed because the folder left is no fault of the folder's, and is told as that instead.
        if self.music_folder_start.folder_gone && result.failure.is_some() {
            self.music_folder_start.flush_wanted = true;
            return;
        }
        // A write that failed may be the drive leaving.
        if result.failure.is_some() {
            self.look_at_the_folder();
        }
        let was_writable: Option<bool> = self.music_folder_start.folder_writable;
        let Some(failure) = result.failure.as_ref() else {
            if result.written.is_empty() {
                // An answer with nothing written proves nothing and says nothing.
                // The first one still lets measuring begin: no write has failed.
                if was_writable.is_none() {
                    self.go_on_as_a_folder_that_takes_writes(false, self.peaks.is_asleep());
                }
                return;
            }
            self.remember_refusal(false);
            self.note_a_write_that_worked();
            return;
        };
        // The person pressed eject and the write lost the race against it:
        // the folder refuses nothing, the records are kept and nothing is told.
        if self.an_eject_was_announced() {
            tracing::info!("a write did not reach the ejected drive; it is kept");
            return;
        }
        tracing::warn!(
            situation = ?failure.situation,
            kept = result.kept.len(),
            "music-folder facts flush failed; the records stay in the private cache"
        );
        // A warning a facts write raised is not taken back by a listening write that works.
        self.music_folder_start.warned_by_listening = false;
        self.note_a_refused_write(failure);
        let Some(root) = self.music_folder_start.root.clone() else {
            return;
        };
        for fact in &result.kept {
            let (Some(gain), Some(peak), Some(kind)) =
                (fact.gain, fact.measured_peak, fact.decision_kind)
            else {
                continue;
            };
            let abs: PathBuf = path_from_below_root(&root, &fact.path);
            if !self.music_folder_start.kept_in_private.insert(abs.clone()) {
                continue;
            }
            let decision = truepeak_core::Decision {
                gain,
                kind,
                measured_peak: peak,
                duration_secs: fact.duration_secs.unwrap_or(0.0),
            };
            self.peaks.upsert_path(&abs, decision);
        }
    }

    /// Take a write that did not reach the folder as the folder refusing:
    /// keep levels private,
    /// warn once and say so in Settings.
    pub(crate) fn note_a_refused_write(
        &mut self,
        failure: &crate::folder_write_failure::FolderWriteFailureNotice,
    ) {
        self.music_folder_start.folder_writable = Some(false);
        // Before anything is put into the private cache below: a sleeping one takes nothing.
        self.wake_private_cache();
        self.remember_refusal(true);
        self.music_folder_start
            .private_levels
            .store(true, std::sync::atomic::Ordering::Release);
        self.tell_whether_levels_need_the_keyring();
        if let Some(path) = self.music_folder_start.deferred_peak_path.take()
            && let Some(spec) = self.spec.as_ref()
        {
            let copy = crate::decode::AudioSpec {
                rate: spec.rate,
                channels: spec.channels,
                duration_secs: spec.duration_secs,
            };
            self.prepare_peak_for_path(&path, copy);
        }
        self.music_folder_start.last_flush_failure = Some(failure.clone());
        let folder: PathBuf = match self.music_folder_start.cache_folder.clone() {
            Some(found) => found,
            None => match self.music_folder_start.root.clone() {
                Some(root) => root,
                None => PathBuf::new(),
            },
        };
        if let Some(notifier) = self.music_folder_start.notifier.as_ref() {
            notifier.notify(&folder, failure);
        }
        self.emit(Update::FolderWriteNotice(Some(
            crate::folder_write_notice::notice_view(failure),
        )));
    }

    /// A write reached the folder:
    /// it takes writes again,
    /// and any warning is over.
    pub(crate) fn note_a_write_that_worked(&mut self) {
        let was_refused: bool = self.music_folder_start.folder_writable == Some(false);
        self.music_folder_start.warned_by_listening = false;
        self.music_folder_start.kept_in_private.clear();
        self.note_write_worked();
        self.go_on_as_a_folder_that_takes_writes(was_refused, true);
    }

    /// Measuring and waiting work go on for a folder that takes writes,
    /// as far as anyone knows.
    /// `into_the_folder` says that new levels may leave the private cache.
    fn go_on_as_a_folder_that_takes_writes(
        &mut self,
        was_refused: bool,
        into_the_folder: bool,
    ) {
        self.music_folder_start.folder_writable = Some(true);
        if into_the_folder {
            self.music_folder_start
                .private_levels
                .store(false, std::sync::atomic::Ordering::Release);
        }
        self.tell_whether_levels_need_the_keyring();
        let measurement_wanted = self.music_folder_start.measurement_wanted;
        if let Some(path) = self.music_folder_start.deferred_peak_path.take()
            && let Some(spec) = self.spec.as_ref()
        {
            let copy = crate::decode::AudioSpec {
                rate: spec.rate,
                channels: spec.channels,
                duration_secs: spec.duration_secs,
            };
            self.prepare_peak_for_path(&path, copy);
        }
        if was_refused || measurement_wanted {
            self.start_queue_measurement();
        }
    }

    /// Tell the notifier and Settings that a write worked.
    pub(crate) fn note_write_worked(&mut self) {
        self.music_folder_start.last_flush_failure = None;
        let folder: PathBuf = match self.music_folder_start.cache_folder.clone() {
            Some(found) => found,
            None => match self.music_folder_start.root.clone() {
                Some(root) => root,
                None => PathBuf::new(),
            },
        };
        if let Some(notifier) = self.music_folder_start.notifier.as_ref() {
            notifier.write_worked(&folder);
        }
        self.emit(Update::FolderWriteNotice(None));
    }
}
