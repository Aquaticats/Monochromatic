//! One toast as this program knows it:
//! what it was made of,
//! so it can be shown again,
//! and what hears its presses.
//!
//! Windows takes a toast down at every press,
//! on a button or on its body.
//! A toast that stays is therefore shown again at once,
//! without a banner.

/// Imports the lock that guards what a toast is made of.
use std::sync::{
    Mutex,
    MutexGuard,
    PoisonError,
};
/// Imports the shared pointer through which each event handler holds the toast's record.
use std::sync::Arc;

/// What:
///     The outside library's types:
///     `HSTRING` is Windows' text,
///     `IInspectable` any Windows object,
///     `Interface` the trait whose `cast` asks an object for another of its faces.
/// Why:
///     A toast's events hand over plain objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `unknown`, narrowed with a type guard.
/// ```
use ::windows::core::{
    HSTRING,
    IInspectable,
    Interface as _,
};
/// Imports Windows' XML document,
/// which a toast is made from.
use ::windows::Data::Xml::Dom::XmlDocument;
/// Imports the shape of a Windows event handler.
use ::windows::Foundation::TypedEventHandler;
/// Imports the toast,
/// its data,
/// its events and the manager that shows and removes it.
use ::windows::UI::Notifications::{
    NotificationData,
    NotificationUpdateResult,
    ToastActivatedEventArgs,
    ToastDismissalReason,
    ToastDismissedEventArgs,
    ToastFailedEventArgs,
    ToastNotification,
    ToastNotificationManager,
    ToastNotifier,
};

/// Imports the names of the values a progress bar is bound to.
use crate::windows::toast_xml::{
    PROGRESS_STATUS,
    PROGRESS_VALUE,
};

/// What:
///     `Heard` is what Windows reports of a toast;
///     an `enum` is TypeScript's union of named cases.
/// Why:
///     The poster and the progress indicator act on different things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Heard = { kind: 'pressed'; arguments: string } | { kind: 'dismissed' };
/// ```
#[derive(Clone, Debug)]
pub enum Heard {
    /// A press,
    /// with what the pressed thing reports.
    Pressed(
        /// The arguments of the button or of the body.
        String,
    ),
    /// The person closed the toast.
    Dismissed,
}

/// What hears a toast:
/// a shared function that any thread may call.
/// `Box<dyn Fn ...>` is "some function of this shape,
/// owned".
type Hearing = Box<dyn Fn(Heard) + Send + Sync + 'static>;

/// What a toast is made of now.
pub struct Content {
    /// The toast's XML.
    pub xml: String,
    /// The fill (0 to 1) and the line of a progress bar;
    /// `None` for a toast without one.
    pub progress: Option<(String, String)>,
    /// Set once the toast is withdrawn or replaced:
    /// it is then never shown again.
    gone: bool,
}

/// One toast that can be shown,
/// shown again,
/// updated and removed.
pub struct PostedToast {
    /// The app's AppUserModelID.
    id: String,
    /// The toast's own name among the app's toasts.
    tag: String,
    /// The family the name belongs to.
    group: &'static str,
    /// Whether a press leaves it up.
    stays: bool,
    /// What hears its presses.
    hearing: Hearing,
    /// What it is made of.
    /// The one lock of this folder:
    /// a press is heard on a thread of Windows' and shows the toast again,
    /// and without the lock a withdrawal on the app's thread could come between
    /// that thread's look at `gone` and its showing,
    /// which would bring a withdrawn toast back.
    content: Mutex<Content>,
}

/// Methods of `PostedToast`.
impl PostedToast {
    /// Build the record;
    /// nothing is shown yet.
    /// `Arc<PostedToast>` is a shared pointer:
    /// the event handlers hold it too.
    pub fn new(
        id: &str,
        tag: String,
        group: &'static str,
        stays: bool,
        xml: String,
        progress: Option<(String, String)>,
        // `impl Fn` is "any function of this shape"; `'static` says it borrows nothing.
        hearing: impl Fn(Heard) + Send + Sync + 'static,
    ) -> Arc<PostedToast> {
        // `Arc::new` shares the record; `Box::new` gives the function a fixed size.
        return Arc::new(PostedToast {
            // `.to_string()` makes an owned copy.
            id: id.to_string(),
            tag,
            group,
            stays,
            hearing: Box::new(hearing),
            content: Mutex::new(Content {
                xml,
                progress,
                gone: false,
            }),
        });
    }

    /// The toast's own name among the app's toasts.
    /// `&str` lends the text.
    pub fn tag(&self) -> &str {
        return &self.tag;
    }

