//! The playing flag and the messages that follow a track change:
//! `set_playing` mirrors play and pause,
//! `emit_no_track` clears the deck,
//! and `after_move` loads the moved-to track or stops at the scope's end.

/// Import the engine-to-window message enum these methods emit.
/// What:
///     `Update` is one message the controller sends to the window.
/// Why:
///     the playing flag and the empty deck are sent as updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from "./command";
/// ```
use crate::command::Update;

/// Import the controller state struct these methods extend.
/// What:
///     `Controller` owns the playing flag and the queue.
/// Why:
///     the methods change that state and tell the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Controller } from "./controller";
/// ```
use crate::controller::Controller;

/// Playing-flag and track-move methods added to `Controller`.
impl Controller {
    /// What:
    ///      `fn set_playing(&mut self, on: bool)`.
    ///  Set the flag and tell the UI.
    /// Why:
    ///       Keep the play/pause button in sync.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPlaying(on: boolean): void { ... }
    /// ```
    pub(crate) fn set_playing(
        &mut self,
        on: bool,
    ) {
        // What:     No wait before marking playback on. A pending true-peak measurement
        //           keeps the fallback gain, and the engine loop swaps the exact gain in later.
        // Why:      Play from pause must not add up to a second of silence while the
        //           measurement runs, since the ring buffer is empty at that point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // no wait: the fallback gain is already in place
        // ```
        // What:     `self.playing = on;`. Update the gate.
        // Why:      Pump respects it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playing = on;
        // ```
        let was_playing: bool = self.audio.is_playing();
        self.audio.set_playing(on);
        // Nothing is waited for when playback stops.
        if !on {
            self.heard_until_sound = None;
        }
        if was_playing && !on {
            self.flush_listening_state_now();
        }
        // What:     `if let Some(output) = self.keeper.output() { output.set_playing(on); }`.
        //           Tell the audio output (no-op in silent mode). `output()` borrows the
        //           keeper's output as `Option<&dyn SoundOutput>`.
        // Why:      The realtime callback reacts instantly: on pause it stops draining the
        //           ring buffer and emits silence, so buffered audio does not keep playing
        //           (the pause-delay bug).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.keeper.output()?.setPlaying(on);
        // ```
        if let Some(output) = self.keeper.output() {
            output.set_playing(on);
        }
        // What:     `self.emit(Update::Playing(on));`. Mirror to the UI.
        // Why:      Visual state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emit({ kind: "playing", on });
        // ```
        self.emit(Update::Playing(on));
    }

    /// What:
    ///      `fn emit_no_track(&self)`.
    ///  Tell the UI that NOTHING is current:
    ///  a cleared now-playing label and a reset seek bar.
    ///  `&self` is a SHARED (read-only) borrow
    ///           (we only send messages,
    ///  never mutate state here).
    /// Why:
    ///       The desktop's `current-index` and `track-name` UI properties change ONLY via a `NowPlaying` emit,
    ///  so clearing the queue cursor is not enough;
    ///  we must also push the "nothing playing" view on a normal open or a no-selection restore.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitNoTrack(): void {
    ///   this.emit({ kind: "nowPlaying", index: null, name: "", duration: 0 });
    ///   this.emit({ kind: "position", secs: 0 });
    /// }
    /// ```
    pub(crate) fn emit_no_track(&self) {
        // What:     `self.emit(Update::NowPlaying { index: None, name: String::new(), duration: 0.0 });`.
        //           Struct-variant literal: `index: None` is the absent `Option<usize>` (the UI
        //           maps it to its -1 "no highlight" sentinel); `String::new()` builds a fresh
        //           empty OWNED `String` (sibling: a borrowed `&str`; the field is owned); and
        //           `0.0` is an `f64` zero duration.
        // Why:      Blank the now-playing label (the window title then falls back to "Music
        //           Player") and drop any row highlight.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emit({ kind: "nowPlaying", index: null, name: "", duration: 0 });
        // ```
        self.emit(Update::NowPlaying {
            index: None,
            name: String::new(),
            duration: 0.0,
        });
        // What:     `self.emit(Update::Position(0.0));`. Tuple-variant carrying an `f64` `0.0`.
        // Why:      Snap the seek bar to the start so no stale position lingers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emit({ kind: "position", secs: 0 });
        // ```
        self.emit(Update::Position(0.0));
    }

    /// What:
    ///      `pub(crate) fn after_move(&mut self, moved: Option<usize>)`.
    ///  Shared follow-up for Next/Prev/natural-end:
    ///  load the new current track,
    ///  or stop at the end.
    ///  `pub(crate)` so `on_track_end` (in `controller_audio.rs`) can call it.
    /// Why:
    ///       Avoid duplicating the load-or-stop logic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// afterMove(moved: number | null): void { ... }
    /// ```
    pub(crate) fn after_move(
        &mut self,
        moved: Option<usize>,
    ) {
        // What:     `match moved { ... }`. `Some` = a track to load; `None` = end.
        // Why:      Two outcomes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (moved != null) { ... } else { ... }
        // ```
        match moved {
            // What:     `Some(_) => { if !self.load_current() { self.set_playing(false); } }`.
            //           Load it; stop if loading failed. `_` ignores the index.
            // Why:      Keep the current playing state when a track loads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.loadCurrent()) this.setPlaying(false);
            // ```
            Some(_) => self.load_after_a_move(),
            // What:     `None => self.stop_at_scope_end()`. Nothing follows: stop, and put the cursor back on the first
            //           track of the scope, loaded and paused.
            // Why:      D2: In order stops at the end of the folder. Play then starts the folder again from the top.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // else this.stopAtScopeEnd();
            // ```
            None => self.stop_at_scope_end(),
        }
    }
}
