//! The controller's command dispatch:
//!  every UI `Command`,
//!  applied to the state machine in one exhaustive `match`.
//!
//! What:
//! `handle_command` is the single entry for a command that arrives from the window,
//!  run on the engine's own thread.
//! Why:
//! the dispatch is one long decision table that reads on its own,
//!  so it lives beside the state it mutates rather than inside `controller.rs`;
//! it reaches the same `Controller` type through `crate::controller`.

/// Imports the UI-to-engine message enum whose every variant this dispatch answers.
use crate::command::Command;
/// Imports the engine-to-UI message enum that the arms emit back to the window.
use crate::command::Update;

/// Imports the controller whose command handling this module extends.
use crate::controller::Controller;
/// Import the saved session record.
/// What:
///     `Session` holds the running player's saved Auto-play on select setting and playback mode.
/// Why:
///     The engine reads them on its own thread for songs a later start handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './session.ts';
/// ```
use crate::session::Session;

/// What:
///      `impl Controller { ... }`.
///  The command half of the controller's behaviour.
/// Why:
///       Every window action lands here and becomes state changes,
///  loads,
///  or emits,
///  kept apart from the state the struct holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Controller { handleCommand(command: Command): void { /* one switch over every command */ } }
/// ```
impl Controller {
    /// What:
    ///      `pub(crate) fn handle_command(&mut self, command: Command)`.
    ///  Apply one UI command.
    ///  `pub(crate)` so `engine::run` can call it.
    /// Why:
    ///       The core of UI control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handleCommand(command: Command): void { ... }
    /// ```
    pub(crate) fn handle_command(
        &mut self,
        command: Command,
    ) {
        // What:     `match command { ... }`. Dispatch on the command variant (exhaustive
        //           over every `Command`).
        // Why:      Each command does a different thing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (command.kind) { ... }
        // ```
        // What only the whole list can answer waits for the list of a press that is still being made.
        // What:     `let Some(ready) = ... else` binds the command when it comes back and leaves when it was kept.
        // Why:      A kept command is answered later, when the list is there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ready = this.holdForTheList(command); if (ready === undefined) return;
        // ```
        let Some(ready) = self.hold_for_the_list(command) else {
            return;
        };
        match ready {
            // What:     `Command::OpenRoot { root, select, play } => { ... }`. STRUCT-variant
            //           pattern: destructure `root`, `select` and `play`. Set `root` as
            //           the Source Root, scan it into the queue, preselect `select` when
            //           Some, and play only when `play` is true and the load succeeded.
            // Why:      Opening replaces the queue; the launch auto-load loads paused.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "openRoot": { const { root, select, play } = command; ... }
            // ```
            Command::OpenRoot {
                root,
                select,
                play,
            } => {
                // What:     `take()` moves the wait out and leaves none; `is_some()` says whether there was one.
                // Why:      A chosen folder replaces the one waited for,
                //           and the window leaves the words about it at once.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.folderWait) { this.folderWait = undefined; this.emit({ kind: 'reading', name }); }
                // ```
                if self.folder_wait.take().is_some() {
                    self.emit(Update::Reading {
                        name: crate::controller_measures::display_name_of(&root),
                    });
                }
                // What:     Start the async cached open when the folder has a cache beside it.
                // Why:      the saved list shows before any walk, and a slow folder never blocks the engine.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.startOpenRootWithCache(root, select, play)) break; this.openRootPlain(root, select, play);
                // ```
                // A chosen folder is saved at once (controller_chosen_folder.rs).
                // The old folder gets its place before the session names the new one.
                self.leave_the_folder();
                // A folder chosen in the window ends a visit: it is the chosen one from here on.
                self.music_folder_start.away_from_the_chosen_folder = false;
                self.keep_a_chosen_folder(&root);
                if !self.start_open_root_with_cache(&root, select.clone(), play) {
                    self.open_root_plain(root, select, play);
                }
            }
            // What:     `Command::TogglePlay => self.toggle_playing()`. Pause when playing, otherwise start (see
            //           `controller_flow.rs`).
            // Why:      The play/pause button; with nothing loaded it starts the first track instead of flipping to Pause.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "togglePlay": this.setPlaying(!this.playing); break;
            // ```
            Command::TogglePlay => {
                self.toggle_playing();
                self.answer_play_without_sound_output();
            }
            // What:     `Command::Play => self.start_playing()`. Explicit play.
            // Why:      Explicit play command; with nothing loaded it starts the first track.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "play": this.setPlaying(true); break;
            // ```
            Command::Play => {
                // What:     A paused deck starts; a press on a playing deck changes no playback state.
                // Why:      An activation while already playing leaves the music on its track and asks for a lost output.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!this.playing) this.startPlaying();
                // this.answerPlayWithoutSoundOutput();
                // ```
                if !self.audio.is_playing() {
                    self.start_playing();
                }
                self.answer_play_without_sound_output();
            }
            // What:     `Command::Pause => self.set_playing(false)`. Explicit pause.
            // Why:      Explicit pause command.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "pause": this.setPlaying(false); break;
            // ```
            Command::Pause => self.set_playing(false),
            // What:     `Command::Next => { ... }`. Advance (not a natural end) and load.
            // Why:      Next button.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "next": { const moved = this.queue.advance(false); this.afterMove(moved); break; }
            // ```
            Command::Next => {
                // What:     `let moved = self.queue.advance(false);`. Step forward. `false`
                //           means "not a natural track end".
                // Why:      Decide whether to load or stop.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const moved = this.queue.advance(false);
                // ```
                let before = self.queue.current_index();
                let moved = self.queue.advance(false);
                // With the folder away a track not in memory is not moved to; the window says why.
                if self.refused_because_folder_gone(before) {
                    return;
                }
                // What:     `self.after_move(moved);`. Load the new current or stop.
                // Why:      Shared follow-up.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.afterMove(moved);
                // ```
                self.after_move(moved);
            }
            // What:     `Command::Prev => { ... }`. Step backward and load.
            // Why:      Previous button.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "prev": { const moved = this.queue.prev(); this.afterMove(moved); break; }
            // ```
            Command::Prev => {
                // What:     `let moved = self.queue.prev();`. Step back.
                // Why:      Get the previous index, if any.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const moved = this.queue.prev();
                // ```
                let before = self.queue.current_index();
                let moved = self.queue.prev();
                // As for Next.
                if self.refused_because_folder_gone(before) {
                    return;
                }
                // What:     `self.after_move(moved);`. Load or stop.
                // Why:      Shared follow-up.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.afterMove(moved);
                // ```
                self.after_move(moved);
            }
            // What:     `Command::SelectIndex(index) => { ... }`. Tuple-variant pattern
            //           binding `index`. Make a queue slot current and load it PAUSED,
            //           without starting playback.
            // Why:      A single click selects (and pauses); only a click on the
            //           already-selected row plays it (via a follow-up `TogglePlay`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "selectIndex": { const { index } = command; if (this.queue.playIndex(index) != null) { ... } break; }
            // ```
            Command::SelectIndex(index) => {
                // A row among the batches of a folder still being opened is chosen once its list is installed.
                if self.press_walked_row(index) {
                    return;
                }
                self.select_row(index);
            }
            Command::PressRow {
                row,
                path,
                activation,
            } => self.press_row(row, &path, activation),
            Command::SelectPage(identity) => {
                self.queue.set_page(&identity);
                self.tell_startable_tracks();
            }
            // What:     `Command::Seek(secs) => self.seek(secs)`. Tuple-variant binding
            //           `secs`; jump within the track.
            // Why:      Seek bar drag.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "seek": this.seek(command.secs); break;
            // ```
            Command::Seek(secs) => self.seek(secs),
            // What:     `Command::SetAppVolume(percent)` sets the app's own volume on the sound path.
            // Why:      The Settings slider is heard while it moves, after the song's level and clamp.
            // In TS you'd write (pseudocode):
            // ```ts
            // case "setAppVolume": this.audio.setAppVolumePercent(command.percent); break;
            // ```
            Command::SetAppVolume(percent) => self.audio.set_app_volume_percent(percent),
            // What:     `Command::SetPlaybackMode(mode) => { ... }`. Set the playback mode.
            // Why:      The four-state mode control: Repeat, InOrder, ShufflePage and ShuffleAll.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "setPlaybackMode": { this.queue.setPlaybackMode(command.mode); this.emit({ kind: "playbackMode", mode: command.mode }); break; }
            // ```
            Command::SetPlaybackMode(mode) => {
                self.queue.set_playback_mode(mode);
                self.emit(Update::PlaybackMode(mode));
            }
            Command::SetPageScope(indices) => {
                self.queue.set_page_scope(indices);
                // What:     Tell the actor the new open page's startable tracks without waiting.
                // Why:      A changed page changes which gains the table fills first.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.tellStartableTracks();
                // ```
                self.tell_startable_tracks();
            }
            Command::SetVisibleTracks(indices) => {
                self.lookup_visible_tracks(&indices);
            }
            // What:     `Command::Restore { root, selected, position, playback_mode }`.
            //           Reinstate a saved session, loading the selected track PAUSED at the saved
            //           position, with the walk and keystore running on worker threads.
            // Why:      Resume where the user left off without waiting for a whole large walk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "restore": { const { root, selected, position, playbackMode } = command; this.startRestore(root, selected, position, playbackMode); break; }
            // ```
            Command::Restore {
                root,
                selected,
                position,
                playback_mode,
            } => self.start_restore(root, selected, position, playback_mode),
            // What:     `Command::Rescan => self.rescan_everything()`. Walk the Source Root again and refresh every track.
            // Why:      The watcher sends it after lost events and after a registration; see `controller_refresh.rs`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "rescan": this.rescanEverything(); break;
            // ```
            Command::Rescan => self.rescan_everything(),
            // What:     `Command::SourceChanged(change) => self.handle_source_changed(change)`. Refresh what the watcher named.
            // Why:      D113: the cost of a refresh follows what changed, not the size of the library.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "sourceChanged": this.handleSourceChanged(command.change); break;
            // ```
            Command::SourceChanged(change) => self.handle_source_changed(change),
            // What:     `Command::Quit => {}`. Empty arm: handled in `run`'s drain loop;
            //           this keeps the match exhaustive.
            // Why:      Rust requires every variant to be matched.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "quit": break; // handled in run()'s drain loop
            // ```
            Command::SweepReport(report) => self.handle_sweep_report(report),
            // What:     The arm takes the saved place apart into its named parts.
            // Why:      The settings apply at once; the folder is restored when the looking thread finds it.
            // In TS you'd write (pseudocode):
            // ```ts
            // this.takeSavedMode(mode); this.restoreWhenThere(root, position);
            // ```
            Command::RestoreWhenThere {
                root,
                position,
                playback_mode,
            } => {
                self.take_saved_mode(playback_mode);
                self.restore_when_there(root, position);
            }
            // The same for a player that never had a folder.
            Command::RestoreDefault {
                find,
                playback_mode,
            } => {
                self.take_saved_mode(playback_mode);
                self.restore_default_folder(find);
            }
            // The command line's path is told apart on the looking thread.
            Command::OpenNamed {
                paths,
                start_playing,
                auto_play,
                playback_mode,
            } => {
                self.take_saved_mode(playback_mode);
                self.open_named(paths, start_playing, auto_play);
            }
            // What:     `Command::OpenNamedWithSavedSettings { paths, start_playing }` reads the session on the engine thread.
            // Why:      On macOS the open callback that sends this runs on the window's thread;
            //           reading the session file there would put file I/O on it.
            //           The later start's `--start-playing` reaches the visit.
            // In TS you'd write (pseudocode):
            // ```ts
            // case "openNamedWithSavedSettings": {
            //   const session = Session.load();
            //   this.takeSavedMode(session.playbackMode);
            //   this.openNamed(paths, startPlaying, session.autoPlayOnSelect);
            // }
            // ```
            Command::OpenNamedWithSavedSettings {
                paths,
                start_playing,
            } => {
                let session: Session = Session::load();
                self.take_saved_mode(session.playback_mode);
                self.open_named(paths, start_playing, session.auto_play_on_select);
            }
            Command::RetryKeystoreUnlock => self.peaks.retry_unlock(),
            Command::WatchFileDetails(path) => self.watch_file_details(path),
            Command::Quit => {}
            Command::WindowLostFront => self.flush_listening_state_now(),
        }
        // A test build waits here for the drive's answer, so the next line of a test reads the result.
        #[cfg(test)]
        {
            self.await_folder_answers_in_a_test();
            self.await_the_look_in_a_test();
        }
    }
}
