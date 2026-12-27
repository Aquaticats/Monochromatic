//! Desktop session persistence.
//!  Current JSON stores one `playback_mode`.
//! The record shapes and their defaults live in the sibling file `session_record.rs`,
//! and the atomic replacement of the file in `session_file_replacement.rs`,
//! so that each file stays within the line budget;
//! `Session` is re-exported here,
//! so every caller still names `session::Session`.

/// Borrowed and owned filesystem paths:
/// the session file and the disposable test home.
use std::path::{
    Path,
    PathBuf,
};

/// Current four-state playback model.
use crate::command::PlaybackMode;

/// Shared application identity used to resolve the config directory.
use crate::identity;

/// The four text sizes the Settings page changes,
/// and the rule that reads one stored field.
use crate::text_size::{
    TextElement,
    TextSizes,
    size_or_default,
};

/// What:
///      `#[path = "session_file_replacement.rs"] mod file_replacement;` declares a child module
///           whose code lives in the sibling file `session_file_replacement.rs`.
/// Why:
///       The atomic replacement of the session file fills a file of its own,
///  and this file keeps the one writer `save_at` that publishes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fileReplacement from "./session_file_replacement";
/// ```
#[path = "session_file_replacement.rs"]
mod file_replacement;

/// What:
///      `#[path = "session_update.rs"] mod update;` declares a child module
///           whose code lives in the sibling file `session_update.rs`.
/// Why:
///       Every change of the file goes through the one operation there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as update from "./session_update";
/// ```
#[path = "session_update.rs"]
mod update;

/// What:
///      `#[path = "session_record.rs"] mod record;` declares a child module
///           whose code lives in the sibling file `session_record.rs`.
/// Why:
///       The record shapes and their defaults fill a file of their own,
///  and this file reads and writes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as record from "./session_record";
/// ```
#[path = "session_record.rs"]
mod record;

/// What:
///      `pub use record::{PlaceByHash, Session};` re-exports the record at the `session` path.
/// Why:
///       Callers say `session::Session`,
///  unaware of the submodule split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Session } from "./session_record";
/// ```
pub use record::{
    PlaceByHash,
    Session,
};

/// What:
///      `pub(crate) use file_replacement::replace_file;` brings the atomic replacement into this file.
/// Why:
///       Every save publishes through that one writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceFile } from "./session_file_replacement";
/// ```
pub(crate) use file_replacement::replace_file;

/// What:
///      `use record::StoredSession;` brings the permissive read shape into this file.
/// Why:
///       Reading a stored file starts from that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredSession } from "./session_record";
/// ```
use record::StoredSession;

/// The hash a session knows a track by,
/// from its path below the opened folder.
/// It keeps names out of the session file,
/// as the record of folders that refused writes does;
/// somebody who has the file and guesses a name can check the guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hashOfATrack = (below: Uint8Array): string => hash(below).toString(16);
/// ```
pub(crate) fn hash_of_a_track(below: &[u8]) -> String {
    // What:     `from_le_bytes` reads the eight bytes of the hash as one number, and `{:016x}` writes it in hex.
    // Why:      A text of one width goes into JSON without loss.
    // In TS you'd write (pseudocode):
    // ```ts
    // return number.toString(16).padStart(16, '0');
    // ```
    return format!(
        "{:016x}",
        u64::from_le_bytes(truepeak_core::track_gain_key_from_bytes(below))
    );
}

/// Set both template texts in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setTemplates(session: Session, [trackRows, playing]: [string?, string?]): void
/// ```
fn set_templates(
    session: &mut Session,
    (track_rows, playing): (Option<String>, Option<String>),
) {
    session.track_rows_template = track_rows;
    session.playing_template = playing;
}

/// Set Auto-play on select in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setAutoPlayOnSelect(session: Session, enabled: boolean): void
/// ```
fn set_auto_play_on_select(
    session: &mut Session,
    enabled: bool,
) {
    session.auto_play_on_select = enabled;
}

/// Set the text sizes in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setTextSizes(session: Session, sizes: TextSizes): void
/// ```
fn set_text_sizes(
    session: &mut Session,
    sizes: TextSizes,
) {
    session.text_sizes = sizes;
}

/// Set the memory limit in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setMemoryLimit(session: Session, chosen?: number): void
/// ```
fn set_memory_limit(
    session: &mut Session,
    chosen: Option<usize>,
) {
    session.memory_limit_mb = chosen;
}

/// Set the app volume percentage in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setAppVolumePercent(session: Session, percent: number): void
/// ```
fn set_app_volume_percent(
    session: &mut Session,
    percent: u8,
) {
    session.app_volume_percent = percent;
}

