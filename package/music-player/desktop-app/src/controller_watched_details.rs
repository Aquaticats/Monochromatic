//! The controller's watch on the file whose File details dialog is open.
//!
//! What:
//! `watch_file_details` records the path and answers its playback level at once;
//! `watched_level_in` reads the watched path's gain from new measures;
//! `emit_watched_level` sends only that level to the window.
//! Why:
//! File details shows how much the player turns the song down from playback's own decision,
//! and a late decision changes only that row.

/// Imports the borrowed path type.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the update the watched level travels in.
use crate::command::Update;
/// Imports the controller these methods extend.
use crate::controller::Controller;
/// Imports the measure that a sweep report carries.
use crate::track_measure::TrackMeasure;

/// Methods of `Controller` that track the open File details file.
impl Controller {
    /// Watch the file whose File details dialog is open and send its playback level now.
    pub(crate) fn watch_file_details(
        &mut self,
        path: Option<PathBuf>,
    ) {
        let Some(watched) = path else {
            self.watched_details = None;
            return;
        };
        let gain = self.level_of(&watched, false);
        self.watched_details = Some(watched.clone());
        self.emit(Update::PlaybackLevel {
            path: watched,
            gain,
        });
    }

    /// The watched file's gain when `measures` names it,
    /// preferring the newest sweep measurement or the known cache as asked.
    pub(crate) fn watched_level_in(
        &self,
        measures: &[(PathBuf, TrackMeasure)],
        prefer_measured: bool,
    ) -> Option<(PathBuf, Option<f32>)> {
        let found = self.watched_details.as_ref().filter(|candidate| {
            return measures.iter().any(|(path, _)| return path == *candidate);
        });
        let Some(watched) = found else {
            return None;
        };
        return Some((
            watched.to_path_buf(),
            self.level_of(watched, prefer_measured),
        ));
    }

    /// Send a watched level that arrived with a sweep report.
    pub(crate) fn emit_watched_level(
        &self,
        watched: Option<(PathBuf, Option<f32>)>,
    ) {
        let Some((path, gain)) = watched else {
            return;
        };
        self.emit(Update::PlaybackLevel {
            path,
            gain,
        });
    }

    /// Send a decision's gain when its file is the watched one.
    pub(crate) fn emit_level_for_decision(
        &self,
        path: &Path,
        gain: f32,
    ) {
        if self.watched_details.as_deref() != Some(path) {
            return;
        }
        self.emit(Update::PlaybackLevel {
            path: path.to_path_buf(),
            gain: Some(gain),
        });
    }

    /// The gain of `path` from the drained facts or the newest measured decision.
    fn level_of(
        &self,
        path: &Path,
        prefer_measured: bool,
    ) -> Option<f32> {
        let measured = self.music_folder_start.measured_gain(path);
        let known = self.known_gain(path);
        if prefer_measured {
            return measured.or(known);
        }
        return known.or(measured);
    }
}
