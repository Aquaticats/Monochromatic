//! The media controls feed:
//! what the deck shows goes to the system's media controls and media keys (D160),
//! and what those ask is done the way the app's own buttons do it.
//! The system is talked to by the crate `monochromatic-media-controls` on a thread of its own;
//! this file only reads the window and hands over.

/// Import the cell that hands its content out and takes it back.
/// What:
///     `Cell` is a box from the standard library whose content may be replaced through a read-only handle.
///     Unlike `RefCell` it never lends the content:
///     it is moved out whole and put back.
/// Why:
///     The feed is kept in a per-thread variable,
///     which hands out read-only handles only,
///     and nothing is lent that a second reader could meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be changed, so there is nothing to import.
/// ```
use std::cell::Cell;
/// Import the shared owner of one value on one thread.
/// What:
///     `Rc` counts its owners and frees the value when the last one goes.
/// It cannot cross threads.
/// Why:
///     The engine is already owned this way by the window's button handlers,
/// and the feed is one more owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference is shared, so there is nothing to import.
/// ```
use std::rc::Rc;
/// Import the span of time.
/// What:
///     `Duration` is the standard library's length of time.
/// Why:
///     The controls take a track's length and position as this,
/// and the window holds seconds as numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds, so there is nothing to import.
/// ```
use std::time::Duration;

/// Import the description of the player the system shows.
/// What:
///     `Identity` holds the app's name and the ids the system knows it by.
/// Why:
///     The controls need it once,
/// when they are made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from '@monochromatic-dev/media-controls-core';
/// ```
use monochromatic_media_controls::Identity;
/// Import the handle of the thread that talks to the system.
/// What:
///     `MediaControlsThread` takes publications and returns at once;
/// it has no timer.
/// Why:
///     The window's thread must never wait for a session bus or a system service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MediaControlsThread } from '@monochromatic-dev/media-controls-core';
/// ```
use monochromatic_media_controls::MediaControlsThread;
/// Import what one publication says.
/// What:
///     `NowPlaying` holds the track's number,
/// texts,
/// length,
/// position and whether it plays.
/// Why:
///     This file builds one from the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NowPlaying } from '@monochromatic-dev/media-controls-core';
/// ```
use monochromatic_media_controls::NowPlaying;
/// Import what a button of the system asks for.
/// What:
///     `Request` is one of a fixed set of cases:
/// play,
/// pause,
/// next and so on.
/// Why:
///     Each case is answered here as the matching button of the window is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/media-controls-core';
/// ```
use monochromatic_media_controls::Request;
/// Import the messages the engine takes (`src/command.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Command } from './command';
/// ```
use music_player::command::Command;
/// Import the quit that a thread other than the window's can run,
/// and how long the window has for one.
/// What:
///     `EngineQuit` is the engine's quit apart from the window;
///     `WINDOW_LEAVE_WAIT` is how long the window has to leave its event loop.
/// Why:
///     The quit of a media control must end the app even when the window cannot close.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EngineQuit, WINDOW_LEAVE_WAIT } from './engine';
/// ```
use music_player::engine::{
    EngineQuit,
    WINDOW_LEAVE_WAIT,
};
/// Import the names the desktop knows the player by (`src/identity.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as identity from './identity';
/// ```
use music_player::identity;
/// What:
///     `deck_folder_label` names the folder around a track,
///     or the label given for a track with none.
/// Why:
///     The system's controls name the opened folder where the deck names a letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deckFolderLabel } from "./track_entries";
/// ```
use music_player::track_entries::deck_folder_label;
/// Import the trait that gives a window its `as_weak` handle.
/// What:
///     `ComponentHandle` is Slint's set of methods every generated window type has.
/// Why:
///     Without it in scope `app.as_weak()` does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new WeakRef(app)`, so there is nothing to import.
/// ```
use slint::ComponentHandle;
/// Import the flag two threads read and write without taking turns.
/// What:
///     `AtomicBool` is a `bool` that several threads may read and write at once;
///     `Ordering` says what else a reader of it is sure to see.
/// Why:
///     The thread of a media control's quit asks whether the window left its event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: there is one thread, so a plain boolean does.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Import the window type Slint generates from `ui/app_window.slint`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from './main';
/// ```
use crate::AppWindow;
/// Import what the buttons send their commands to (`src/ui_host.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Host } from './ui_host';
/// ```
use crate::ui_host::Host;
/// What:
///     `read_screen` lends the window thread's screen state for reading.
/// Why:
///     The opened folder's name is kept there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readScreen } from "./ui_screen";
/// ```
use crate::ui_screen::read_screen;

