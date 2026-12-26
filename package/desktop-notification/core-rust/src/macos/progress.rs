//! The progress of a running job on macOS.
//! A notification there has no progress bar,
//! so one quiet notification says the count in its body and is replaced in place.
//! How often it is replaced is the app's pacing:
//! every changed count given to `update` is delivered.

/// Import the shared pointer.
/// What:
///     `Arc` ("atomically reference counted") comes with Rust's standard library.
/// It owns a value that
///     several owners share,
/// also across threads;
/// its sibling `Rc` is for one thread only.
/// Why:
///     The function that forwards signals is kept here and by the board.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference in TS is shared like this, so there is nothing to import.
/// ```
use std::sync::Arc;

/// What:
///     `Board` is what is up.
/// Why:
///     The indicator is delivered through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Board } from './board';
/// ```
use crate::macos::board::Board;

/// What:
///     `Buttons` is a notification's buttons and who hears them.
/// Why:
///     Pause,
///     Resume and dismissal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buttons } from './board';
/// ```
use crate::macos::board::Buttons;

/// What:
///     `Heard` is what the person did.
/// Why:
///     A signal carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './board';
/// ```
use crate::macos::board::Heard;

/// What:
///     `Arrival` says whether a request is quiet.
/// Why:
///     Progress is quiet,
///     a failure is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrival } from './center';
/// ```
use crate::macos::center::Arrival;

/// What:
///     `Request` is one notification.
/// Why:
///     Each view becomes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request } from './center';
/// ```
use crate::macos::center::Request;

/// What:
///     `Connect` is the way to the board.
/// Why:
///     A test hands in its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connect } from './shared_board';
/// ```
use crate::macos::shared_board::Connect;

/// What:
///     It draws a number and an identifier.
/// Why:
///     The indicator and a failure each need their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { new_name } from './shared_board';
/// ```
use crate::macos::shared_board::new_name;

/// What:
///     It is the board on the system's center.
/// Why:
///     What an app gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shared_board } from './shared_board';
/// ```
use crate::macos::shared_board::shared_board;

/// What:
///     `AfterPress` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     The indicator stays when pressed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AfterPress;

/// What:
///     `Button` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     Pause or Resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Button } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Button;

/// What:
///     `Sound` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     Progress is silent,
///     a failure may sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The calls in this file fail with one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// What:
///     `ProgressAction` is what the app is told the person asked for.
/// Why:
///     `read` answers with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressAction } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressAction;

/// What:
///     `ProgressEnd` says how a job ended.
/// Why:
///     A failure is told to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressEnd } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressEnd;

/// What:
///     `ProgressLook` is the app's title and words.
/// Why:
///     They are shown on every delivery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressLook } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressLook;

/// What:
///     `ProgressView` is one moment of the job.
/// Why:
///     It is what a delivery shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressView } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressView;

/// The key of the Pause button.
///
/// What:
///     `const` is a value fixed when the program is built;
///     `&str` here is a text built into it.
/// Why:
///     The key sent out and the key read back are one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAUSE = 'pause';
/// ```
const PAUSE: &str = "pause";
/// The key of the Resume button.
const RESUME: &str = "resume";

/// Something heard about an indicator;
/// the app hands it to `read`.
///
/// What:
///     `#[derive(...)]` writes copying and printing for the type;
///     a `struct` is a record with named fields.
/// Why:
///     It travels from the press thread to the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgressSignal = { identifier: string; heard: Heard };
/// ```
#[derive(Clone, Debug)]
pub struct ProgressSignal {
    /// Which notification it was.
    ///
    /// What:
    ///     `String` is an owned text;
    ///     its sibling `&str` only borrows.
    /// Why:
    ///     The signal outlives the call that made it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// identifier: string;
    /// ```
    identifier: String,
    /// What was done with it.
    heard: Heard,
}

/// The notification that is up.
struct Indicator {
    /// The name the system knows it by.
    identifier: String,
    /// The count it shows.
    text: String,
    /// Whether it shows the paused job.
    paused: bool,
}

/// The progress of a running job.
pub struct ProgressNotification {
    /// The app's words.
    look: ProgressLook,
    /// Hands out the board.
    connect: Connect,
    /// Given to the board for each delivery.
    ///
    /// What:
    ///     `Arc<dyn Fn(..) -> bool + Send + Sync + 'static>` is a shared function:
    ///     `Send + Sync` lets threads
    ///     share and call it,
    ///     `'static` says it borrows nothing that could go away.
    /// Why:
    ///     The press thread calls it long after `session` returned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forward: (signal: ProgressSignal) => boolean;
    /// ```
    forward: Arc<dyn Fn(ProgressSignal) -> bool + Send + Sync + 'static>,
    /// The notification,
    /// while one is up.
    ///
    /// What:
    ///     `Option<Indicator>` is an indicator or nothing (`Some` or `None`).
    /// Why:
    ///     There is at most one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// up: Indicator | undefined;
    /// ```
    up: Option<Indicator>,
}

