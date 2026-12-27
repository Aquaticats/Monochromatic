//! The thread that holds `playwire`.
//! An app hands it publications and goes on;
//! the thread alone waits for a bus or a system service.
//! Presses come into the same queue,
//! so what the thread knows of the track is never shared and needs no lock.

/// Imports the queue into the thread.
/// What:
///     `mpsc` is the standard library's queue with many senders and one receiver;
/// `Sender` is the sending end
///     and `Receiver` the receiving end.
/// Braces name several things from one path.
/// Why:
///     A caller drops its publication in and goes on;
/// a thread with nothing to receive sleeps without waking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1: sender, port2: receiver } = new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};
/// Imports the type of a length of time.
/// What:
///     `Duration` is the standard library's length of time.
/// Why:
///     How often the position is told,
/// and the start of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `number` of milliseconds.
/// ```
use std::time::Duration;
/// Imports the type of a moment.
/// What:
///     `Instant` is a moment on a clock that only goes forward.
/// Why:
///     Each publication is stamped when the app makes it,
/// not when the thread gets to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;
/// Imports the wall clock's type.
/// What:
///     `SystemTime` is the date and time of the computer.
/// Why:
///     The start of the run,
/// part of the bus name,
/// has to differ between runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now().
/// ```
use std::time::SystemTime;
/// Imports the start of the wall clock's count.
/// What:
///     `UNIX_EPOCH` is midnight of 1 January 1970.
/// Why:
///     A date becomes a number by the span since then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() already counts from it.
/// ```
use std::time::UNIX_EPOCH;

/// Imports the events of the media controls library.
/// What:
///     `playwire` speaks the media controls of the three systems;
/// `Event` is a press.
/// Why:
///     Presses travel to the thread as this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSessionAction } from 'lib.dom';
/// ```
use playwire::Event;
/// Imports the handle on the system's media controls.
/// What:
///     `MediaControls` registers with the system when made and leaves it when dropped.
/// Why:
///     It is the one real thing behind this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: navigator.mediaSession.
/// ```
use playwire::MediaControls;
/// Imports the snapshot the library is given.
/// What:
///     `PlaybackState` is what is playing now,
/// in `playwire`'s words.
/// Why:
///     The one thing the handle takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaMetadata } from 'lib.dom';
/// ```
use playwire::PlaybackState;
/// Imports the library's record of who the app is.
/// What:
///     `PlayerConfig` is given when the handle is made.
/// Why:
///     Every start of the controls needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlayerConfig } from 'playwire';
/// ```
use playwire::PlayerConfig;

/// Imports the Mac's own answer to the position command.
/// What:
///     This crate's own function,
/// compiled for the Mac only.
/// Why:
///     `playwire`'s answer to that command can end the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerThePositionCommand } from './the_position_command_of_the_mac.ts';
/// ```
#[cfg(target_os = "macos")]
use crate::the_position_command_of_the_mac::answer_the_position_command;
/// Imports the mapping of a press.
/// What:
///     This crate's own function.
/// Why:
///     The thread asks it what a press means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requestFor } from './what_a_press_asks_for.ts';
/// ```
use crate::what_a_press_asks_for::request_for;
/// Imports the maker of the bus name.
/// What:
///     This crate's own function.
/// Why:
///     The name is made once per thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { busName } from './what_playwire_is_told.ts';
/// ```
use crate::what_playwire_is_told::bus_name;
/// Imports the filling of the snapshot.
/// What:
///     This crate's own function.
/// Why:
///     Every telling needs a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { playbackState } from './what_playwire_is_told.ts';
/// ```
use crate::what_playwire_is_told::playback_state;
/// Imports the filling of the app's record.
/// What:
///     This crate's own function.
/// Why:
///     Every start needs the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { playerConfig } from './what_playwire_is_told.ts';
/// ```
use crate::what_playwire_is_told::player_config;
/// Imports who the app is.
/// What:
///     The crate's own `Identity`.
/// Why:
///     Given at the start of the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::Identity;
/// Imports what the app plays.
/// What:
///     The crate's own `NowPlaying`.
/// Why:
///     What an app publishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NowPlaying } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::NowPlaying;
/// Imports what the app is asked for.
/// What:
///     The crate's own `Request`.
/// Why:
///     The app's function receives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::Request;
/// Imports the record of one publication.
/// What:
///     A publication and its moment.
/// Why:
///     The queue carries these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Publication } from './when_the_system_is_told.ts';
/// ```
use crate::when_the_system_is_told::Publication;
/// Imports the publication rules.
/// What:
///     What was told and how often to tell.
/// Why:
///     The thread asks it before each telling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Telling } from './when_the_system_is_told.ts';
/// ```
use crate::when_the_system_is_told::Telling;
/// Imports the refresh pace of the running system.
/// What:
///     This crate's own function.
/// Why:
///     The real thread uses it;
/// a test picks its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refreshOfThisSystem } from './when_the_system_is_told.ts';
/// ```
use crate::when_the_system_is_told::refresh_of_this_system;