/// What:
///     `trait Publisher` is an interface with one method.
/// Why:
///     Window tests put a list in the place of the real controls,
///     so no test reaches a session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Publisher { publish(nowPlaying: NowPlaying | undefined): void }
/// ```
pub(crate) trait Publisher {
    /// Take what the deck shows now;
    /// `None` (TS `undefined`) takes the player out of the system's controls.
    /// The answer is `false` when the publication could not be taken and has to be offered again,
    /// as on Windows before the window has a handle (`src/media_controls_start.rs`).
    fn publish(
        &self,
        now_playing: Option<NowPlaying>,
    ) -> bool;
}

/// The real controls are a publisher.
impl Publisher for MediaControlsThread {
    /// Hand over to the crate's thread,
    /// which returns at once.
    fn publish(
        &self,
        now_playing: Option<NowPlaying>,
    ) -> bool {
        // What:     `MediaControlsThread::publish(self, ...)` names the type's own method, not this trait's.
        // Why:      Both are called `publish`; the plain form would read as calling itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // MediaControlsThread.prototype.publish.call(this, nowPlaying);
        // ```
        MediaControlsThread::publish(self, now_playing);
        // The crate's thread takes every publication.
        return true;
    }
}

/// What:
///     A record of what the feed holds.
///     `slint::Weak` is a handle that does not keep the window alive;
///     `Rc<dyn Host>` is a shared handle to anything that is a `Host`;
///     `Box<dyn Publisher>` is the only owner of anything that is a `Publisher`;
///     `Option<NowPlaying>` is "a publication or nothing".
/// Why:
///     A request needs the window and the host,
///     and a publication needs what was told last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Feed = { window: WeakRef<AppWindow>; host: Host; publisher: Publisher;
///   told?: NowPlaying; trackName: string; trackNumber: number };
/// ```
struct Feed {
    /// The window a request is pressed on.
    window: slint::Weak<AppWindow>,
    /// Where commands go;
    /// the engine in the app.
    host: Rc<dyn Host>,
    /// The controls.
    publisher: Box<dyn Publisher>,
    /// The last publication,
    /// so an unchanged one is not handed over again.
    told: Option<NowPlaying>,
    /// The track the number stands for.
    track_name: String,
    /// Raised each time another track is on;
    /// `u64` (not `usize`) is the crate's field type.
    track_number: u64,
}

/// Whether the window has left its event loop.
/// What:
///     `static` is one value for the whole program.
/// Why:
///     The window's thread sets it and the thread of a press reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let windowLeft = false;
/// ```
static WINDOW_LEFT: AtomicBool = AtomicBool::new(false);

// What:     `thread_local!` gives each thread its own copy of a global variable. `const { ... }` is its starting
//           value, known while the program is built: no feed.
// Why:      The window and `Rc` may only be used on the window's thread, and a window test that installs none
//           publishes nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// let feed: Feed | undefined;
// ```
thread_local! {
    static FEED: Cell<Option<Feed>> = const { Cell::new(None) };
}

