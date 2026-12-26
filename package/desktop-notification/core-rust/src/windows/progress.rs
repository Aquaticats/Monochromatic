//! The progress of a running job:
//! one toast with a progress bar,
//! whose values are changed in place,
//! and at most one button,
//! Pause or Resume,
//! Windows only.
//! It is posted without a banner and without a sound.

/// What:
///     `AtomicU32` is a 32 bit number several threads may change safely.
/// Why:
///     Each indicator gets a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let count = 0;
/// ```
use std::sync::atomic::AtomicU32;

/// What:
///     `Ordering` says how strictly such a change is ordered against other memory.
/// Why:
///     The counter needs no order with other memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart.
/// ```
use std::sync::atomic::Ordering;

/// What:
///     `Arc` is a pointer that several owners share,
///     also across threads;
///     its sibling `Rc` is for one thread only.
/// Why:
///     Each toast holds the forwarding function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference is shared.
/// ```
use std::sync::Arc;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The calls of this file fail with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// What:
///     `AfterPress` says whether a press leaves the notification up.
/// Why:
///     A failure's message goes after a press.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AfterPress;

/// What:
///     `AppIdentity` is who the app is to each system.
/// Why:
///     It names the app the failure's message is posted for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `Lifetime` says how long a notification stays.
/// Why:
///     The message stays until the person clears it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Lifetime } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Lifetime;

/// What:
///     `Notice` is one notification's words and settings,
///     the same on every system.
/// Why:
///     A failed job says why in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Notice;

/// What:
///     `Sound` says whether a notification may make a sound.
/// Why:
///     The message may make a sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `Urgency` says how much a notification asks for attention.
/// Why:
///     The message shows a banner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Urgency } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Urgency;

/// What:
///     `ProgressAction` is what the person asked of a progress indicator.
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
///     `ProgressLook` is the app's title and button words for a kind of job.
/// Why:
///     Its title and words are on each toast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressLook } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressLook;

/// What:
///     `ProgressView` is one moment of a job.
/// Why:
///     It is what the bar shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressView } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressView;

/// What:
///     `Poster` posts ordinary notifications.
/// Why:
///     The message of a failure is posted with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Poster } from './poster';
/// ```
use crate::windows::poster::Poster;

/// What:
///     `may_show` checks that the app is registered and not switched off.
/// Why:
///     Opening asks it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mayShow } from './poster';
/// ```
use crate::windows::poster::may_show;

/// What:
///     `Heard` is what Windows reports of a toast.
/// Why:
///     A signal carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './posted_toast';
/// ```
use crate::windows::posted_toast::Heard;

/// What:
///     `PostedToast` is the record of one toast.
/// Why:
///     The indicator is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PostedToast } from './posted_toast';
/// ```
use crate::windows::posted_toast::PostedToast;

/// What:
///     `explain` sorts a Windows error into a reason a caller can act on.
/// Why:
///     A refused call gets a reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { explain } from './toast_errors';
/// ```
use crate::windows::toast_errors::explain;

/// What:
///     `pressed_key` reads the button's key out of what a press reports.
/// Why:
///     Pause and Resume are told apart by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pressedKey } from './toast_xml';
/// ```
use crate::windows::toast_xml::pressed_key;

/// What:
///     `progress_xml` writes the XML of a job's progress toast.
/// Why:
///     The toast is made of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { progressXml } from './toast_xml';
/// ```
use crate::windows::toast_xml::progress_xml;

/// What:
///     The key of the Pause button.
///     `const` is a value fixed when the program is built;
///     its type is written after the colon.
/// Why:
///     The key sent out and the key read back are one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
const PAUSE: &str = "pause";

/// The key of the Resume button.
const RESUME: &str = "resume";

/// The tag of the one progress toast:
/// fixed,
/// so a new run of the app takes over the toast an ended run left.
const TAG: &str = "job";

/// The group of the progress toast.
const GROUP: &str = "progress";

