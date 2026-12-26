//! One app's way to post notifications on macOS.
//! Every call blocks its thread for a bounded time at most,
//! so an app calls it from a thread of its own (`notifier_thread.rs`).

/// Import the shared pointer.
/// What:
///     `Arc` ("atomically reference counted") comes with Rust's standard library.
/// It owns a value that
///     several owners share,
/// also across threads;
/// its sibling `Rc` is for one thread only.
/// Why:
///     The press callback is shared with the board.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference in TS is shared like this, so there is nothing to import.
/// ```
use std::sync::Arc;

/// What:
///     `Board` is what is up.
/// Why:
///     Every call goes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Board } from './board';
/// ```
use crate::macos::board::Board;

/// What:
///     `Buttons` is a notification's buttons and who hears them.
/// Why:
///     A post hands them over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buttons } from './board';
/// ```
use crate::macos::board::Buttons;

/// What:
///     `Heard` is what the person did.
/// Why:
///     Only a button calls the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './board';
/// ```
use crate::macos::board::Heard;

/// What:
///     `Arrival` says whether a request is quiet.
/// Why:
///     Urgency is turned into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrival } from './center';
/// ```
use crate::macos::center::Arrival;

/// What:
///     `Request` is one notification.
/// Why:
///     A notice is turned into one.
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
///     Every new notification needs its own.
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
///     `AppIdentity` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     `session` takes it,
///     as on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `Notice` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     It is what an app posts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Notice;

/// What:
///     `Permission` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     Two methods answer with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `Urgency` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     It decides how a notification arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Urgency } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Urgency;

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
///     `OneWarning` remembers that the warning was logged.
/// Why:
///     A system that fails is warned about once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OneWarning } from '../what_every_system_shares/one_warning';
/// ```
use crate::what_every_system_shares::one_warning::OneWarning;

/// What:
///     `OnPress` is the function a press calls.
/// Why:
///     The app hands it to `post`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type OnPress } from '../what_every_system_shares/press';
/// ```
use crate::what_every_system_shares::press::OnPress;

/// A notification that is up.
///
/// What:
///     `struct` is a record;
///     `u32` an unsigned 32-bit number (not `usize`,
///     whose width depends on the machine);
///     `Option<OnPress>` a function or nothing.
/// Why:
///     What a later `replace` or `withdraw` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shown = { id: number; identifier: string; onPress?: OnPress };
/// ```
pub struct Shown {
    /// The number the log names it by.
    id: u32,
    /// The name the system knows it by.
    identifier: String,
    /// What a press calls;
    /// `None` for a notification whose presses nobody hears.
    on_press: Option<OnPress>,
}

/// Methods of `Shown`.
///
/// What:
///     `impl` holds the methods of a type.
/// Why:
///     Data and methods are written apart in Rust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the methods of `class Shown`
/// ```
impl Shown {
    /// The number the log names it by.
    // `&self` lends the object; the number is copied out.
    pub fn id(&self) -> u32 {
        return self.id;
    }
}

/// One app's way to post notifications.
pub struct Poster {
    /// Hands out the board.
    connect: Connect,
    /// The one warning of this poster.
    warning: OneWarning,
}

/// Methods of `Poster`.
impl Poster {
    /// Build a poster;
    /// nothing is asked of the system yet.
    /// macOS takes the app's name and icon from its bundle,
    /// so nothing of `_identity` is sent.
    pub fn session(_identity: AppIdentity) -> Poster {
        // What:
        //     `Box::new(f)` puts the function on the heap so it fits the type `Connect`. `::` calls a function of
        //     the type.
        // Why:
        //     The real board is reached only when first needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Poster.onBoard(sharedBoard);
        // ```
        return Poster::on_board(Box::new(shared_board));
    }

    /// The same on a board of the caller's choosing.
    ///
    /// What:
    ///     `pub(super)` makes it visible to the folder's module only.
    /// Why:
    ///     Only tests choose a board.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static onBoard(connect: Connect): Poster
    /// ```
    pub(super) fn on_board(connect: Connect) -> Poster {
        return Poster {
            connect,
            warning: OneWarning::default(),
        };
    }

    /// Whether the person lets the app notify them;
    /// asks nothing.
    /// `NothingToAsk` when the system cannot say:
    /// there is no center,
    /// or it does not answer.
    pub fn permission(&self) -> Permission {
        return (self.connect)()
            // What:
            //     `(self.connect)()` calls the function held in a field and gives a `Result`. `.and_then(f)` goes on only
            //     after success; `.unwrap_or_else(f)` takes the value, else asks `f`. `|x| ...` is an arrow function.
            // Why:
            //     A failure becomes "nothing to ask" instead of an error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { return connect().permission(); } catch { return 'nothingToAsk'; }
            // ```
            .and_then(|board| return board.permission())
            .unwrap_or_else(|error| {
                tracing::debug!(error = %error, "the notification permission could not be read");
                return Permission::NothingToAsk;
            });
    }

    /// Ask the person for the permission;
    /// the only call that asks.
    /// An answer that takes longer than a step may is read by a later `permission`.
    ///
    /// What:
    ///     `&mut self` lends the poster for changing,
    ///     as every system's poster does.
    /// Why:
    ///     The same shape on all systems.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askPermission(): Permission
    /// ```
    pub fn ask_permission(&mut self) -> Permission {
        let asked = (self.connect)().and_then(|board| return board.ask_permission());
        return asked.unwrap_or_else(|error| {
            tracing::debug!(error = %error, "the notification permission question was not answered");
            return self.permission();
        });
    }