/// What:
///     Make the real controls and start feeding them.
///     Call once,
///     on the window's thread,
///     after the buttons are wired.
///     `#[cfg(windows)]` above a statement compiles it only into the Windows program,
///     `#[cfg(not(windows))]` only into the others.
/// Why:
///     From here on the system's panel and media keys reach the player.
///     Windows gives its controls only to a window's handle,
///     which the window gets once the event loop runs,
///     so there the controls are made at the first publication that finds one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(app: AppWindow, host: Host): void
/// ```
pub(crate) fn start(
    app: &AppWindow,
    host: Rc<dyn Host>,
    quit: EngineQuit,
) {
    // `as_weak` is a handle that does not keep the window alive; the arrow function below takes it along.
    #[cfg(windows)]
    let window = app.as_weak();
    // What:     `Box::new` puts a value behind a single owning pointer. `move || { ... }` is an arrow function that
    //           takes what it names with it. `?` leaves the function with `None` when `upgrade` finds no window.
    // Why:      The handle is asked for at each publication until there is one; nothing waits for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls = new ControlsFromTheFirstWindowHandle(
    //   () => { const app = window.deref(); return app && windowHandle(app); },
    //   (handle) => MediaControlsThread.spawn(whoWeAre(handle), (request) => hearAndWatchAQuit(quit, request)));
    // ```
    #[cfg(windows)]
    let controls = crate::media_controls_start::ControlsFromTheFirstWindowHandle::new(
        Box::new(move || {
            return crate::ui_progress::window_handle(&window.upgrade()?);
        }),
        Box::new(move |handle: u64| {
            // `clone()` gives this thread a handle of its own on the quit;
            // `move |request|` is an arrow function that keeps it.
            let quit_for_the_thread = quit.clone();
            return Box::new(MediaControlsThread::spawn(
                who_we_are(Some(handle)),
                move |request: Request| {
                    return hear_and_watch_a_quit(&quit_for_the_thread, request);
                },
            ));
        }),
    );
    // What:     `move |request| ..` is an arrow function that keeps `quit`; the crate calls it on its thread for each press.
    //           `None` is "no window handle".
    // Why:      Each press is handed to the window's thread; Linux and macOS need no handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls = MediaControlsThread.spawn(whoWeAre(undefined), (request) => hearAndWatchAQuit(quit, request));
    // ```
    #[cfg(not(windows))]
    let controls = MediaControlsThread::spawn(who_we_are(None), move |request: Request| {
        return hear_and_watch_a_quit(&quit, request);
    });
    // `Box::new` here too, as `dyn Publisher` needs.
    install(app, host, Box::new(controls));
}

/// What:
///     The description of the player the system is given.
///     `Option<u64>` is "a window handle or none";
///     `u64` (not `usize`) is the crate's type.
/// Why:
///     Windows needs the handle;
///     the ids are how each system knows the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoWeAre(windowHandle?: number): Identity
/// ```
fn who_we_are(window_handle: Option<u64>) -> Identity {
    // What:     `.to_string()` copies a borrowed text into an owned `String`.
    // Why:      The crate keeps the texts on its own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = identity.appId();
    // ```
    let app_id: String = identity::app_id().to_string();
    // The tail expression is the returned value; `.clone()` makes a second copy of the id.
    return Identity {
        app_name: identity::APP_NAME.to_string(),
        desktop_entry: app_id.clone(),
        app_id,
        windows_app_user_model_id: identity::WINDOWS_APP_USER_MODEL_ID.to_string(),
        windows_window_handle: window_handle,
    };
}

/// What:
///     What the media controls' thread does with each press:
///     watch a quit,
///     and hand every press to the window.
///     `&EngineQuit` lends the quit;
///     its owner is the function the crate keeps.
/// Why:
///     A window whose compositor stopped answering never gets out of its event loop's last wait,
///     and the app still has to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hearAndWatchAQuit(quit: EngineQuit, request: Request): void
/// ```
fn hear_and_watch_a_quit(
    quit: &EngineQuit,
    request: Request,
) {
    // What:     `matches!` asks whether a value has a given shape.
    // Why:      Only a quit ends the app without the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request === 'quit') quit.endUnlessTheWindowLeaves(wait, windowLeft, endTheApp);
    // ```
    if matches!(request, Request::Quit) {
        // `&WINDOW_LEFT` lends the program-wide flag; `end_the_app`, without parentheses, hands the function over.
        quit.end_unless_the_window_leaves(WINDOW_LEAVE_WAIT, &WINDOW_LEFT, end_the_app);
    }
    hear(request);
}

/// What:
///     `std::process::exit(0)` ends the process with success,
///     whatever its threads do.
/// Why:
///     It is what a quit ends with when the window cannot close.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheApp(): never { process.exit(0); }
/// ```
fn end_the_app() {
    std::process::exit(0);
}