/// Methods of `ProgressNotification`.
///
/// What:
///     `impl` holds the methods of a type.
/// Why:
///     Data and methods are written apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the methods of the class
/// ```
impl ProgressNotification {
    /// Build it with nothing shown.
    /// `forward` is called from a thread of the crate's with each signal.
    ///
    /// What:
    ///     `impl Fn(..)` accepts any function of that shape.
    /// Why:
    ///     The app passes its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static session(look, forward: (signal) => boolean): ProgressNotification
    /// ```
    pub fn session(
        look: ProgressLook,
        forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        // What:
        //     `Box::new` puts the function on the heap so it fits `Connect`; `::` calls a function of the type.
        // Why:
        //     The real board is reached only when needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ProgressNotification.onBoard(look, sharedBoard, forward);
        // ```
        return ProgressNotification::on_board(look, Box::new(shared_board), forward);
    }

    /// The same on a board of the caller's choosing.
    pub(super) fn on_board(
        look: ProgressLook,
        connect: Connect,
        forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        return ProgressNotification {
            look,
            connect,
            // What:
            //     `Arc::new` makes the function shareable; `None` is the empty case of `Option`.
            // Why:
            //     Nothing is up yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // { forward, up: undefined }
            // ```
            forward: Arc::new(forward),
            up: None,
        };
    }

    /// Deliver `view` under `identifier`.
    fn deliver(
        &self,
        board: &Board,
        identifier: &str,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        let request = Request {
            // What:
            //     `.to_string()` copies a borrowed `&str` into an owned `String`.
            // Why:
            //     The request is kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // identifier,
            // ```
            identifier: identifier.to_string(),
            // What:
            //     `.clone()` duplicates a text that has to stay where it is too.
            // Why:
            //     The look is used again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // title: this.look.title,
            // ```
            title: self.look.title.clone(),
            body: view.text.clone(),
            arrival: Arrival::Quiet,
            sound: Sound::Silent,
            category: None,
        };
        // What:
        //     `.iter().map(..).collect()` is `map`. On an `Option` `.iter()` walks none or one, so the list is empty
        //     or holds one button. `let (key, label) = if ...` picks a pair; `&words.resume` borrows.
        // Why:
        //     A job that cannot pause gets no button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offered = look.pause ? [button(view.paused, look.pause)] : [];
        // ```
        let offered: Vec<Button> = self
            .look
            .pause
            .iter()
            .map(|words| {
                let (key, label) = if view.paused {
                    (RESUME, &words.resume)
                } else {
                    (PAUSE, &words.pause)
                };
                return Button {
                    key: key.to_string(),
                    label: label.clone(),
                };
            })
            .collect();
        // What:
        //     `Arc::clone` makes a second handle to the function; `&` lends the first.
        // Why:
        //     The closure below needs its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const forward = this.forward;
        // ```
        let forward = Arc::clone(&self.forward);
        let named = identifier.to_string();
        // A dismissal is wanted also of a job with no Pause button.
        let buttons = Buttons {
            offered,
            after_press: AfterPress::Stays,
            reports_dismissal: true,
            // What:
            //     `move |heard|` is an arrow function that takes `forward` and `named` with it. `!` is "not".
            // Why:
            //     It runs on the press thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hearer: (heard) => { if (!forward({ identifier, heard })) log(); },
            // ```
            hearer: Arc::new(move |heard| {
                let signal = ProgressSignal {
                    identifier: named.clone(),
                    heard,
                };
                if !forward(signal) {
                    tracing::debug!("progress answer dropped: nobody takes it");
                }
            }),
        };
        // What:
        //     `&self` methods hand on the `Result`; `Some` is the present case of `Option`.
        // Why:
        //     The caller sees the refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return board.put(request, buttons);
        // ```
        return board.put(request, Some(buttons));
    }

    /// Take the notification of `identifier` down.
    fn connect_and_withdraw(
        &self,
        identifier: &str,
    ) -> Result<(), NotificationError> {
        // `?` leaves with the error; `Ok(())` below is success with nothing.
        (self.connect)()?.withdraw(identifier);
        return Ok(());
    }

    /// Put the indicator up.
    ///
    /// # Errors
    /// `NoService`,
    /// `NotAskedYet`,
    /// `Refused`,
    /// `NoAnswer` or the system's refusal;
    /// nothing is shown then.
    pub fn open(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        let board = (self.connect)()?;
        // What:
        //     `?` after a `Result`: on `Err` leave this function with that error.
        // Why:
        //     Nothing is delivered without the permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // board.allowed(); // throws
        // ```
        board.allowed()?;
        // An indicator already up is replaced, not joined by a second one.
        // What:
        //     `match` picks by case; `.as_ref()` looks into the `Option` without taking it; `.1` is the second part
        //     of a pair.
        // Why:
        //     One indicator, one identifier.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const identifier = this.up?.identifier ?? newName()[1];
        // ```
        let identifier = match self.up.as_ref() {
            Some(indicator) => indicator.identifier.clone(),
            None => new_name().1,
        };
        // `&` lends the board and the identifier.
        self.deliver(&board, &identifier, view)?;
        self.up = Some(Indicator {
            identifier,
            text: view.text.clone(),
            paused: view.paused,
        });
        return Ok(());
    }

