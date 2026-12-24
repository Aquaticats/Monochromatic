//! What happens at a quit,
//! so the sound stops and the session is saved whatever the music's drive does
//!
//! The engine thread saves as it always did.
//! When it does not answer in time,
//! because a call to a drive holds it,
//! the thread that quits saves the place the engine last made known.
//! A process whose thread waits for an answer of a file system in user space
//! stays until the answer comes:
//! the kernel keeps it,
//! and no code here changes that.

/// Import the parent module's controller.
use crate::controller::Controller;
/// Import the cache handle,
/// which seals a track's name.
use crate::peakcache::CacheHandle;
/// Import the playback mode.
use crate::command::PlaybackMode;
/// Import the session record.
use crate::session::Session;
/// Import the owned path type.
use std::path::PathBuf;
/// Import the channel types for the stages of a quit and the sealed name.
use std::sync::mpsc::{
    self,
    Receiver,
    RecvTimeoutError,
    Sender,
};
/// Import the clock's length of time.
use std::time::Duration;

/// How long a quit waits for the engine thread to save the session
/// before saving what it last made known.
pub(super) const SESSION_SAVE_WAIT: Duration = Duration::from_secs(1);

/// How long the engine thread waits for the music folder to take what was measured and not yet written.
/// What it does not take is measured again at a later start.
const FOLDER_WRITE_WAIT: Duration = Duration::from_millis(500);

/// How long the quitting thread waits,
/// after the save,
/// for the engine thread to end.
pub(super) const ENGINE_END_WAIT: Duration = Duration::from_millis(750);

/// How long sealing the track's name may take in a quit without the engine.
const SEAL_WAIT: Duration = Duration::from_millis(200);

/// How long after the window closes the process is told to end,
/// whatever any thread does.
pub const PROCESS_EXIT_WAIT: Duration = Duration::from_secs(3);

/// What the engine thread reports while it quits.
pub(super) enum QuitStage {
    /// The session is saved.
    Saved,
    /// Everything is put away.
    Finished,
}

/// The place the engine last made known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceAtQuit = { root?: string; track?: string; positionSecs: number; volume: number; mode: PlaybackMode };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PlaceAtQuit {
    /// The open folder.
    root: Option<PathBuf>,
    /// The selected track,
    /// below that folder.
    track: Option<PathBuf>,
    /// Position in seconds.
    position_secs: f64,
    /// When that position was true,
    /// in nanoseconds since 1970.
    written_at_nanos: u64,
    /// Volume.
    volume: f32,
    /// Playback mode.
    playback_mode: PlaybackMode,
}

/// The quit methods of the controller.
impl Controller {
    /// Take the place as it is now,
    /// without asking any drive.
    pub(super) fn place_at_quit(&self) -> PlaceAtQuit {
        // What:     `and_then` runs the closure only when there is a track; `strip_prefix` cuts the folder off
        //           the front, `ok()` turns its refusal into `None`, and `map` copies the rest.
        // Why:      The session stores a track below its folder.
        // In TS you'd write (pseudocode):
        // ```ts
        // const track = current && root && current.startsWith(root) ? relative(root, current) : undefined;
        // ```
        let track: Option<PathBuf> = self.queue.current_path().and_then(|path| {
            let root: &PathBuf = self.source_root.as_ref()?;
            return path.strip_prefix(root).ok().map(|below| return below.to_path_buf())
        });
        return PlaceAtQuit {
            root: self.source_root.clone(),
            track,
            position_secs: self.audible_secs(),
            written_at_nanos: self.time_of_the_present_place(),
            volume: self.volume,
            playback_mode: self.queue.playback_mode(),
        }
    }

    /// Stop the sound,
    /// save,
    /// then give the music folder a moment for what is not written.
    pub(super) fn quit(
        mut self,
        stages: &Sender<QuitStage>,
    ) {
        // What:     `if let Some(output) = self.output.as_ref()` runs when there is a sound output, borrowed.
        // Why:      The sound stops before anything that can take time.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.output?.setPlaying(false);
        // ```
        if let Some(output) = self.output.as_ref() {
            output.set_playing(false);
        }
        self.save_session();
        // `let _ =` drops the answer: a closed channel means nobody waits.
        let _ = stages.send(QuitStage::Saved);
        self.flush_before_switch();
        if let Some(library) = self.music_folder_start.library.take() {
            library.close_within(FOLDER_WRITE_WAIT);
        }
        // `drop` frees the controller here, so the next line is true when it is sent.
        drop(self);
        let _ = stages.send(QuitStage::Finished);
    }
}

