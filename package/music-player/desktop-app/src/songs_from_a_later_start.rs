//! Every later start of the player goes to the player that already runs (D171,
//! D175).
//!
//! The first start that finds the application's name free takes it and serves later starts.
//! A later start with songs or a folder sends them to that holder and ends before it opens a window,
//! a cache or a sound output;
//! a later start without songs asks that holder to come forward and ends.
//! The running player receives the files or the empty activation as `Command::OpenNamedWithSavedSettings`,
//! whose engine reads the player's own saved auto-play setting and playback mode,
//! and brings its window forward or asks for attention.
//! It gives the name up as the first step of its quit.

/// Import the owned path type of a start's named songs.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The start's named songs are read as an owned list before the window exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import the shared owner of one value across threads.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     The holder is kept by the main function and by the closure the engine quit calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// Import the crate that talks to the session bus and the Windows pipe.
/// What:
///     `monochromatic_opened_files` is the in-repo crate for the single-instance hand-over;
///     `HandedOver`,
/// `Holding` and `Alone` are what a start became,
///     `STEP_BOUND` bounds one step,
///     `hand_over_or_serve` is the one entry point.
/// Why:
///     The player has no bus or pipe code of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Started, STEP_BOUND, hand_over_or_serve } from 'monochromatic-opened-files';
/// ```
use monochromatic_opened_files::{
    Holder,
    Opened,
    Started,
    STEP_BOUND,
    hand_over_or_serve,
};

/// Import the engine command a visit becomes.
/// What:
///     `Command` is everything the engine can be asked;
///     its `OpenNamedWithSavedSettings` variant carries named songs and the start-playing flag.
/// Why:
///     A delivered open becomes `Command::OpenNamedWithSavedSettings` on the running player's engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'music-player/command';
/// ```
use music_player::command::Command;
/// Import the engine's off-thread sender type.
/// What:
///     `CommandSender` is the cloneable handle to the engine's command queue and worker thread.
/// Why:
///     The delivered opens go to the engine from the helper thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandSender } from 'music-player/engine';
/// ```
use music_player::engine::CommandSender;

/// Import Slint's weak window handle.
/// What:
///     `slint::Weak<AppWindow>` is a reference to the window that does not keep it alive.
/// Why:
///     The helper thread and the delegate method must bring the window forward on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Weak } from 'slint';
/// ```
use slint::Weak;
/// Import the desktop window type.
/// What:
///     `AppWindow` is Slint's generated window handle;
///     the sibling `Window` is its platform window wrapper.
/// Why:
///     A weak handle to it lets the helper thread queue the bring-to-front on the UI thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from './app.slint';
/// ```
use crate::AppWindow;

/// Import the application's name.
/// What:
///     `identity::app_id()` answers the application id of this run,
///     the desktop entry's name without `.desktop`.
/// Why:
///     The same name is requested on Linux's bus or Windows's pipe and called by a later start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appId } from 'music-player/identity';
/// ```
use music_player::identity;

/// What became of this start's ask at startup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AtStart =
///   | { kind: 'handedOver' }
///   | { kind: 'holding'; holder: Holder }
///   | { kind: 'alone' };
/// ```
pub(crate) enum AtStart {
    /// Another start holds the name and took the files or the request to come forward;
    /// this start ends with success before building anything.
    HandedOver,
    /// This start took the name and serves later starts;
    /// it goes on as the player.
    Holding(
        /// The name on the bus or pipe,
        /// shared with the quit,
        /// which gives it up first.
        Arc<Holder>,
    ),
    /// There is no bus or pipe,
    /// or the holder refused or did not answer;
    /// this start goes on as its own player and serves nobody.
    Alone,
}

/// What:
///     `hand_over_at_start` asks for the application's name,
///     hands `paths` and `start_playing` to a running holder,
///     asks it to come forward when `paths` is empty,
///     or takes the name itself.
///     `&[PathBuf]` is a borrowed list of paths;
///     `bool` is whether `--start-playing` was given.
/// Why:
///     It is called once in `main` before any window,
///     cache or sound output exists;
///     `HandedOver` then ends the later start at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOverAtStart = (paths: string[], startPlaying: boolean): AtStart => {
///   const started = handOverOrServe(appId(), paths, startPlaying, STEP_BOUND);
///   switch (started.kind) { ... }
/// };
/// ```
pub(crate) fn hand_over_at_start(
    paths: &[PathBuf],
    start_playing: bool,
) -> AtStart {
    // What:     `match` maps the crate's three outcomes to this module's three outcomes.
    // Why:      The main function names only this module's vocabulary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = handOverOrServe(appId(), paths, startPlaying, STEP_BOUND);
    // ```
    return match hand_over_or_serve(identity::app_id(), paths, start_playing, STEP_BOUND) {
        Started::HandedOver => AtStart::HandedOver,
        Started::Holding(holder) => AtStart::Holding(Arc::new(holder)),
        Started::Alone => AtStart::Alone,
    };
}