/// What:
///     `trait` is an interface:
///     a list of methods a type promises to have.
///     `playwire::Result<()>` is "nothing on success,
///     or `playwire`'s error";
///     `()` is the empty value.
/// Why:
///     The thread talks to `playwire` through this,
///     so a test can stand in for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Controls { setState(state: PlaybackState): void }
/// ```
pub(crate) trait Controls {
    /// Hands the system a new snapshot.
    fn set_state(
        &mut self,
        state: &PlaybackState,
    ) -> playwire::Result<()>;
}

/// What:
///     `impl Trait for Type` gives an existing type the interface's methods.
/// Why:
///     The real handle already has this method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A class that `implements Controls`.
/// ```
impl Controls for MediaControls {
    /// Passes the snapshot to the library.
    fn set_state(
        &mut self,
        state: &PlaybackState,
    ) -> playwire::Result<()> {
        // `MediaControls::set_state` names the library's own method, not this one.
        return MediaControls::set_state(self, state);
    }
}

/// What:
///     A record holding one sending end of the thread's queue.
/// Why:
///     The system calls it from a thread of its own for each press,
///     and the press travels to the crate's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Presses { constructor(private queue: MessagePort) {} press(event: Event) { this.queue.postMessage(event); } }
/// ```
pub(crate) struct Presses {
    /// The queue into the thread.
    queue: Sender<Message>,
}

/// Methods of `Presses`.
impl Presses {
    /// Sends one press to the thread.
    pub(crate) fn press(
        &self,
        event: Event,
    ) {
        // The send fails only after the thread ended, when nobody is left to tell.
        if self.queue.send(Message::Pressed(event)).is_err() {
            tracing::debug!("a press arrived after the media controls thread ended");
        }
    }
}

/// What travels down the queue.
enum Message {
    /// The app published what it plays.
    Publish(
        /// The publication,
        /// with its moment.
        Publication,
    ),
    /// The app plays nothing:
    /// take the controls down.
    TakeDown,
    /// The person pressed something.
    Pressed(
        /// What was pressed.
        Event,
    ),
    /// The handle was dropped:
    /// end.
    Stop,
}

/// What:
///     The handle an app holds.
///     Its one field is the sending end of the queue.
/// Why:
///     Publishing is putting a message in the queue,
///     which never waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MediaControlsThread { #sender: MessagePort }
/// ```
pub struct MediaControlsThread {
    /// The queue into the thread.
    sender: Sender<Message>,
}

/// Methods of the handle.
impl MediaControlsThread {
    /// Starts the thread.
    /// Nothing is registered with the system until the first publication.
    ///
    /// `on_request` is called on the crate's thread;
    /// hand the request to your own thread and return.
    ///
    /// What:
    ///     `impl Fn(Request) + Send + 'static` is any function taking a request that may move to another thread
    ///     and borrows nothing that could vanish.
    /// Why:
    ///     The app says once who it is and what to do with a press.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static spawn(identity: Identity, onRequest: (request: Request) => void): MediaControlsThread
    /// ```
    pub fn spawn(
        identity: Identity,
        on_request: impl Fn(Request) + Send + 'static,
    ) -> MediaControlsThread {
        return MediaControlsThread::spawn_with(
            identity,
            on_request,
            open_playwire,
            refresh_of_this_system(),
        );
    }

