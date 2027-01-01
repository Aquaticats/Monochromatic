//! One toast as this program knows it:
//! what it was made of,
//! so it can be shown again,
//! and what hears its presses.
//!
//! Windows takes a toast down at every press,
//! on a button or on its body.
//! A toast that stays is therefore shown again at once,
//! without a banner.

/// What:
///     `Mutex` is the standard library's lock:
///     one holder at a time reaches the value inside.
///     Its sibling `RwLock` lets many read at once.
/// Why:
///     A withdrawal and a showing after a press must not pass each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so there is nothing to lock.
/// ```
use std::sync::Mutex;

/// What:
///     `MutexGuard` is the lock while it is held;
///     dropping it releases the lock.
/// Why:
///     The helper below hands it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart.
/// ```
use std::sync::MutexGuard;

/// What:
///     `PoisonError` is what `lock` answers after a panic happened while the lock was held.
/// Why:
///     A panic elsewhere must not silence the toast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart.
/// ```
use std::sync::PoisonError;

/// What:
///     `Arc` is a pointer that several owners share,
///     also across threads;
///     its sibling `Rc` is for one thread only.
/// Why:
///     Each event handler holds the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference is shared.
/// ```
use std::sync::Arc;

/// What:
///     `HSTRING` is Windows' own kind of text,
///     in 16 bit units.
/// Why:
///     Every text goes to Windows in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use ::windows::core::HSTRING;

/// What:
///     `IInspectable` is any Windows object,
///     before it is asked which one it is.
/// Why:
///     A press hands over one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unknown
/// ```
use ::windows::core::IInspectable;

/// What:
///     `Interface` is the trait whose `cast` asks a Windows object for another of its faces;
///     `as _` brings the method in without a name.
/// Why:
///     The press is read from the plain object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A type guard.
/// ```
use ::windows::core::Interface as _;

/// What:
///     `XmlDocument` is Windows' XML document,
///     which a toast is made from.
/// Why:
///     The XML text is loaded into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new DOMParser()
/// ```
use ::windows::Data::Xml::Dom::XmlDocument;

/// What:
///     `TypedEventHandler` is the shape Windows wants an event handler in.
/// Why:
///     Each of the three events takes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (sender, args) => void
/// ```
use ::windows::Foundation::TypedEventHandler;

/// What:
///     `NotificationData` is the named values a toast's progress bar is bound to.
/// Why:
///     The bar's values travel in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>
/// ```
use ::windows::UI::Notifications::NotificationData;

/// What:
///     `NotificationUpdateResult` says whether an update found its toast.
/// Why:
///     A toast the person closed is not found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'succeeded' | 'failed' | 'notFound'
/// ```
use ::windows::UI::Notifications::NotificationUpdateResult;

/// What:
///     `ToastActivatedEventArgs` is what a press reports.
/// Why:
///     It holds the arguments of what was pressed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NotificationEvent
/// ```
use ::windows::UI::Notifications::ToastActivatedEventArgs;

/// What:
///     `ToastDismissalReason` is why a toast left the screen.
/// Why:
///     Only the person closing it counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'userCanceled' | 'timedOut' | 'applicationHidden'
/// ```
use ::windows::UI::Notifications::ToastDismissalReason;

/// What:
///     `ToastDismissedEventArgs` carries that reason.
/// Why:
///     The reason is read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Event
/// ```
use ::windows::UI::Notifications::ToastDismissedEventArgs;

/// What:
///     `ToastFailedEventArgs` carries why Windows could not show a toast.
/// Why:
///     The code goes into the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ErrorEvent
/// ```
use ::windows::UI::Notifications::ToastFailedEventArgs;

/// What:
///     `ToastNotification` is one toast.
/// Why:
///     The record makes a new one at each showing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Notification(title)
/// ```
use ::windows::UI::Notifications::ToastNotification;

/// What:
///     `ToastNotificationManager` is Windows' door to an app's toasts:
///     it shows them and lists and removes the ones that are up.
/// Why:
///     Removing goes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The Notification constructor and registration.getNotifications().
/// ```
use ::windows::UI::Notifications::ToastNotificationManager;

/// What:
///     `ToastNotifier` shows the toasts of one app.
/// Why:
///     Showing and updating go through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ServiceWorkerRegistration
/// ```
use ::windows::UI::Notifications::ToastNotifier;

/// What:
///     `PROGRESS_STATUS` is the name the line under the bar is bound to.
/// Why:
///     The line under the bar is filled under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRESS_STATUS } from './toast_xml';
/// ```
use crate::windows::toast_xml::PROGRESS_STATUS;