/// What:
///     Numbers the indicators of this process.
///     `static` is one value that lives as long as the program;
///     `AtomicU32` is a 32 bit unsigned number that several threads may change safely (its siblings `u32` could not be changed through a shared name).
/// Why:
///     A signal of an earlier indicator must be told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextNumber = 1;
/// ```
static NEXT_SERIAL: AtomicU32 = AtomicU32::new(1);

/// What:
///     Something heard about an indicator.
///     The app hands it to `read`,
///     which says what the person did.
///     `struct` is a record type with named fields.
/// Why:
///     It travels from a thread of Windows to the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { field: Type };
/// ```
#[derive(Clone, Debug)]
pub struct ProgressSignal {
    /// Which indicator it was heard of.
    serial: u32,
    /// What Windows reported.
    heard: Heard,
}

/// What:
///     What a thread of Windows' calls with each signal;
///     `Arc<dyn Fn ...>` is a shared function that threads may call.
///     `type` gives a long type a short name.
/// Why:
///     The function is named in several places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Short = Long;
/// ```
type Forward = Arc<dyn Fn(ProgressSignal) -> bool + Send + Sync + 'static>;

/// What:
///     `fn(..) -> Result<..>` is a plain function handed around as a value,
///     one that captures nothing;
///     its sibling `Box<dyn Fn>` could capture,
///     which is not needed here.
/// Why:
///     A test puts its own function here and sees what would have been posted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tell = (identity: AppIdentity, notice: Notice) => void;
/// ```
type Tell = fn(&AppIdentity, &Notice) -> Result<(), NotificationError>;

/// Post `notice` as an ordinary notification of its own,
/// which nothing replaces or withdraws later.
fn post_on_its_own(
    identity: &AppIdentity,
    notice: &Notice,
) -> Result<(), NotificationError> {
    // What:
    //     `.clone()` copies the identity; `?` returns a failure at once. The `Shown` that `post` hands back is
    //     not kept.
    // Why:
    //     The notification is the person's to clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Poster.session(identity).post(notice);
    // ```
    Poster::session(identity.clone()).post(notice, None)?;
    // What:
    //     `Ok(...)` builds the success case of `Result`.
    // Why:
    //     The indicator is up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Ok(());
}

/// What:
///     The indicator that is up.
///     `struct` is a record type with named fields.
/// Why:
///     What is needed to change or remove the toast that is up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { field: Type };
/// ```
struct Indicator {
    /// The toast's record.
    toast: Arc<PostedToast>,
    /// Which indicator this is.
    serial: u32,
    /// What its button says:
    /// a change needs a new toast,
    /// because a button's words cannot be bound to data.
    paused: bool,
}

/// What:
///     The progress of a running job.
///     `struct` is a record type with named fields.
/// Why:
///     The app's thread owns one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { field: Type };
/// ```
pub struct ProgressNotification {
    /// The app's words and identity.
    look: ProgressLook,
    /// Given to each toast.
    forward: Forward,
    /// How a failed job's message is posted.
    tell: Tell,
    /// The indicator,
    /// while one is up.
    // What:
    //     `Option<T>` is a value of type `T` or nothing; `Some(...)` is the case with a value.
    // Why:
    //     There is at most one indicator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // T | undefined
    // ```
    up: Option<Indicator>,
}

/// The fill of the bar for `view`,
/// from 0 to 1,
/// and the line under it.
fn bar(view: &ProgressView) -> (String, String) {
    // What:
    //     `format!` builds a `String` from a pattern whose `{}` places are filled in; the `!` marks a macro, code written out while the program is built.
    // Why:
    //     Windows takes the fill as a text from 0 to 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `text ${value}`
    // ```
    let fill = format!("{:.2}", f64::from(view.percent.min(100)) / 100.0);
    return (fill, view.text.clone());
}

/// The progress toast's XML,
/// with the button that fits `paused`.
fn xml_of(
    look: &ProgressLook,
    paused: bool,
) -> String {
    // What:
    //     `.map(f)` changes the value inside a `Result` or `Option` and leaves failure or nothing as it is; `.map_err(f)` changes only the failure.
    // Why:
    //     A job that cannot pause gets no button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value === undefined ? undefined : f(value)
    // ```
    let button = look.pause.as_ref().map(|words| {
        if paused {
            return (RESUME, words.resume.as_str());
        }
        return (PAUSE, words.pause.as_str());
    });
    return progress_xml(
        &look.title,
        look.identity.windows_toast_body_scheme.as_deref(),
        button,
    );
}