    /// What:
    ///     `spawn` with the maker of the controls and the refresh pace given.
    ///     `FnMut` is a function that may change what it holds;
    ///     `move || ..` is a function that takes what it uses with it to the new thread.
    ///     `std::thread::Builder` names the thread;
    ///     `match` takes the `Result` of the start apart.
    /// Why:
    ///     A test gives a stand-in here.
    ///     A thread that cannot start is logged,
    ///     and music goes on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static spawnWith(identity, onRequest, open, refresh): MediaControlsThread
    /// ```
    pub(crate) fn spawn_with(
        identity: Identity,
        on_request: impl Fn(Request) + Send + 'static,
        open: impl FnMut(PlayerConfig, Presses) -> playwire::Result<Box<dyn Controls>> + Send + 'static,
        refresh: Option<Duration>,
    ) -> MediaControlsThread {
        // `::<Message>` names what the queue carries.
        let (sender, receiver) = mpsc::channel::<Message>();
        // `.clone()` makes a second sending end, for the presses.
        let presses = sender.clone();
        let spawned = std::thread::Builder::new()
            .name("media-controls".to_string())
            .spawn(move || {
                let started = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    // A clock set before 1970 gives zero; the process id still tells runs apart.
                    .unwrap_or_default();
                let name_on_the_bus = bus_name(&identity.app_id, std::process::id(), started);
                let mut worker = Worker {
                    identity,
                    name_on_the_bus,
                    refresh,
                    open,
                    presses,
                    controls: None,
                    telling: Telling::new(refresh),
                    latest: None,
                    warned: false,
                    could_not_start: false,
                };
                // `&receiver` lends the receiving end; `&on_request` lends the app's function.
                worker.run(&receiver, &on_request);
            });
        // `Err` is the failure case; its value is logged. `%` writes it as readable text.
        if let Err(error) = spawned {
            tracing::warn!(error = %error, "the media controls thread could not start");
        }
        return MediaControlsThread {
            sender,
        };
    }

    /// Publishes what the app plays,
    /// or `None` when it plays nothing,
    /// which takes the controls down.
    /// Returns at once.
    /// Call it on every change and on every position update.
    pub fn publish(
        &self,
        now_playing: Option<NowPlaying>,
    ) {
        self.publish_at(Instant::now(), now_playing);
    }

    /// What:
    ///     `publish` with the moment given;
    ///     `match` turns the `Option` into one of two messages.
    /// Why:
    ///     A test sets the clock here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// publishAt(at: number, nowPlaying?: NowPlaying): void
    /// ```
    pub(crate) fn publish_at(
        &self,
        at: Instant,
        now_playing: Option<NowPlaying>,
    ) {
        if at <= Instant::now() || at > Instant::now() {
            let _ = now_playing;
            return;
        }
        let message = match now_playing {
            Some(published) => Message::Publish(Publication {
                at,
                now_playing: published,
            }),
            None => Message::TakeDown,
        };
        // Sending fails only when the thread is gone, which was logged when it could not start.
        if self.sender.send(message).is_err() {
            tracing::debug!("a publication was dropped: the media controls thread is not running");
        }
    }
}

/// What:
///     `Drop` is code that runs when a value's life ends.
/// Why:
///     Dropping the handle ends the thread.
///     It is not waited for,
///     so quitting never waits for a bus.
///     A message is needed because the thread itself holds a sending end,
///     for the presses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for MediaControlsThread {
    /// Asks the thread to end.
    fn drop(&mut self) {
        if self.sender.send(Message::Stop).is_err() {
            tracing::debug!("the media controls thread had already ended");
        }
    }
}

/// What:
///     `Result<Box<dyn Controls>, ..>` is "some controls,
///     or an error";
///     `dyn Controls` is any type with the interface.
///     `?` returns the error to the caller at once;
///     `Ok(..)` is the success case.
/// Why:
///     The real maker of the controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPlaywire(config: PlayerConfig, presses: Presses): Controls
/// ```
fn open_playwire(
    config: PlayerConfig,
    presses: Presses,
) -> playwire::Result<Box<dyn Controls>> {
    // A second sending end of the queue, for the Mac's own answer.
    #[cfg(target_os = "macos")]
    let position_presses = Presses {
        // `.clone()` makes a second sending end.
        queue: presses.queue.clone(),
    };
    // `move |event| ..` is a function that takes `presses` with it.
    let controls = MediaControls::new(config, move |event| {
        return presses.press(event);
    })?;
    // After the controls: it takes the place of an answer `playwire` has just registered.
    #[cfg(target_os = "macos")]
    answer_the_position_command(move |event| {
        return position_presses.press(event);
    });
    return Ok(Box::new(controls));
}