/// What:
///     `deliver_opens_to` registers `sender` with `holder` for every open or activation a later start sends,
///     including those that arrived before the engine existed.
/// Why:
///     The running player takes the files as a visit,
///     whose settings the engine reads on its own thread,
///     so the callback reads no file when macOS calls it on the window's thread,
///     and brings its window forward for files and for an activation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deliverOpensTo = (holder: Holder, sender: CommandSender): void => {
///   holder.deliverTo((opened) => {
///     frontForALaterStart(app, opened.activationToken);
///     if (opened.paths.length === 0) return;
///     sender.send({ kind: 'openNamedWithSavedSettings', paths: opened.paths, startPlaying: opened.startPlaying });
///   });
/// };
/// ```
pub(crate) fn deliver_opens_to(
    holder: &Holder,
    sender: CommandSender,
    window: Weak<AppWindow>,
) {
    // What:     `holder.deliver_to(move |opened| ...)` stores the callback and calls it for each open.
    // Why:      The helper thread calls the callback later, after this function has returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holder.deliverTo((opened) => { ... });
    // ```
    holder.deliver_to(move |opened| {
        // What:     `let token = opened.activation_token.clone();` keeps the caller's token for the window's thread.
        // Why:      `visit_command` consumes the opened batch below,
        //           and bringing the window forward is queued on the UI thread with this copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const token = opened.activationToken;
        // ```
        let token: Option<String> = opened.activation_token.clone();
        // What:     `window.upgrade_in_event_loop(move |app| ...)` queues `front_for_a_later_start` on the window's thread.
        // Why:      The helper thread must not touch the window directly;
        //           a closed event loop simply ignores the queued call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const _ = window.upgradeInEventLoop((app) => { frontForALaterStart(app, token); });
        // ```
        // What:     `token_for_window` is a second owner of the same token for the queued callback.
        // Why:      The outer callback runs once per open, so it cannot hand its only token away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tokenForWindow = token;
        // ```
        let token_for_window: Option<String> = token.clone();
        let _ = window.upgrade_in_event_loop(move |app| {
            crate::ui_window_focus::front_for_a_later_start(app, token_for_window);
        });
        // What:     `if opened.paths.is_empty()` handles an `Activate` call from a start without files.
        // Why:      The window was already queued to come forward or ask for attention;
        //           there is no visit to send when no file was named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (opened.paths.length === 0) return;
        // ```
        if opened.paths.is_empty() {
            // What:     `tracing::debug!` records the activation and whether it carried a token.
            // Why:      The trial and a bug report can see which path brought the window forward.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.debug('the running player was asked to come forward', hasToken);
            // ```
            tracing::debug!(
                has_activation_token = opened.activation_token.is_some(),
                "the running player was asked to come forward"
            );
            // What:     `activation_command` returns `Command::Play` when the activation asked to play.
            // Why:      The running player goes on playing its paused deck and does nothing when playing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const command = activationCommand(opened);
            // if (command) sender.send(command);
            // ```
            if let Some(command) = activation_command(&opened) {
                sender.send(command);
            }
            return;
        }
        // What:     `opened.activation_token` is the caller's token, logged for diagnosis.
        // Why:      The log records whether a token reached the running player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasToken = opened.activationToken !== undefined;
        // ```
        tracing::debug!(
            has_activation_token = opened.activation_token.is_some(),
            files = opened.paths.len(),
            "the running player took songs from a later start"
        );
        // What:     `sender.send(visit_command(opened))` queues the visit on the engine thread and wakes it.
        // Why:      The engine reads the saved settings itself, so the window's thread reads no session file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sender.send(visitCommand(opened));
        // ```
        sender.send(visit_command(opened));
    });
}

/// What:
///     `listen_for_files_opened_in_finder` adds the macOS delegate method that receives
///     songs and folders a person opens in Finder,
///     after Slint has made its event loop and before it runs.
/// Why:
///     macOS sends `application:openURLs:` to the running app's delegate instead of starting a second program;
///     on Linux and Windows there is nothing to add and this does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listenForFilesOpenedInFinder = (): void => {
///   installMacosOpenHandler();
/// };
/// ```
pub(crate) fn listen_for_files_opened_in_finder() {
    // What:     `install_macos_open_handler()` asks for the method to be added.
    // Why:      The holder from `hand_over_or_serve` is already wired and shares the same delivery state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // installMacosOpenHandler();
    // ```
    monochromatic_opened_files::install_macos_open_handler();
}

/// What:
///     `activation_command` gives the command an empty activation sends to the engine.
/// Why:
///     A later start with `--start-playing` and no songs asks the running player to go on playing its paused deck;
///     one without the flag does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activationCommand(opened: Opened): Command | undefined {
///   return opened.start_playing ? { kind: 'play' } : undefined;
/// }
/// ```
pub(crate) fn activation_command(opened: &Opened) -> Option<Command> {
    // What:     `if opened.start_playing` returns the Play button's command.
    // Why:      The controller plays a paused loaded track and does nothing when already playing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return opened.startPlaying ? { kind: 'play' } : undefined;
    // ```
    if opened.start_playing {
        // What:     `Some(Command::Play)` asks the engine for explicit play.
        // Why:      It is the same command the Play button sends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'play' };
        // ```
        return Some(Command::Play);
    }
    // What:     `None` leaves the deck alone.
    // Why:      An activation without --start-playing only brings the window forward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `visit_command` turns one received open into the player's named visit,
///     whose settings the engine reads from the running player's session.
/// Why:
///     The mapping is one place,
///     so a test checks the visit without a bus or pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const visitCommand = (opened: Opened): Command => ({
///   kind: 'openNamedWithSavedSettings',
///   paths: opened.paths,
///   startPlaying: opened.startPlaying,
/// });
/// ```
pub(crate) fn visit_command(opened: Opened) -> Command {
    // What:     `Command::OpenNamedWithSavedSettings` carries the paths and the start-playing flag.
    // Why:      The engine reads the running player's saved settings on its own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'openNamedWithSavedSettings', paths: opened.paths, startPlaying: opened.startPlaying };
    // ```
    return Command::OpenNamedWithSavedSettings {
        paths: opened.paths,
        start_playing: opened.start_playing,
    };
}

/// Unit tests of the late-start hand-over,
/// in the sidecar file `songs_from_a_later_start_tests.rs`.
/// Role of the module:
/// songs a later start hands to the player that already runs (D171).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './songs_from_a_later_start_tests';
/// ```
#[cfg(test)]
#[path = "songs_from_a_later_start_tests.rs"]
mod tests;