/// What:
///     Methods of `ProgressNotification`.
///     `impl Name { ... }` holds the methods of the type `Name`;
///     `&self` is `this`,
///     lent for reading,
///     and `&mut self` is `this`,
///     lent for changing.
/// Why:
///     What the app does with an indicator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Name { method() {} }
/// ```
impl ProgressNotification {
    /// Build it with nothing shown.
    /// `forward` is called from a thread of Windows' with each signal;
    /// what it returns is not needed here,
    /// because there is no listener to end.
    pub fn session(
        look: ProgressLook,
        forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        return ProgressNotification {
            look,
            // What:
            //     `Arc` ("atomically reference counted") is a pointer several owners share, also across threads (its sibling `Rc` is for one thread only); `Arc::new` moves a value behind one.
            // Why:
            //     Each toast gets a pointer to it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Built in: every object reference is shared.
            // ```
            forward: Arc::new(forward),
            tell: post_on_its_own,
            // What:
            //     `None` is the empty case of `Option`.
            // Why:
            //     Nothing is up yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // undefined
            // ```
            up: None,
        };
    }

    /// Put the indicator up.
    ///
    /// # Errors
    /// `NoService` for an app that is not registered,
    /// `Refused` when its notifications are switched off,
    /// else Windows' own refusal.
    pub fn open(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        let id = self.look.identity.windows_app_user_model_id.as_str();
        // What:
        //     `?` after a `Result`: on success it takes the value out, on failure it leaves this function at once with that error.
        // Why:
        //     Nothing is shown when the app may not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = call(); // a throw leaves the function
        // ```
        may_show(id)?;
        let serial = NEXT_SERIAL.fetch_add(1, Ordering::Relaxed);
        // What:
        //     `Arc::clone(&x)` makes one more pointer to the same value; nothing inside is copied.
        // Why:
        //     The handler outlives this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = x;
        // ```
        let forward = Arc::clone(&self.forward);
        let toast = PostedToast::new(
            id,
            TAG.to_string(),
            GROUP,
            // A press on Pause or on the body leaves the indicator up.
            true,
            xml_of(&self.look, view.paused),
            // `Some`: this toast has a bar.
            Some(bar(view)),
            // What:
            //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
            // Why:
            //     It runs on a thread of Windows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // (input) => ...
            // ```
            move |heard| {
                // `let _` drops the answer whether anybody took the signal.
                let _ = forward(ProgressSignal {
                    serial,
                    heard,
                });
            },
        );
        // What:
        //     `if let Some(x) = value` runs its block only when there is a value, and names it `x`.
        // Why:
        //     An indicator already up is told never to come back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value !== undefined) { const x = value; }
        // ```
        if let Some(before) = self.up.take() {
            before.toast.retire();
        }
        // What:
        //     `.map(f)` changes the value inside a `Result` or `Option` and leaves failure or nothing as it is; `.map_err(f)` changes only the failure.
        // Why:
        //     Windows' error becomes the caller's reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value === undefined ? undefined : f(value)
        // ```
        toast.show(true).map_err(explain)?;
        // Asked again: before the app's first toast Windows had no setting to report.
        may_show(id)?;
        self.up = Some(Indicator {
            toast,
            serial,
            paused: view.paused,
        });
        return Ok(());
    }

    /// Show `view`:
    /// new values go into the toast that is there;
    /// a change between paused and running shows it anew,
    /// for the button's words.
    ///
    /// # Errors
    /// Windows' refusal.
    pub fn update(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        // What:
        //     `let Some(x) = value else { return }` names the value, or leaves when there is none.
        // Why:
        //     A closed indicator takes no update.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const x = value; if (x === undefined) return;
        // ```
        let Some(open) = self.up.as_mut() else {
            tracing::debug!("progress update dropped: no indicator is open");
            return Ok(());
        };
        let (value, status) = bar(view);
        if open.paused != view.paused {
            open.toast
                .change(xml_of(&self.look, view.paused), Some((value, status)));
            open.toast.show(true).map_err(explain)?;
            open.paused = view.paused;
            return Ok(());
        }
        // A toast the person closed is not put back.
        if !open.toast.update(value, status).map_err(explain)? {
            tracing::debug!("progress update dropped: Windows no longer has the toast");
        }
        return Ok(());
    }