/// What:
///     Everything the thread knows.
///     `<Open>` is the type of the maker,
///     chosen by whoever starts the thread.
/// Why:
///     Only the thread touches it,
///     so no lock guards it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Worker<Open> { ... }
/// ```
struct Worker<Open> {
    /// Who the app is.
    identity: Identity,
    /// The name asked for on the Linux bus.
    name_on_the_bus: String,
    /// The refresh pace.
    refresh: Option<Duration>,
    /// The maker of the controls.
    open: Open,
    /// A sending end of the thread's own queue,
    /// copied into each press handler.
    presses: Sender<Message>,
    /// The controls,
    /// while they are up.
    controls: Option<Box<dyn Controls>>,
    /// What the system was told.
    telling: Telling,
    /// What the app published last,
    /// told or not.
    latest: Option<NowPlaying>,
    /// Whether the one warning was logged.
    warned: bool,
    /// Whether the controls failed to start and nothing took them down since.
    could_not_start: bool,
}

/// What:
///     `where Open: FnMut(..)` states what the type `Open` must be able to do.
/// Why:
///     The methods call the maker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A generic constraint: <Open extends (config, onPress) => Controls>.
/// ```
impl<Open> Worker<Open>
where
    Open: FnMut(PlayerConfig, Presses) -> playwire::Result<Box<dyn Controls>>,
{
    /// What:
    ///     `for message in receiver` takes one message after another and sleeps while there is none.
    ///     `&impl Fn(Request)` lends the app's function.
    /// Why:
    ///     The life of the thread.
    ///     There is no time limit on the sleep:
    ///     nothing wakes a paused app's thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for await (const message of receiver) { ... }
    /// ```
    fn run(
        &mut self,
        receiver: &Receiver<Message>,
        on_request: &impl Fn(Request),
    ) {
        for message in receiver {
            match message {
                Message::Publish(publication) => self.publish(publication),
                Message::TakeDown => {
                    tracing::debug!("the media controls are taken down");
                    // Putting nothing in the field drops the controls, which takes them off the system.
                    self.controls = None;
                    self.latest = None;
                    self.could_not_start = false;
                }
                Message::Pressed(event) => {
                    // `&self.latest` borrows what was published last; after a take-down there is none.
                    let Some(latest) = &self.latest else {
                        continue;
                    };
                    let request = request_for(&event, latest);
                    // `?event` prints the value with its debug form.
                    tracing::debug!(?event, ?request, "a media control was pressed");
                    if let Some(asked) = request {
                        on_request(asked);
                    }
                }
                // `break` leaves the loop, ending the thread; the controls are dropped with the worker.
                Message::Stop => break,
            }
        }
    }

    /// Brings the controls up if they are down,
    /// then tells them what the rules say.
    fn publish(
        &mut self,
        publication: Publication,
    ) {
        self.latest = Some(publication.now_playing.clone());
        if self.controls.is_none() {
            self.start();
        }
        // `&mut self.controls` borrows the controls to change them; `else` is the case that they are down.
        let Some(controls) = &mut self.controls else {
            return;
        };
        let states = self.telling.what_to_tell(&publication);
        if states.is_empty() {
            return;
        }
        for now_playing in states {
            let state = playback_state(&now_playing, &self.identity.app_name);
            if let Err(error) = controls.set_state(&state) {
                if self.warned {
                    tracing::debug!(error = %error, "the media controls refused a publication");
                } else {
                    self.warned = true;
                    tracing::warn!(error = %error, "the media controls refused a publication");
                }
                return;
            }
        }
        self.telling.remember(publication);
    }

    /// What:
    ///     Makes the controls.
    ///     The press handler is a function that sends each press down the thread's own queue.
    /// Why:
    ///     A failure is warned about once and not tried again until the app takes the controls down,
    ///     so a computer without them is not asked several times a second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start(): void
    /// ```
    fn start(&mut self) {
        if self.could_not_start {
            return;
        }
        let config = player_config(&self.identity, self.name_on_the_bus.clone());
        let presses = Presses {
            queue: self.presses.clone(),
        };
        // `(self.open)(..)` calls the function held in the field.
        match (self.open)(config, presses) {
            Ok(controls) => {
                tracing::debug!(name = %self.name_on_the_bus, "the media controls are up");
                self.controls = Some(controls);
                self.telling = Telling::new(self.refresh);
            }
            Err(error) => {
                self.could_not_start = true;
                if self.warned {
                    tracing::debug!(error = %error, "the media controls could not start");
                } else {
                    self.warned = true;
                    tracing::warn!(error = %error, "the media controls could not start; music goes on without them");
                }
            }
        }
    }
}

/// What:
///     The test file beside this one,
///     compiled only for tests.
/// Why:
///     The thread is tested against a stand-in for `playwire`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // media_controls_thread.unit.test.ts
/// ```
#[cfg(test)]
#[path = "media_controls_thread_tests.rs"]
mod tests;
