//! What the player does when the system refuses to watch the open folder.
//!
//! What:
//! a walk that ends asks the folder watcher whether any watch was refused,
//! the window is told once when one was,
//! and a focus change looks at the folder again at most once per floor.
//! Why:
//! a refused watch is silent,
//! so without this a song copied into the folder never appears and the person is told nothing.

/// Import the length of time the floor is written as.
/// What:
///     `Duration` is a length of time,
/// as opposed to `Instant`,
/// a point on a clock.
/// Why:
///     The shortest gap between two looks at a refused folder is named as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Import the update that tells the window whether a walk found the watch refused.
/// What:
///     `Update` is the engine-to-window message enum.
/// Why:
///     The window words the lasting notification from it (D148).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Update } from './command';
/// ```
use crate::command::Update;

/// Import the controller these methods extend.
/// What:
///     `Controller` owns the open folder,
/// its watcher and its queue.
/// Why:
///     Asking a walk's watcher and starting a new walk both change its state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;

/// The least time between two looks at the folder when the system refused its watch.
/// Why:
/// a walk of 1,000,000 files costs 10.6 s warm and 55 s cold (README,
/// "The window projection"),
/// so a focus change must not walk the folder again sooner than a minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_AGAIN_AFTER_A_REFUSED_WATCH = 60_000; // ms
/// ```
pub(crate) const LOOK_AGAIN_AFTER_A_REFUSED_WATCH: Duration = Duration::from_secs(60);

/// What the last walks found about the watcher and when the folder was last walked.
/// Why:
/// one value keeps the state that decides the notice and the floor together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchRefusal = { refused: boolean; reportedRefused: boolean; lastWalkNanos: number | null };
/// ```
#[derive(Default)]
pub(crate) struct WatchRefusal {
    /// Whether the watcher of the open folder was refused at the last walk that ended.
    pub(crate) refused: bool,
    /// Whether the window was last told that the watcher was refused.
    reported_refused: bool,
    /// When the last walk of the open folder ended,
    /// on the controller's listening clock.
    last_walk_nanos: Option<u64>,
}

/// Methods of the controller for a refused folder watch.
impl Controller {
    /// A walk of the open folder ended:
    /// ask the watcher whether it was refused,
    /// note when the walk ended,
    /// and tell the window only when the answer changed.
    /// Why:
    /// the crate records a refusal inside its `KnownFolders` handle,
    /// so asking once per finished walk is enough and a repeated walk says nothing new.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteWalkEnded(): void {
    ///   const refused = this.knownFolders?.wasRefused() ?? false;
    ///   this.watchRefusal.refused = refused;
    ///   this.watchRefusal.lastWalkNanos = this.listeningNowNanos();
    ///   if (refused !== this.watchRefusal.reportedRefused) { ... }
    /// }
    /// ```
    pub(crate) fn note_walk_ended(&mut self) {
        // What:     `match` on the option asks the handle only when there is one.
        // Why:      A single opened file or a test has no folder watcher to ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refused = this.knownFolders?.wasRefused() ?? false;
        // ```
        let refused: bool = match self.known_folders.as_ref() {
            Some(known) => known.was_refused(),
            None => false,
        };
        let now: u64 = self.listening_now_nanos();
        self.watch_refusal.refused = refused;
        self.watch_refusal.last_walk_nanos = Some(now);
        if refused == self.watch_refusal.reported_refused {
            tracing::debug!(
                refused,
                "a walk ended and the watcher's answer did not change"
            );
            return;
        }
        self.watch_refusal.reported_refused = refused;
        let name: String = match self.source_root.as_deref() {
            Some(root) => crate::controller_measures::display_name_of(root),
            None => String::new(),
        };
        self.emit(Update::FolderWatchRefused {
            name,
            refused,
        });
        tracing::info!(
            refused,
            "a walk ended; the window is told whether the folder watch was refused"
        );
    }

    /// A new watch was begun for an opened folder:
    /// forget what the last walk found until this folder's walk ends.
    /// Why:
    /// a refused folder replaced by another must not keep the old refusal while the new one is open.
    pub(crate) fn watch_started(&mut self) {
        self.watch_refusal.refused = false;
        self.watch_refusal.last_walk_nanos = None;
    }

    /// No folder is watched any more:
    /// forget the refusal and take its notification back when one was shown.
    /// Why:
    /// the lasting state is about the open folder,
    /// so closing it ends the state.
    pub(crate) fn forget_watch_refusal(&mut self) {
        self.watch_refusal.refused = false;
        self.watch_refusal.last_walk_nanos = None;
        if !self.watch_refusal.reported_refused {
            return;
        }
        self.watch_refusal.reported_refused = false;
        let name: String = match self.source_root.as_deref() {
            Some(root) => crate::controller_measures::display_name_of(root),
            None => String::new(),
        };
        self.emit(Update::FolderWatchRefused {
            name,
            refused: false,
        });
    }

    /// The window came to the front:
    /// look at the folder again when its watch was refused,
    /// but not sooner than the floor after the last walk.
    /// Why:
    /// with a refused watch no event names a new song,
    /// while a walk of a million files at every focus change is too costly.
    pub(crate) fn look_again_when_the_window_comes_back(&mut self) {
        if !self.watch_refusal.refused {
            return;
        }
        if self.music_folder_start.folder_gone || self.a_drive_is_leaving() {
            return;
        }
        let now: u64 = self.listening_now_nanos();
        // What:     `if let Some(last) = ... && ...` runs only when a walk ended before and the floor passed.
        // Why:      Two focus changes in a moment must not start two walks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lastWalk !== null && now - lastWalk < LOOK_AGAIN_AFTER_A_REFUSED_WATCH_MS) return;
        // ```
        if let Some(last) = self.watch_refusal.last_walk_nanos
            && u128::from(now.saturating_sub(last)) < LOOK_AGAIN_AFTER_A_REFUSED_WATCH.as_nanos()
        {
            tracing::debug!("the window came back before the floor since the last walk");
            return;
        }
        // The watch is registered again first, so a system limit that has since been lifted lets it stand again.
        self.rewatch_source_root();
        self.watch_refusal.last_walk_nanos = Some(now);
        tracing::info!("the window came back; the refused watch makes the folder be walked again");
        self.rescan_everything();
    }
}

/// Tests of a refused watch and the look that follows a focus change.
#[cfg(test)]
#[path = "controller_watch_refused_tests.rs"]
mod tests;
