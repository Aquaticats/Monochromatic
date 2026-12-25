//! Songs a later start of the player hands to the player that already runs (D171).
//!
//! The first start that finds the application's bus name free takes it and serves later starts.
//! A later start with songs sends them to that holder and ends before it opens a window,
//! a cache or a sound output.
//! The running player receives them as `Command::OpenNamed`,
//! with its own saved auto-play setting and playback mode,
//! and gives the bus name up as the first step of its quit.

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

/// Import the crate that talks to the session bus.
/// What:
///     `monochromatic_opened_files` is the in-repo crate for the single-instance
///     `org.freedesktop.Application` hand-over;
///     `HandedOver`,
/// `Holding` and `Alone` are what a start became,
///     `STEP_BOUND` bounds one bus step,
///     `hand_over_or_serve` is the one entry point.
/// Why:
///     The player has no bus code of its own;
///     the crate answers "no bus" on macOS and Windows.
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
///     its `OpenNamed` variant carries named songs and the saved settings.
/// Why:
///     A delivered open becomes `Command::OpenNamed` on the running player's engine.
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
///     The delivered opens go to the engine from the bus helper thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandSender } from 'music-player/engine';
/// ```
use music_player::engine::CommandSender;
/// Import the saved session record.
/// What:
///     `Session` holds the saved playback mode and Auto-play on select setting.
/// Why:
///     A handed-over visit takes the running player's saved settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from 'music-player/session';
/// ```
use music_player::session::Session;

/// Import Slint's weak window handle and component trait.
/// What:
///     `slint::Weak<AppWindow>` is a reference to the window that does not keep it alive;
///     `ComponentHandle` gives the window handle its `as_weak` and event-loop delivery methods.
/// Why:
///     The bus callback runs on zbus's helper thread,
///     and bringing the window forward must happen on the window's own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Weak } from 'slint';
/// ```
use slint::{
    ComponentHandle,
    Weak,
};
/// Import the desktop window type.
/// What:
///     `AppWindow` is Slint's generated window handle;
///     the sibling `Window` is its platform window wrapper.
/// Why:
///     A weak handle to it lets the bus thread queue the bring-to-front on the UI thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from './app.slint';
/// ```
use crate::AppWindow;

/// Import the application's bus name.
/// What:
///     `identity::app_id()` answers the application id of this run,
///     the desktop entry's name without `.desktop`.
/// Why:
///     The same name is requested on the bus and called by a later start.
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
    /// Another start holds the name and took the named songs;
    /// this start ends with success before building anything.
    HandedOver,
    /// This start took the name and serves later starts;
    /// it goes on as the player.
    Holding(Arc<Holder>),
    /// There is no bus,
    /// or the name was taken and this start had no songs to hand over,
    /// or the holder refused or did not answer;
    /// this start goes on as its own player and serves nobody.
    Alone,
}

/// What:
///     `hand_over_at_start` asks the session bus for the application's name,
///     hands `paths` to a running holder,
///     or takes the name itself.
///     `&[PathBuf]` is a borrowed list of paths.
/// Why:
///     It is called once in `main` before any window,
///     cache or sound output exists;
///     `HandedOver` then ends the second start at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOverAtStart = (paths: string[]): AtStart => {
///   const started = handOverOrServe(appId(), paths, STEP_BOUND);
///   switch (started.kind) { ... }
/// };
/// ```
pub(crate) fn hand_over_at_start(paths: &[PathBuf]) -> AtStart {
    // What:     `match` maps the crate's three outcomes to this module's three outcomes.
    // Why:      The main function names only this module's vocabulary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = handOverOrServe(appId(), paths, STEP_BOUND);
    // ```
    return match hand_over_or_serve(identity::app_id(), paths, STEP_BOUND) {
        Started::HandedOver => AtStart::HandedOver,
        Started::Holding(holder) => AtStart::Holding(Arc::new(holder)),
        Started::Alone => AtStart::Alone,
    };
}

/// What:
///     `release_name_on_quit` makes the action that gives `holder`'s bus name up.
///     `&Arc<Holder>` is a borrowed shared owner.
/// Why:
///     The engine's quit calls this action as its first step,
///     from the window's thread or from a media control's thread;
///     a start that comes next then takes the name and opens its own window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releaseNameOnQuit = (holder: Holder): (() => void) => {
///   return () => holder.releaseName();
/// };
/// ```
pub(crate) fn release_name_on_quit(holder: &Arc<Holder>) -> Arc<dyn Fn() + Send + Sync> {
    // What:     `Arc::clone(holder)` is another owner of the same holder for the closure.
    // Why:      The closure outlives this call and may run on another thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = holder;
    // ```
    let kept: Arc<Holder> = Arc::clone(holder);
    // What:     `Arc::new(move || kept.release_name())` boxes the callable behind a shared owner.
    // Why:      `EngineQuit` clones its first-step action to every handle that may quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return () => kept.releaseName();
    // ```
    return Arc::new(move || kept.release_name());
}

/// What:
///     `deliver_opens_to` registers `sender` with `holder` for every open a later start sends,
///     including those that arrived before the engine existed.
/// Why:
///     The running player takes the songs as a visit,
///     with its own saved Auto-play on select setting and playback mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deliverOpensTo = (holder: Holder, sender: CommandSender): void => {
///   holder.deliverTo((opened) => {
///     const session = Session.load();
///     sender.send({
///       kind: 'openNamed',
///       paths: opened.paths,
///       startPlaying: false,
///       autoPlay: session.autoPlayOnSelect,
///       playbackMode: session.playbackMode,
///     });
///   });
/// };
/// ```
pub(crate) fn deliver_opens_to(
    holder: &Holder,
    sender: CommandSender,
    window: Weak<AppWindow>,
) {
    // What:     `holder.deliver_to(move |opened| ...)` stores the callback and calls it for each open.
    // Why:      The bus helper thread calls the callback later, after this function has returned.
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
        // Why:      The bus helper thread must not touch the window directly;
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
        // What:     `Session::load()` reads the running player's saved settings.
        // Why:      The visit uses the running player's mode and auto-play setting, not the later start's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const session = Session.load();
        // ```
        let session: Session = Session::load();
        // What:     `sender.send(visit_command(opened, &session))` queues the visit on the engine thread and wakes it.
        // Why:      The controller treats it as any named visit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sender.send(visitCommand(opened, session));
        // ```
        sender.send(visit_command(opened, &session));
    });
}

/// What:
///     `visit_command` turns one received open into the player's named visit,
///     with the running player's `session` settings.
///     `&Session` is a borrowed session record.
/// Why:
///     The mapping is one place,
///     so a test checks the visit without a bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const visitCommand = (opened: Opened, session: Session): Command => ({
///   kind: 'openNamed',
///   paths: opened.paths,
///   startPlaying: false,
///   autoPlay: session.autoPlayOnSelect,
///   playbackMode: session.playbackMode,
/// });
/// ```
pub(crate) fn visit_command(
    opened: Opened,
    session: &Session,
) -> Command {
    // What:     `Command::OpenNamed { .. }` carries the paths, no `--start-playing`, and the saved settings.
    // Why:      The visit plays only as the running player's Auto-play on select setting says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'openNamed', paths: opened.paths, startPlaying: false, autoPlay: session.autoPlayOnSelect, playbackMode: session.playbackMode };
    // ```
    return Command::OpenNamed {
        paths: opened.paths,
        start_playing: false,
        auto_play: session.auto_play_on_select,
        playback_mode: session.playback_mode,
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