    /// Whether the one warning was logged.
    pub fn warned(&self) -> bool {
        return self.warning.warned();
    }

    /// Log the first failure as a warning and the later ones as debug lines.
    ///
    /// What:
    ///     `&'static str` is a text built into the program,
    ///     alive as long as it runs.
    /// Why:
    ///     The warning's words are fixed ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failed(what: string, error: NotificationError): void
    /// ```
    pub fn failed(
        &mut self,
        what: &'static str,
        error: &NotificationError,
    ) {
        self.warning.failed(what, error);
    }

    /// Put up a new notification.
    /// `on_press` is called from a thread of the crate's when one of its buttons is pressed.
    ///
    /// # Errors
    /// `NoService`,
    /// `NotAskedYet`,
    /// `Refused`,
    /// `NoAnswer` or the system's refusal;
    /// nothing is shown then.
    pub fn post(
        &mut self,
        notice: &Notice,
        on_press: Option<OnPress>,
    ) -> Result<Shown, NotificationError> {
        // What:
        //     Takes the pair apart into two names.
        // Why:
        //     Both go into the record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [id, identifier] = newName();
        // ```
        let (id, identifier) = new_name();
        let mut shown = Shown {
            id,
            identifier,
            on_press,
        };
        // What:
        //     `&mut shown` lends the record so it may be changed; `?` returns a failure to the caller. `Ok(shown)`
        //     is success carrying the record.
        // Why:
        //     Posting is replacing nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.replace(shown, notice); return shown;
        // ```
        self.replace(&mut shown, notice)?;
        return Ok(shown);
    }

    /// Put `notice` where `shown` is.
    /// A notification the person has dismissed comes back.
    ///
    /// # Errors
    /// As `post`.
    pub fn replace(
        &mut self,
        shown: &mut Shown,
        notice: &Notice,
    ) -> Result<(), NotificationError> {
        // What:
        //     An explicit type after `:`, as in TS.
        // Why:
        //     No service ends the call here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const board: Board = this.connect();
        // ```
        let board: Arc<Board> = (self.connect)()?;
        board.allowed()?;
        let request = Request {
            // What:
            //     `.clone()` copies a text, because a `String` has one owner and `shown` keeps its own.
            // Why:
            //     The request owns its texts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // identifier: shown.identifier,
            // ```
            identifier: shown.identifier.clone(),
            title: notice.title.clone(),
            body: notice.body.clone(),
            // Low urgency waits in the list; `Lifetime` has no counterpart, the person's alert style rules.
            // What:
            //     `match` is a value here: one arm for each case of the urgency.
            //     `|` between two cases gives both the same arm.
            // Why:
            //     Low urgency waits in the list.
            //     Critical arrives as normal does: the levels above that need a capability or an entitlement
            //     of the app's signing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // arrival: notice.urgency === 'low' ? 'quiet' : 'shown',
            // ```
            arrival: match notice.urgency {
                Urgency::Low => Arrival::Quiet,
                Urgency::Normal | Urgency::Critical => Arrival::Shown,
            },
            sound: notice.sound,
            category: None,
        };
        // Buttons nobody would hear are left out.
        // What:
        //     `.as_ref()` looks into the `Option` without taking it; `.filter(f)` empties it when `f` says no;
        //     `.map(f)` turns a value into another when there is one. `|_|` ignores its argument.
        // Why:
        //     Buttons only when somebody hears them and there are some.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buttons = onPress && notice.buttons.length ? makeButtons(onPress) : undefined;
        // ```
        let buttons = shown
            .on_press
            .as_ref()
            .filter(|_| return !notice.buttons.is_empty())
            .map(|on_press| {
                // What:
                //     A second handle to the same function.
                // Why:
                //     The closure below keeps it after this call.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const call = onPress;
                // ```
                let call = Arc::clone(on_press);
                return Buttons {
                    offered: notice.buttons.clone(),
                    after_press: notice.after_press,
                    reports_dismissal: false,
                    // What:
                    //     `Arc::new` shares the new closure; `move` gives it `call` to keep. `if let Heard::Button(key)` runs
                    //     for a button only.
                    // Why:
                    //     Only presses reach the app.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // hearer: (heard) => { if (heard.kind === 'button') call(heard.key); },
                    // ```
                    hearer: Arc::new(move |heard| {
                        if let Heard::Button(key) = heard {
                            call(&key);
                        }
                    }),
                };
            });
        return board.put(request, buttons);
    }

    /// Take a notification down;
    /// the person may have closed it already.
    ///
    /// # Errors
    /// `NoService`.
    pub fn withdraw(
        &mut self,
        shown: &Shown,
    ) -> Result<(), NotificationError> {
        (self.connect)()?.withdraw(&shown.identifier);
        return Ok(());
    }
}

/// Tests of the poster on a recording center.
///
/// What:
///     `#[cfg(test)]` compiles the next item only for tests;
///     `mod` declares a module in the file `#[path]` names.
/// Why:
///     The tests see private names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // poster.test.ts imports from './poster'
/// ```
#[cfg(test)]
#[path = "poster_tests.rs"]
mod tests;