/// Loads and saves sessions.
impl Session {
    /// Converts permissive input into current state.
    fn from_stored(stored: StoredSession) -> Session {
        let current_mode = stored.playback_mode.as_deref();
        let playback_mode = if current_mode == Some("repeat") {
            PlaybackMode::Repeat
        } else if current_mode == Some("shuffle_page") {
            PlaybackMode::ShufflePage
        } else if current_mode == Some("shuffle_all") {
            PlaybackMode::ShuffleAll
        } else {
            PlaybackMode::InOrder
        };
        return Session {
            last_place: stored.last_place,
            source_root: stored.source_root,
            selected_sealed: stored.selected_sealed,
            visited_since_the_place: stored.visited_since_the_place,
            position_secs: stored.position_secs,
            position_written_at_nanos: stored.position_written_at_nanos,
            playback_mode,
            track_rows_template: stored.track_rows_template,
            playing_template: stored.playing_template,
            auto_play_on_select: stored.auto_play_on_select,
            invert_theme: stored.invert_theme,
            text_sizes: Session::text_sizes_from(&stored.text_sizes),
            memory_limit_mb: crate::memory_limit::stored_or_automatic(
                stored.memory_limit.as_ref(),
                crate::memory_limit::largest_megabytes(),
            ),
            app_volume_percent: crate::app_volume::stored_or_full(
                stored.app_volume.as_ref(),
            ),
        };
    }

    /// What:
    /// `text_sizes_from` reads the four stored size fields,
    /// each falling back to its own default.
    /// Why:
    /// a corrupt or out-of-range field costs only that element its size (and is logged),
    /// never the other sizes and never the rest of the session.
    fn text_sizes_from(stored: &[Option<serde_json::Value>; 4]) -> TextSizes {
        let mut sizes = TextSizes::default();
        for (element, field) in TextElement::ALL.iter().zip(stored) {
            sizes = sizes.with(*element, size_or_default(*element, field.as_ref()));
        }
        return sizes;
    }

    /// Parses permissive input.
    fn parse_stored(text: &str) -> Result<StoredSession, serde_json::Error> {
        let value: serde_json::Value = serde_json::from_str(text)?;
        let mut text_sizes: [Option<serde_json::Value>; 4] = Default::default();
        for (position, element) in TextElement::ALL.iter().enumerate() {
            text_sizes[position] = match value.as_object() {
                Some(object) => object.get(element.session_key()).cloned(),
                None => None,
            };
        }
        // What:     Read the raw JSON of the memory limit field before serde builds the permissive record.
        // Why:      One corrupt value then becomes Automatic without failing the whole session parse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const memoryLimit = value?.memory_limit_mb;
        // ```
        let memory_limit: Option<serde_json::Value> = match value.as_object() {
            Some(object) => object.get(crate::memory_limit::SESSION_KEY).cloned(),
            None => None,
        };
        // What:     Read the raw JSON of the app volume field before serde builds the permissive record.
        // Why:      One corrupt value then becomes full volume without failing the whole session parse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const appVolume = value?.app_volume_percent;
        // ```
        let app_volume: Option<serde_json::Value> = match value.as_object() {
            Some(object) => object.get(crate::app_volume::SESSION_KEY).cloned(),
            None => None,
        };
        let mut stored: StoredSession = serde_json::from_value(value)?;
        stored.text_sizes = text_sizes;
        stored.memory_limit = memory_limit;
        stored.app_volume = app_volume;
        return Ok(stored);
    }

    /// Parses session JSON into the current record.
    #[cfg(test)]
    fn from_json(text: &str) -> Result<Session, serde_json::Error> {
        let stored = Session::parse_stored(text)?;
        return Ok(Session::from_stored(stored));
    }

    /// Reads the session file,
    ///  returning defaults after any path,
    ///  I/O,
    ///  or parse failure.
    /// Only for reading:
    ///  a change goes through `update`.
    pub fn load() -> Session {
        let Some(path) = session_path() else {
            return Session::default();
        };
        return Session::load_at(&path);
    }

    /// What:
    /// `load_at` reads the session file at `path`,
    /// with the same fallbacks as `load`.
    /// Why:
    /// the persistence tests read a file in a temporary directory,
    /// never the user's own session file.
    ///
    /// A missing file is a first run and stays quiet.
    /// A file that exists but cannot be read,
    /// or whose text is not a session,
    /// resets the saved state to defaults,
    /// so each is logged with the error and the path.
    fn load_at(path: &Path) -> Session {
        let stored = match Session::read_stored(path) {
            Ok(stored) => stored,
            Err(error) => {
                tracing::warn!(?error, path = %path.display(), "failed to read the playback session; using defaults");
                return Session::default();
            }
        };
        return stored.session;
    }

    /// What:
    /// `load_templates` reads the two saved template texts,
    /// None where the user kept the default.
    /// Why:
    /// the editor and the track list start from the saved texts on launch.
    pub fn load_templates() -> (Option<String>, Option<String>) {
        let session = Session::load();
        return (session.track_rows_template, session.playing_template);
    }

    /// What:
    /// `save_templates` writes both template texts and keeps the playback fields as they are.
    /// Why:
    /// the template editor saves here,
    /// and the playback record is rewritten by the controller separately.
    /// The save happens on the saving thread,
    /// which logs a failure.
    pub fn save_templates(
        track_rows: Option<&str>,
        playing: Option<&str>,
    ) -> std::io::Result<()> {
        let texts: (Option<String>, Option<String>) =
            (track_rows.map(str::to_string), playing.map(str::to_string));
        Session::update_later("the template texts", texts, set_templates);
        return Ok(());
    }