/// What:
///     `PROGRESS_VALUE` is the name the fill of the bar is bound to.
/// Why:
///     The fill of the bar is given under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRESS_VALUE } from './toast_xml';
/// ```
use crate::windows::toast_xml::PROGRESS_VALUE;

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

/// What:
///     What hears a toast:
///     a shared function that any thread may call.
///     `Box<dyn Fn ...>` is "some function of this shape,
///     owned".
///     `Box::new` puts a value on the heap;
///     `Box<dyn Fn(..)>` is "some function of this shape,
///     owned".
/// Why:
///     The two kinds of toast hear differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hearing: (heard: Heard) => void = f;
/// ```
type Hearing = Box<dyn Fn(Heard) + Send + Sync + 'static>;

/// What:
///     What a toast is made of now.
///     `struct` is a record type with named fields.
/// Why:
///     It is what changes while a toast is up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { field: Type };
/// ```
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

/// What:
///     One toast that can be shown,
///     shown again,
///     updated and removed.
///     `struct` is a record type with named fields.
/// Why:
///     One record per toast,
///     held by the app and by the handlers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { field: Type };
/// ```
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
    // What:
    //     `Mutex` is a lock around a value: `.lock()` waits for it and hands out a guard, and dropping the guard releases it.
    // Why:
    //     This one lock keeps a withdrawn toast from coming back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Built in: one thread, so nothing to lock.
    // ```
    content: Mutex<Content>,
}