    /// Show `view`.
    /// A view that reads the same as the one up is not delivered again:
    /// the percent has no place on this system.
    ///
    /// # Errors
    /// The system's refusal,
    /// or no answer in time.
    pub fn update(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        // What:
        //     `let Some(x) = ... else { return }`: take the value out, or leave.
        // Why:
        //     A closed indicator takes no update.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.up) return;
        // ```
        let Some(indicator) = self.up.as_ref() else {
            tracing::debug!("progress update dropped: no indicator is open");
            return Ok(());
        };
        if indicator.text == view.text && indicator.paused == view.paused {
            return Ok(());
        }
        let identifier = indicator.identifier.clone();
        let board = (self.connect)()?;
        self.deliver(&board, &identifier, view)?;
        self.up = Some(Indicator {
            identifier,
            text: view.text.clone(),
            paused: view.paused,
        });
        return Ok(());
    }

    /// Withdraw the indicator,
    /// however the job ended.
    /// A failure is then told:
    /// nobody asked for it,
    /// so it may not end without a word (D148).
    /// Its message is an ordinary notification of its own,
    /// also when no indicator is up
    /// (the person may have dismissed it).
    ///
    /// # Errors
    /// `NoService`;
    /// for a failure also `NotAskedYet`,
    /// `Refused`,
    /// `NoAnswer` or the system's refusal.
    pub fn close(
        &mut self,
        end: &ProgressEnd,
    ) -> Result<(), NotificationError> {
        // `.take()` moves the value out and leaves `None`.
        // What:
        //     `if let` runs when there is a value; `.take()` moves it out and leaves `None`.
        // Why:
        //     After this call nothing is up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const indicator = this.up; this.up = undefined;
        // ```
        // `&& let` joins two such tests: something is up, and the board answers (`Ok`).
        if let Some(indicator) = self.up.take() {
            self.connect_and_withdraw(&indicator.identifier)?;
        } else {
            tracing::debug!("progress close: no indicator is open");
        }
        // `if let` runs only for the `Failed` case and takes its message out.
        // What:
        //     `ProgressEnd::Failed(message)` matches that one case and names the text it carries.
        // Why:
        //     Only a failure is told.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end.kind === 'failed') return this.tellFailure(end.message);
        // ```
        if let ProgressEnd::Failed(message) = end {
            return self.tell_failure(message);
        }
        return Ok(());
    }

    /// Post why the job failed under an identifier of its own;
    /// it is never replaced or withdrawn.
    fn tell_failure(
        &self,
        message: &str,
    ) -> Result<(), NotificationError> {
        let board = (self.connect)()?;
        board.allowed()?;
        let request = Request {
            // An identifier of its own: no later call touches it.
            identifier: new_name().1,
            title: self.look.title.clone(),
            body: message.to_string(),
            arrival: Arrival::Shown,
            sound: Sound::Allowed,
            category: None,
        };
        return board.put(request, None);
    }

    /// Forget the indicator without a call.
    pub fn forget(&mut self) {
        if let Some(indicator) = self.up.take()
            && let Ok(board) = (self.connect)()
        {
            board.forget(&indicator.identifier);
        }
    }

    /// What the person did,
    /// if it is about the indicator that is up.
    pub fn read(
        &mut self,
        signal: &ProgressSignal,
    ) -> Option<ProgressAction> {
        // What:
        //     `.is_some_and(f)` is "there is one, and `f` says yes".
        // Why:
        //     Signals of other notifications are dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.up?.identifier !== signal.identifier) return undefined;
        // ```
        if !self
            .up
            .as_ref()
            .is_some_and(|indicator| return indicator.identifier == signal.identifier)
        {
            tracing::debug!("answer ignored: not the indicator that is up");
            return None;
        }
        // What:
        //     `match` with a condition: `Heard::Button(key) if key == PAUSE` takes the key and tests it; `_` ignores
        //     it. `&` borrows what is matched.
        // Why:
        //     Each thing heard becomes what the app asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (signal.heard.kind) { case 'button': return ...; }
        // ```
        return match &signal.heard {
            Heard::Button(key) if key == PAUSE => Some(ProgressAction::PauseAsked),
            Heard::Button(key) if key == RESUME => Some(ProgressAction::ResumeAsked),
            Heard::Button(_) => None,
            Heard::Dismissed => {
                // An update may have delivered it again between the dismissal and this reading,
                // and `close` would no longer know of it.
                // Only when it failed; `%error` in the log line writes it as readable text.
                if let Err(error) = self.connect_and_withdraw(&signal.identifier) {
                    tracing::debug!(error = %error, "the dismissed indicator could not be withdrawn");
                }
                self.up = None;
                Some(ProgressAction::Dismissed)
            }
        };
    }
}

/// Tests of the indicator on a recording center.
///
/// What:
///     `#[cfg(test)]` compiles the next item only for tests;
///     `mod` declares a module in the file `#[path]` names.
/// Why:
///     The tests see private names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // progress.test.ts imports from './progress'
/// ```
#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