    /// Reach what the toast is made of.
    /// `MutexGuard` is the lock held:
    /// it is released when the value is dropped.
    fn content(&self) -> MutexGuard<'_, Content> {
        // A panic while the lock was held leaves usable texts behind, so the value is taken anyway.
        return self.content.lock().unwrap_or_else(PoisonError::into_inner);
    }

    /// Change what the toast is made of,
    /// without showing anything.
    pub fn change(
        &self,
        xml: String,
        progress: Option<(String, String)>,
    ) {
        // `mut`: the guard is written through.
        let mut content = self.content();
        content.xml = xml;
        content.progress = progress;
    }

    /// What:
    ///     `show` puts the toast up,
    ///     in place of one with the same tag and group;
    ///     `quietly` without a banner.
    ///     `self: &Arc<Self>` takes the shared pointer itself,
    ///     so the handlers can keep a copy.
    /// Why:
    ///     The first showing,
    ///     a replacement and a showing after a press are the same steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// show(quietly: boolean): void // throws
    /// ```
    pub fn show(
        self: &Arc<Self>,
        quietly: bool,
    ) -> ::windows::core::Result<()> {
        let content = self.content();
        if content.gone {
            // `Ok(())`: there is nothing to do.
            return Ok(());
        }
        // `?` returns a failed call to the caller; `::new()` asks Windows for an empty document.
        let document = XmlDocument::new()?;
        // `&HSTRING::from(...)` lends Windows a copy of the text in its own form.
        document.LoadXml(&HSTRING::from(content.xml.as_str()))?;
        let toast = ToastNotification::CreateToastNotification(&document)?;
        toast.SetTag(&HSTRING::from(self.tag.as_str()))?;
        toast.SetGroup(&HSTRING::from(self.group))?;
        toast.SetSuppressPopup(quietly)?;
        if let Some((value, status)) = content.progress.as_ref() {
            toast.SetData(&progress_data(value, status)?)?;
        }
        self.listen(&toast)?;
        return self.notifier()?.Show(&toast);
    }

    /// Attach the three event handlers to `toast`.
    /// Windows keeps them while it keeps the toast,
    /// also after this program has let its own copy of the toast go.
    fn listen(
        self: &Arc<Self>,
        toast: &ToastNotification,
    ) -> ::windows::core::Result<()> {
        // `Arc::clone` makes one more pointer to the same record for the handler.
        let pressed = Arc::clone(self);
        // `move |_, args|` is a closure that takes `pressed` along; `_` is the unused sender.
        toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, args| {
            // `.as_ref()` looks at the maybe-missing object; `.cast` asks it for the press's face.
            let arguments = args
                .as_ref()
                .and_then(|object| return object.cast::<ToastActivatedEventArgs>().ok())
                .and_then(|activated| return activated.Arguments().ok())
                .map(|words| return words.to_string_lossy())
                .unwrap_or_default();
            pressed.pressed(arguments);
            return Ok(());
        }))?;
        let dismissed = Arc::clone(self);
        toast.Dismissed(&TypedEventHandler::<ToastNotification, ToastDismissedEventArgs>::new(move |_, args| {
            let reason = args.as_ref().and_then(|event| return event.Reason().ok());
            // A banner that timed out moved to the notification center; only the person's close counts.
            if reason == Some(ToastDismissalReason::UserCanceled) {
                (dismissed.hearing)(Heard::Dismissed);
            }
            return Ok(());
        }))?;
        let tag = self.tag.clone();
        toast.Failed(&TypedEventHandler::<ToastNotification, ToastFailedEventArgs>::new(move |_, args| {
            let code = args.as_ref().and_then(|event| return event.ErrorCode().ok());
            // `?code` writes the value in its debugging form.
            tracing::debug!(tag = %tag, ?code, "Windows could not show a toast");
            return Ok(());
        }))?;
        return Ok(());
    }

    /// A press,
    /// on a thread of Windows':
    /// show a toast that stays again,
    /// then tell what hears it.
    fn pressed(
        self: &Arc<Self>,
        arguments: String,
    ) {
        tracing::debug!(tag = %self.tag, "a toast was pressed");
        if self.stays
            && let Err(error) = self.show(true)
        {
            tracing::debug!(%error, "a pressed toast could not be shown again");
        }
        (self.hearing)(Heard::Pressed(arguments));
    }

    /// Give the progress bar new values,
    /// without a new toast.
    /// Answers false when Windows no longer has the toast.
    pub fn update(
        &self,
        value: String,
        status: String,
    ) -> ::windows::core::Result<bool> {
        let mut content = self.content();
        let data = progress_data(&value, &status)?;
        // Kept so a showing after a press has the newest values.
        content.progress = Some((value, status));
        let answered = self.notifier()?.UpdateWithTagAndGroup(
            &data,
            &HSTRING::from(self.tag.as_str()),
            &HSTRING::from(self.group),
        )?;
        return Ok(answered == NotificationUpdateResult::Succeeded);
    }

    /// Take the toast out of the notification center and never show it again.
    pub fn remove(&self) -> ::windows::core::Result<()> {
        let mut content = self.content();
        content.gone = true;
        return ToastNotificationManager::History()?.RemoveGroupedTagWithId(
            &HSTRING::from(self.tag.as_str()),
            &HSTRING::from(self.group),
            &HSTRING::from(self.id.as_str()),
        );
    }

    /// Never show the toast again,
    /// without a call to Windows:
    /// another toast takes its tag.
    pub fn retire(&self) {
        self.content().gone = true;
    }

    /// The object that shows this app's toasts.
    fn notifier(&self) -> ::windows::core::Result<ToastNotifier> {
        return notifier_of(&self.id);
    }
}

/// The object that shows the toasts of the app called `id`.
pub fn notifier_of(id: &str) -> ::windows::core::Result<ToastNotifier> {
    return ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(id));
}

/// The data a progress bar is bound to.
/// Sequence number 0 says "always apply this".
fn progress_data(
    value: &str,
    status: &str,
) -> ::windows::core::Result<NotificationData> {
    let data = NotificationData::new()?;
    let values = data.Values()?;
    values.Insert(&HSTRING::from(PROGRESS_VALUE), &HSTRING::from(value))?;
    values.Insert(&HSTRING::from(PROGRESS_STATUS), &HSTRING::from(status))?;
    data.SetSequenceNumber(0)?;
    return Ok(data);
}

/// Tests of the record without a showing.
#[cfg(test)]
#[path = "posted_toast_tests.rs"]
mod tests;