/// Put a known place over a stored session.
/// `sealed` is `None` when sealing the track's name did not answer:
/// the stored folder,
/// track and position then stay together as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionWithPlace(stored: Session, place: PlaceAtQuit, sealed?: { name?: string }): Session
/// ```
fn session_with_place(
    stored: Session,
    place: &PlaceAtQuit,
    sealed: Option<Option<String>>,
) -> Session {
    // What:     `stored.clone()` copies the stored record, which is still compared with below.
    // Why:      Everything the place does not name stays as stored.
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = { ...stored, volume: place.volume, playbackMode: place.mode };
    // ```
    let mut next: Session = stored.clone();
    next.volume = place.volume;
    next.playback_mode = place.playback_mode;
    // `let Some(..) = .. else` leaves when no folder is open: the stored one stays.
    let Some(root) = place.root.as_ref() else {
        return next;
    };
    if place.track.is_none() {
        next.source_root = Some(root.clone());
        if stored.source_root.as_ref() != Some(root) {
            next.position_secs = 0.0;
        }
        return next;
    }
    let Some(sealed_name) = sealed else {
        return next;
    };
    next.source_root = Some(root.clone());
    next.selected = None;
    // `if sealed_name.is_some()`: with no keystore the stored sealed name stays.
    if sealed_name.is_some() {
        next.selected_sealed = sealed_name;
    }
    next.position_secs = place.position_secs;
    next.position_written_at_nanos = Some(
        place
            .written_at_nanos
            .max(stored.position_written_at_nanos.unwrap_or(0)),
    );
    return next
}

/// Save the session from the place the engine last made known.
/// The name is sealed on a thread of its own,
/// so a held cache cannot hold the quit.
fn save_without_the_engine(
    place: &PlaceAtQuit,
    cache: &CacheHandle,
) {
    // `match` picks by whether a track is known.
    let sealed: Option<Option<String>> = match place.track.clone() {
        None => Some(None),
        Some(track) => {
            let (answer, answered) = mpsc::channel::<Option<String>>();
            let seal_cache: CacheHandle = cache.clone();
            // `move` hands the handle and the name to the new thread, which is never joined.
            std::thread::spawn(move || {
                let _ = answer.send(seal_cache.seal_selected(&track));
            });
            // `ok()` turns "no answer in time" into `None`.
            answered.recv_timeout(SEAL_WAIT).ok()
        }
    };
    if let Err(error) = session_with_place(Session::load(), place, sealed).save() {
        tracing::warn!(?error, "session save failed at quit");
    }
}

/// Wait for the engine thread's stages,
/// and save in its place when it does not.
pub(super) fn wait_for_the_engine(
    stages: &Receiver<QuitStage>,
    place: Option<PlaceAtQuit>,
    cache: &CacheHandle,
) {
    // `match` on what came within the wait.
    match stages.recv_timeout(SESSION_SAVE_WAIT) {
        Ok(QuitStage::Saved) => {
            let _ = stages.recv_timeout(ENGINE_END_WAIT);
        }
        Ok(QuitStage::Finished) | Err(RecvTimeoutError::Disconnected) => {}
        Err(RecvTimeoutError::Timeout) => {
            tracing::warn!(
                wait_ms = SESSION_SAVE_WAIT.as_millis(),
                "the engine thread did not answer the quit; saving the place it last made known"
            );
            if let Some(known) = place {
                save_without_the_engine(&known, cache);
            }
        }
    }
}

/// End the process `wait` from now,
/// from a thread of its own,
/// unless it has ended by itself:
/// whatever still waits for a drive or a session bus is left.
pub fn end_the_process_after(wait: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(wait);
        tracing::warn!("the app did not finish closing in time; ending the process");
        std::process::exit(0);
    });
}


#[cfg(test)]
#[path = "engine_quit_tests.rs"]
mod tests;