    /// What:
    /// `load_auto_play_on_select` reads the Auto-play on select setting;
    /// on when the file has none.
    /// Why:
    /// the window starts from the saved choice (D129),
    /// and a session file written before the setting existed must keep loading,
    /// with the setting on.
    #[must_use]
    pub fn load_auto_play_on_select() -> bool {
        return Session::load().auto_play_on_select;
    }

    /// What:
    /// `save_auto_play_on_select` writes the setting and keeps every other field as it is.
    /// Why:
    /// the Settings switch saves here,
    /// and the playback record is rewritten by the controller separately.
    /// The save happens on the saving thread,
    /// which logs a failure.
    pub fn save_auto_play_on_select(enabled: bool) -> std::io::Result<()> {
        Session::update_later(
            "the Auto-play on select setting",
            enabled,
            set_auto_play_on_select,
        );
        return Ok(());
    }

    /// What:
    /// `load_text_sizes` reads the Text size setting;
    /// every element at its default when the file has none.
    /// Why:
    /// the window starts from the saved sizes,
    /// and a session file written before the setting existed must keep loading with the sizes the app always drew.
    #[must_use]
    pub fn load_text_sizes() -> TextSizes {
        return Session::load().text_sizes;
    }

    /// What:
    /// `save_text_sizes` writes the Text size setting and keeps every other field as it is.
    /// Why:
    /// the Settings steppers save here,
    /// and the playback record is rewritten by the controller separately.
    /// The save happens on the saving thread,
    /// which logs a failure.
    pub fn save_text_sizes(sizes: TextSizes) -> std::io::Result<()> {
        Session::update_later("the Text size setting", sizes, set_text_sizes);
        return Ok(());
    }

    /// What:
    /// `load_memory_limit` reads the memory limit setting;
    /// Automatic when the file has none or an unreadable value.
    /// Why:
    /// the Settings page and the cache opening start from the saved limit,
    /// and an old file without the key means Automatic.
    #[must_use]
    pub fn load_memory_limit() -> Option<usize> {
        // What:     Read the remembered limit from the loaded session. Tail expression.
        // Why:      The caller wants only the memory setting and not the rest of the record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Session.load().memoryLimitMb ?? null;
        // ```
        return Session::load().memory_limit_mb;
    }

    /// What:
    /// `save_memory_limit` writes the memory limit setting and keeps every other field as it is.
    /// Why:
    /// the Settings stepper saves here while the playback record is rewritten by the controller separately.
    /// The save happens on the saving thread,
    /// which logs a failure.
    pub fn save_memory_limit(chosen: Option<usize>) -> std::io::Result<()> {
        Session::update_later("the memory limit setting", chosen, set_memory_limit);
        return Ok(());
    }

    /// What:
    /// `load_app_volume_percent` reads the app volume setting;
    /// full volume when the file has none or an unreadable value.
    /// Why:
    /// the window and the engine start from the saved percentage,
    /// and an old file without the key means 100%.
    #[must_use]
    pub fn load_app_volume_percent() -> u8 {
        return Session::load().app_volume_percent;
    }

    /// What:
    /// `save_app_volume_percent` writes the app volume setting and keeps every other field as it is.
    /// Why:
    /// the Settings slider saves here when a drag ends or a key changes it,
    /// and the playback record is rewritten by the controller separately.
    /// The save happens on the saving thread,
    /// which logs a failure.
    pub fn save_app_volume_percent(percent: u8) -> std::io::Result<()> {
        Session::update_later(
            "the app volume setting",
            percent,
            set_app_volume_percent,
        );
        return Ok(());
    }

    /// What:
    /// `save` writes the whole record over the session file.
    /// Why:
    /// a test sets up the file a player finds.
    /// The player itself changes the file only through `update`,
    /// so this is not built into it.
    #[cfg(test)]
    pub(crate) fn save(&self) -> std::io::Result<()> {
        let Some(path) = session_path() else {
            return Ok(());
        };
        return self.save_at(&path);
    }

    /// What:
    /// `save_at` writes the playback record as JSON to the file at `path`,
    /// creating its directory.
    /// Why:
    /// `update` and the persistence tests share one writer,
    /// and it replaces the file whole (see `replace_file`),
    /// so an interrupted save leaves the previous complete session.
    fn save_at(
        &self,
        path: &Path,
    ) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        return replace_file(path, json.as_bytes());
    }
}

/// Resolves the app-private session JSON path.
fn session_path() -> Option<PathBuf> {
    let directory = identity::config_dir()?;
    return Some(directory.join("session.json"));
}

/// Check the destination before testing the same load and save operations as the running app.
#[cfg(test)]
pub(crate) fn disposable_session_path() -> PathBuf {
    let path = session_path().expect("the test profile resolves");
    assert!(
        path.starts_with(crate::test_scratch::scratch_root()),
        "session writes must stay inside the test profile",
    );
    return path;
}

/// Tests that no writer undoes what another wrote.
#[cfg(all(test, unix))]
#[path = "session_lost_update_tests.rs"]
mod lost_update_tests;

/// Session persistence tests.
#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