/// What:
///     Move a press from the thread it arrived on to the window's thread.
/// Why:
///     Only that thread may touch the window.
///     A press before the event loop runs waits in its queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hear(request: Request): void { queueMicrotask(() => answer(request)); }
/// ```
fn hear(request: Request) {
    // What:     `move || answer(request)` is an arrow function that takes `request` with it.
    //           `invoke_from_event_loop` runs it on the window's thread, and returns a `Result`: success or error.
    // Why:      It fails only when the event loop is gone, and then nothing is left to press.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { postToUiThread(() => answer(request)); } catch (error) { log(error); }
    // ```
    let posted = slint::invoke_from_event_loop(move || answer(request));
    // What:     `if let Err(error) = posted` runs the block only on the error case, naming the error.
    // Why:      A press that goes nowhere is logged.
    if let Err(error) = posted {
        tracing::debug!(%error, ?request, "a media control press came after the window's event loop ended");
    }
}

/// What:
///     Keep `publisher` as this thread's controls and tell it what the window shows.
/// Why:
///     `start` installs the real ones;
///     a window test installs a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function install(app: AppWindow, host: Host, publisher: Publisher): void
/// ```
pub(crate) fn install(
    app: &AppWindow,
    host: Rc<dyn Host>,
    publisher: Box<dyn Publisher>,
) {
    // What:     `Some(...)` is the "there is one" case of `Option`. `app.as_weak()` makes the handle that does not
    //           keep the window alive, and `String::new()` an empty text. `replace` stores the value.
    // Why:      From now on `show` and `answer` find a feed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // feed = { window: new WeakRef(app), host, publisher, trackName: '', trackNumber: 0 };
    // ```
    FEED.set(Some(Feed {
        window: app.as_weak(),
        host,
        publisher,
        told: None,
        track_name: String::new(),
        track_number: 0,
    }));
    // `app` is only lent on: `show` reads it.
    show(app);
}

/// What:
///     Close the feed:
///     nothing is published and no press is answered after this.
/// Why:
///     Once the window is closed,
///     a press must not start a track and move the place the quit saves.
///     Dropping the controls ends their thread without waiting for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stop(): void { feed = undefined; }
/// ```
pub(crate) fn stop() {
    // What:     `store` writes the flag; `Ordering::Release` makes everything done before it visible to the reader.
    // Why:      The window left its event loop, so the rest of the close is bounded and no other thread need end the app.
    WINDOW_LEFT.store(true, Ordering::Release);
    // What:     `FEED.take()` moves the value out and leaves `None`; `drop` frees it here.
    // Why:      The controls are let go now, not at the thread's end.
    drop(FEED.take());
}

/// What:
///     Publish what the deck shows,
///     when it differs from what was published last.
/// Why:
///     The panel and the deck never disagree,
///     and a paused player,
///     whose deck does not change,
///     hands nothing over,
///     so the controls' thread is not woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function show(app: AppWindow): void
/// ```
pub(crate) fn show(app: &AppWindow) {
    // What:     `FEED.take()` moves the feed out and leaves `None`; `let Some(mut feed) = ... else { return; }` names
    //           it, changeable, when there was one, else leaves.
    // Why:      The track number and the last publication are updated, then the feed is put back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!feed) return;
    // ```
    let Some(mut feed) = FEED.take() else {
        return;
    };
    // `&mut feed` lends it, changeable.
    let now_playing: Option<NowPlaying> = what_the_deck_shows(app, &mut feed);
    if now_playing != feed.told {
        // `.clone()` copies the publication: one copy is handed over, one may be kept.
        // What:     `publish` answers `true` when the publication was taken.
        // Why:      One that was not is not remembered as told, so the next look offers it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (publisher.publish(nowPlaying)) told = nowPlaying;
        // ```
        if feed.publisher.publish(now_playing.clone()) {
            feed.told = now_playing;
        }
    }
    // `set` puts the feed back.
    FEED.set(Some(feed));
}

