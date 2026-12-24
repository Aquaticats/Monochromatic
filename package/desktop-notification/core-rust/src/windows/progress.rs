//! The progress of a running job:
//! one toast with a progress bar,
//! whose values are changed in place,
//! and at most one button,
//! Pause or Resume,
//! Windows only.
//! It is posted without a banner and without a sound.

/// Imports the number that tells one indicator from the one before it.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
/// Imports the shared pointer through which each toast holds the forwarding function.
use std::sync::Arc;

/// Imports the reason a notification could not be had.
use crate::what_every_system_shares::notification_error::NotificationError;
/// What:
///     `AppIdentity`,
///     `Notice` and its plain words,
///     the same on every system.
/// Why:
///     A failed job's message is an ordinary notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity, Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};
/// Imports the app's words,
/// what is shown,
/// how it ends and what the person did.
use crate::what_every_system_shares::progress_view::{
    ProgressAction,
    ProgressEnd,
    ProgressLook,
    ProgressView,
};
/// Imports the check that Windows lets the app show toasts.
use crate::windows::poster::{
    Poster,
    may_show,
};
/// Imports the record of one toast.
use crate::windows::posted_toast::{
    Heard,
    PostedToast,
};
/// Imports the sorting of a Windows error.
use crate::windows::toast_errors::explain;
/// Imports the XML of the progress toast and the reading of a press.
use crate::windows::toast_xml::{
    pressed_key,
    progress_xml,
};

/// The key of the Pause button.
const PAUSE: &str = "pause";

/// The key of the Resume button.
const RESUME: &str = "resume";

/// The tag of the one progress toast:
/// fixed,
/// so a new run of the app takes over the toast an ended run left.
const TAG: &str = "job";

/// The group of the progress toast.
const GROUP: &str = "progress";

/// Numbers the indicators of this process.
static NEXT_SERIAL: AtomicU32 = AtomicU32::new(1);

/// Something heard about an indicator.
/// The app hands it to `read`,
/// which says what the person did.
#[derive(Clone, Debug)]
pub struct ProgressSignal {
    /// Which indicator it was heard of.
    serial: u32,
    /// What Windows reported.
    heard: Heard,
}

/// What a thread of Windows' calls with each signal;
/// `Arc<dyn Fn ...>` is a shared function that threads may call.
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
    //     `.clone()` copies the identity. The `Shown` that `post` hands back is not kept
    //     (`.map(|_shown| ())` swaps it for "nothing").
    // Why:
    //     The notification is the person's to clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Poster.session(identity).post(notice);
    // ```
    return Poster::session(identity.clone())
        .post(notice, None)
        .map(|_shown| return ());
}

/// The indicator that is up.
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

/// The progress of a running job.
pub struct ProgressNotification {
    /// The app's words and identity.
    look: ProgressLook,
    /// Given to each toast.
    forward: Forward,
    /// How a failed job's message is posted.
    tell: Tell,
    /// The indicator,
    /// while one is up.
    up: Option<Indicator>,
}

/// The fill of the bar for `view`,
/// from 0 to 1,
/// and the line under it.
fn bar(view: &ProgressView) -> (String, String) {
    // `f64::from` widens without loss; `{:.2}` writes two decimals, one for each percent.
    let fill = format!("{:.2}", f64::from(view.percent.min(100)) / 100.0);
    return (fill, view.text.clone());
}

/// The progress toast's XML,
/// with the button that fits `paused`.
fn xml_of(
    look: &ProgressLook,
    paused: bool,
) -> String {
    // `.map` makes the pair only when the job can be paused.
    let button = look.pause.as_ref().map(|words| {
        if paused {
            return (RESUME, words.resume.as_str());
        }
        return (PAUSE, words.pause.as_str());
    });
    return progress_xml(&look.title, button);
}

/// Methods of `ProgressNotification`.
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
            // `Arc::new` shares the function between the toasts.
            forward: Arc::new(forward),
            tell: post_on_its_own,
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
        may_show(id)?;
        let serial = NEXT_SERIAL.fetch_add(1, Ordering::Relaxed);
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
            move |heard| {
                // `let _` drops the answer whether anybody took the signal.
                let _ = forward(ProgressSignal {
                    serial,
                    heard,
                });
            },
        );
        if let Some(before) = self.up.take() {
            before.toast.retire();
        }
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
        // `.as_mut()` borrows the indicator so it can be changed.
        let Some(open) = self.up.as_mut() else {
            tracing::debug!("progress update dropped: no indicator is open");
            return Ok(());
        };
        let (value, status) = bar(view);
        if open.paused != view.paused {
            open.toast.change(xml_of(&self.look, view.paused), Some((value, status)));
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

    /// What the person did,
    /// if the signal is about the indicator that is up.
    pub fn read(
        &mut self,
        signal: &ProgressSignal,
    ) -> Option<ProgressAction> {
        // `?` on an `Option` returns `None` at once when nothing is up.
        if self.up.as_ref()?.serial != signal.serial {
            tracing::debug!("signal ignored: an indicator that is gone");
            return None;
        }
        // `&signal.heard` looks at the case without moving it.
        return match &signal.heard {
            Heard::Dismissed => {
                self.forget();
                Some(ProgressAction::Dismissed)
            }
            // `match` on `Option<&str>`: a button's key, or a click on the body.
            Heard::Pressed(arguments) => match pressed_key(arguments) {
                Some(PAUSE) => Some(ProgressAction::PauseAsked),
                Some(RESUME) => Some(ProgressAction::ResumeAsked),
                _ => None,
            },
        };
    }
}

/// Tests of what is heard.
#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