    /// Take the indicator out of the notification center,
    /// however the job ended.
    /// A failure is then told:
    /// nobody asked for it,
    /// so it may not end without a word (D148).
    /// Its message is an ordinary notification of its own,
    /// also when no indicator is up
    /// (the person may have closed it).
    ///
    /// # Errors
    /// Windows' refusal;
    /// for a failure also the reasons `post` has.
    pub fn close(
        &mut self,
        end: &ProgressEnd,
    ) -> Result<(), NotificationError> {
        // What:
        //     `match` on `.take()`: `.take()` moves the indicator out and leaves `None`; the result of removing
        //     its toast is kept in `removed` and handed back at the end.
        // Why:
        //     A removal Windows refuses must not keep the failure from being told.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = this.up; this.up = undefined;
        // ```
        let removed = match self.up.take() {
            Some(open) => open.toast.remove().map_err(explain),
            None => {
                tracing::debug!("progress close: no indicator is open");
                Ok(())
            }
        };
        // What:
        //     `if let ProgressEnd::Failed(message) = end` runs only for that one case and names the text it carries.
        // Why:
        //     Only a failure is told.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end.kind === 'failed') this.tell(this.look.identity, failureNotice);
        // ```
        if let ProgressEnd::Failed(message) = end {
            // What:
            //     A `Notice` built field by field; `Vec::new()` is an empty list.
            // Why:
            //     A banner and the usual sound: the person did not cause this.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const notice = { title: look.title, body: message, buttons: [] };
            // ```
            let notice = Notice {
                title: self.look.title.clone(),
                body: message.clone(),
                urgency: Urgency::Normal,
                channel: None,
                sound: Sound::Allowed,
                lifetime: Lifetime::UntilWithdrawn,
                buttons: Vec::new(),
                after_press: AfterPress::Goes,
            };
            (self.tell)(&self.look.identity, &notice)?;
        }
        return removed;
    }

    /// Forget the indicator without a call,
    /// after Windows failed.
    pub fn forget(&mut self) {
        if let Some(open) = self.up.take() {
            open.toast.retire();
        }
    }

    /// What:
    ///     What the person did,
    ///     if the signal is about the indicator that is up.
    ///     `Option<T>` is a value of type `T` or nothing;
    ///     `Some(...)` is the case with a value.
    /// Why:
    ///     A signal may mean nothing to the app.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// T | undefined
    /// ```
    pub fn read(
        &mut self,
        signal: &ProgressSignal,
    ) -> Option<ProgressAction> {
        // `?` on an `Option` returns `None` at once when nothing is up.
        if self.up.as_ref()?.serial != signal.serial {
            tracing::debug!("signal ignored: an indicator that is gone");
            return None;
        }
        // What:
        //     `match` picks one branch by the case or the value; every possibility must have one, and `_` stands for all the others.
        // Why:
        //     Each thing heard becomes what the app asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (value) { ... }
        // ```
        return match &signal.heard {
            Heard::Dismissed => {
                self.forget();
                Some(ProgressAction::Dismissed)
            }
            // `match` on `Option<&str>`: a button's key, or a click on the body.
            Heard::Pressed(arguments) => match pressed_key(arguments) {
                Some(PAUSE) => Some(ProgressAction::PauseAsked),
                Some(RESUME) => Some(ProgressAction::ResumeAsked),
                // No key: the toast's body was clicked, which asks nothing of the job. On Windows
                // the body opens the toast click scheme instead, so the running player hears nothing.
                None => None,
                Some(_) => None,
            },
        };
    }
}

/// What:
///     Tests of what is heard.
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path]` names the file the module is read from.
/// Why:
///     The tests see private names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // progress.test.ts beside progress.ts
/// ```
#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