/// What:
///     Read one publication from the window,
///     or `None` when the deck shows no track.
/// Why:
///     `&mut Feed` (a changeable loan) lets the track number be raised here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheDeckShows(app: AppWindow, feed: Feed): NowPlaying | undefined
/// ```
fn what_the_deck_shows(
    app: &AppWindow,
    feed: &mut Feed,
) -> Option<NowPlaying> {
    let title = app.get_deck_title();
    if title.is_empty() {
        return None;
    }
    let track_name = app.get_track_name();
    // `.as_str()` borrows the text of each side so the two kinds of string can be compared.
    if track_name.as_str() != feed.track_name.as_str() {
        feed.track_name = track_name.to_string();
        feed.track_number += 1;
    }
    // `seconds` turns the window's `f32` seconds into a `Duration`.
    let length: Duration = seconds(app.get_duration());
    // What:     `None` is the "there is none" case of `Option`.
    // Why:      A length of zero means the length is not known, and then nothing can be sought.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const duration = length === 0 ? undefined : length;
    // ```
    let duration: Option<Duration> = if length.is_zero() { None } else { Some(length) };
    // `Some(...)`: there is a track to show.
    return Some(NowPlaying {
        track_number: feed.track_number,
        title: title.to_string(),
        artist_line: folder_the_system_shows(&track_name),
        duration,
        position: seconds(app.get_position()),
        playing: app.get_playing(),
    });
}

/// What:
///     The folder line of the system's controls for the track at `track_name`,
///     a path below the opened folder.
///     `Option` (a value or `None`) holds the opened folder's name,
///     and `unwrap_or_default` puts empty text for none.
/// Why:
///     D160 asks for the song's folder.
///     A song directly in the opened folder lies in that folder,
///     while the deck names the letter page it is listed under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderTheSystemShows = (path: string) => deckFolderLabel(path, openedFolderName ?? "");
/// ```
fn folder_the_system_shows(track_name: &str) -> String {
    let opened: String = read_screen().source_root_name.clone().unwrap_or_default();
    return deck_folder_label(track_name, &opened);
}

/// What:
///     `f32` seconds (not `f64`:
///     the window's properties are `f32`) as a `Duration`.
///     `try_from_secs_f32` refuses negative and non-finite numbers,
///     and `unwrap_or_default` puts zero there.
/// Why:
///     The plain conversion ends the program on such a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seconds(value: number): number { return Number.isFinite(value) && value > 0 ? value * 1000 : 0; }
/// ```
fn seconds(value: f32) -> Duration {
    return Duration::try_from_secs_f32(value).unwrap_or_default();
}

/// What:
///     Do what a system button asked,
///     on the window's thread.
/// Why:
///     Each press goes where the window's own button goes,
///     so the two cannot behave differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(request: Request): void
/// ```
pub(crate) fn answer(request: Request) {
    // What:     the feed is moved out, the window and the host are copied from it, and it is put back.
    //           `upgrade()` turns the weak handle into the window, or `None` when the window is gone.
    // Why:      A press can change the deck, which publishes, which takes the feed again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = feed?.window.deref(); const host = feed?.host;
    // if (!window) return;
    // ```
    let Some(feed) = FEED.take() else {
        tracing::debug!(
            ?request,
            "a media control press came after the feed was closed"
        );
        return;
    };
    let window: Option<AppWindow> = feed.window.upgrade();
    let host: Rc<dyn Host> = Rc::clone(&feed.host);
    FEED.set(Some(feed));
    let Some(app) = window else {
        tracing::debug!(
            ?request,
            "a media control press came with no window to answer it"
        );
        return;
    };
    // What:     `match` is a `switch` over the cases that the compiler checks for completeness. `invoke_next` and
    //           the like call the same handler a click on the button calls.
    // Why:      A new case in the crate stops the build here until it is answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (request.kind) { case 'next': app.invokeNext(); break; /* ... */ }
    // ```
    match request {
        Request::PlayPause => app.invoke_toggle_play(),
        Request::Play => {
            crate::ui_wire::mark_user_acted();
            // `host.as_ref()` lends the host inside the `Rc`.
            crate::ui_wire::press_play(host.as_ref());
        }
        // The controls have no stopped state apart from paused: Stop pauses.
        Request::Pause | Request::Stop => {
            crate::ui_wire::mark_user_acted();
            host.send(Command::Pause);
        }
        Request::Next => app.invoke_next(),
        Request::Previous => app.invoke_prev(),
        Request::SeekTo(position) => app.invoke_seek(position.as_secs_f32()),
        Request::Raise => crate::ui_window_focus::bring_to_front(app),
        // The path of Ctrl+Q: the event loop ends, and `main` saves the place and the levels.
        Request::Quit => host.quit(),
    }
}

/// Window tests of the feed (`src/media_controls_feed_tests.rs`).
#[cfg(test)]
#[path = "media_controls_feed_tests.rs"]
mod tests;