/// What:
///     Methods of `PostedToast`.
///     `impl Name { ... }` holds the methods of the type `Name`;
///     `&self` is `this`,
///     lent for reading,
///     and `&mut self` is `this`,
///     lent for changing.
/// Why:
///     All that is done with one toast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Name { method() {} }
/// ```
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
        // What:
        //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
        // Why:
        //     The caller says what hears the toast.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (input) => ...
        // ```
        hearing: impl Fn(Heard) + Send + Sync + 'static,
    ) -> Arc<PostedToast> {
        // What:
        //     `Arc` ("atomically reference counted") is a pointer several owners share, also across threads (its sibling `Rc` is for one thread only); `Arc::new` moves a value behind one.
        // Why:
        //     The handlers need their own pointer to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in: every object reference is shared.
        // ```
        return Arc::new(PostedToast {
            // What:
            //     `.to_string()` copies a borrowed text (`&str`) into an owned one (`String`), which may be kept.
            // Why:
            //     The record outlives the call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const owned = `${text}`;
            // ```
            id: id.to_string(),
            tag,
            group,
            stays,
            // What:
            //     `Box::new` puts a value on the heap; `Box<dyn Fn(..)>` is "some function of this shape, owned".
            // Why:
            //     The field holds any such function.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const hearing: (heard: Heard) => void = f;
            // ```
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

    /// What:
    ///     Reach what the toast is made of.
    ///     `MutexGuard` is the lock held:
    ///     it is released when the value is dropped.
    ///     `<'a>` names how long a borrowed value stays valid,
    ///     so the compiler can check that the result does not outlive it.
    /// Why:
    ///     The guard cannot outlive the record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: garbage collection keeps it alive.
    /// ```
    fn content(&self) -> MutexGuard<'_, Content> {
        // What:
        //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
        // Why:
        //     A poisoned lock still hands out the value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (input) => ...
        // ```
        return self.content.lock().unwrap_or_else(PoisonError::into_inner);
    }

    /// Change what the toast is made of,
    /// without showing anything.
    pub fn change(
        &self,
        xml: String,
        progress: Option<(String, String)>,
    ) {
        // What:
        //     `&value` lends the value to the call without giving it away; `&mut value` lends it so it can be changed.
        // Why:
        //     The guard is written through.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in: TS passes objects by reference.
        // ```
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
            // What:
            //     `Ok(...)` builds the success case of `Result`.
            // Why:
            //     A handler answers that all went well.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value;
            // ```
            return Ok(());
        }
        // What:
        //     `?` after a `Result`: on success it takes the value out, on failure it leaves this function at once with that error.
        // Why:
        //     A refused step ends the showing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = call(); // a throw leaves the function
        // ```
        let document = XmlDocument::new()?;
        // What:
        //     `&value` lends the value to the call without giving it away; `&mut value` lends it so it can be changed.
        // Why:
        //     Windows only reads the copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in: TS passes objects by reference.
        // ```
        document.LoadXml(&HSTRING::from(content.xml.as_str()))?;
        let toast = ToastNotification::CreateToastNotification(&document)?;
        toast.SetTag(&HSTRING::from(self.tag.as_str()))?;
        toast.SetGroup(&HSTRING::from(self.group))?;
        toast.SetSuppressPopup(quietly)?;
        // What:
        //     `if let Some(x) = value` runs its block only when there is a value, and names it `x`.
        // Why:
        //     Only the progress toast has values to bind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value !== undefined) { const x = value; }
        // ```
        if let Some((value, status)) = content.progress.as_ref() {
            toast.SetData(&progress_data(value, status)?)?;
        }
        self.listen(&toast)?;
        return self.notifier()?.Show(&toast);
    }

    /// What:
    ///     Attach the three event handlers to `toast`.
    ///     Windows keeps them while it keeps the toast,
    ///     also after this program has let its own copy of the toast go.
    ///     `Result<A, E>` is either a success `Ok(A)` or a failure `Err(E)`;
    ///     `()` in the place of `A` means "success with nothing to hand back".
    /// Why:
    ///     Attaching a handler can be refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // returns A or throws E
    /// ```
    fn listen(
        self: &Arc<Self>,
        toast: &ToastNotification,
    ) -> ::windows::core::Result<()> {
        // What:
        //     `Arc::clone(&x)` makes one more pointer to the same value; nothing inside is copied.
        // Why:
        //     The handler runs after this function returned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = x;
        // ```
        let pressed = Arc::clone(self);
        // What:
        //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
        // Why:
        //     Windows calls it at a press.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (input) => ...
        // ```
        toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(
            move |_, args| {
                // `.as_ref()` looks at the maybe-missing object; `.cast` asks it for the press's face.
                let arguments = args
                    .as_ref()
                    // What:
                    //     `.and_then(f)` goes on with a second step that can itself fail, only when the first succeeded.
                    // Why:
                    //     Each step may come up empty.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // await first().then(second)
                    // ```
                    .and_then(|object| return object.cast::<ToastActivatedEventArgs>().ok())
                    .and_then(|activated| return activated.Arguments().ok())
                    // What:
                    //     `.map(f)` changes the value inside a `Result` or `Option` and leaves failure or nothing as it is; `.map_err(f)` changes only the failure.
                    // Why:
                    //     The arguments become an ordinary text.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // value === undefined ? undefined : f(value)
                    // ```
                    .map(|words| return words.to_string_lossy())
                    // What:
                    //     `.unwrap_or(x)` takes the value out of an `Option`, or `x` when there is none.
                    // Why:
                    //     A press without arguments counts as none.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // value ?? x
                    // ```
                    .unwrap_or_default();
                pressed.pressed(arguments);
                return Ok(());
            },
        ))?;
        let dismissed = Arc::clone(self);
        toast.Dismissed(&TypedEventHandler::<
            ToastNotification,
            ToastDismissedEventArgs,
        >::new(move |_, args| {
            let reason = args.as_ref().and_then(|event| return event.Reason().ok());
            // What:
            //     `Option<T>` is a value of type `T` or nothing; `Some(...)` is the case with a value.
            // Why:
            //     The reason may be missing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // T | undefined
            // ```
            if reason == Some(ToastDismissalReason::UserCanceled) {
                (dismissed.hearing)(Heard::Dismissed);
            }
            return Ok(());
        }))?;
        // What:
        //     `.clone()` makes a second copy of a value that must also stay where it is.
        // Why:
        //     The handler keeps its own copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const copy = structuredClone(value);
        // ```
        let tag = self.tag.clone();
        toast.Failed(
            &TypedEventHandler::<ToastNotification, ToastFailedEventArgs>::new(move |_, args| {
                let code = args
                    .as_ref()
                    .and_then(|event| return event.ErrorCode().ok());
                // What:
                //     `tracing::debug!` writes a log line with named values; `%value` writes it as readable text and `?value` in its debugging form.
                // Why:
                //     A toast Windows could not show leaves a line in the log.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // logger.debug({ value });
                // ```
                tracing::debug!(tag = %tag, ?code, "Windows could not show a toast");
                return Ok(());
            }),
        )?;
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
            // What:
            //     `if let Some(x) = value` runs its block only when there is a value, and names it `x`.
            // Why:
            //     Only a toast that stays is shown again, and a failure is logged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (value !== undefined) { const x = value; }
            // ```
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
        // What:
        //     `Ok(...)` builds the success case of `Result`.
        // Why:
        //     False says the toast is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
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

/// What:
///     Tests of the record without a showing.
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path]` names the file the module is read from.
/// Why:
///     The test reaches the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // progress.test.ts beside progress.ts
/// ```
#[cfg(test)]
#[path = "posted_toast_tests.rs"]
mod tests;
