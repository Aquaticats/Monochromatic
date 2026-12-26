//! What:
//!  The desktop notification `watch` sends after it reverts a hand-edited generated file.
//! Why:
//!  The retired TypeScript watcher told the desktop when a managed file was edited from outside and put back
//! (`package/file-enforcer/core/src/watch/notify.ts` at `e7b5130459^`),
//! and the Rust watcher lost that message.
//!  It is posted through `monochromatic-desktop-notification` on a channel of its own,
//! named `monochromatic-generated-file-put-back`,
//! which System Settings lists as "Generated file put back",
//! so a person can set this kind of notification apart from every other.
//!  Each one is posted from a thread of its own,
//! and one that cannot be shown becomes a `notification-not-shown` warning of the watch and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class WatchNotifier { notifyEdited(path: string): void; reportFinished(sink: EventSink): void; finish(sink: EventSink): void }
//! ```

/// Import the record of one output line.
/// What:
///     `Event` is this crate's own type,
///     from `src/event.rs`.
///     Each line a command prints is one.
///     `crate::` starts a path at the top of this crate.
/// Why:
///     A notification that could not be shown is reported as such a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Event } from './event';
/// ```
use crate::event::Event;
/// Import what receives output lines.
/// What:
///     `EventSink` is this crate's own trait,
///     TypeScript's interface:
///     whatever has an `emit` for an `Event`.
/// Why:
///     The watch hands its connection to the client here,
///     and a test hands a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { EventSink } from './event';
/// ```
use crate::event::EventSink;
/// Import the reason a notification could not be had.
/// What:
///     `monochromatic_desktop_notification` is this repository's own library for desktop notifications,
///     `package/desktop-notification/core-rust`.
///     It talks to the notification server over D-Bus itself and starts no program.
///     `NotificationError` is an `enum`,
///     TypeScript's union:
///     no service,
///     refused,
///     no answer in time and so on.
/// Why:
///     Its words are the reason the watch reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NotificationError } from '@monochromatic-dev/desktop-notification-core';
/// ```
use monochromatic_desktop_notification::NotificationError;
/// Import the line to the notification server.
/// What:
///     `Poster` is that library's object holding one connection to the session bus,
///     with a time limit on every step,
///     so a silent server holds nobody up for long.
/// Why:
///     It posts the notification and creates its channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { postNotification } from '@monochromatic-dev/desktop-notification-core/ts';
/// ```
use monochromatic_desktop_notification::Poster;
/// Import what a press does to a notification.
/// What:
///     `AfterPress` says whether a notification stays or goes when one of its buttons is pressed.
/// Why:
///     A notification has to say it,
///     though this one has no button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AfterPress = 'stays' | 'goes';
/// ```
use monochromatic_desktop_notification::notice::AfterPress;
/// Import who the program says it is.
/// What:
///     `AppIdentity` is the record of the name,
///     icon and identifiers each desktop system asks a program for.
/// Why:
///     The notification's header shows the name,
///     which tells this watcher from the other programs that notify.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppIdentity = { appName: string; appIcon: string; desktopEntry: string };
/// ```
use monochromatic_desktop_notification::notice::AppIdentity;
/// Import the description of one kind of notification.
/// What:
///     `Channel` is a record of a name,
///     the words System Settings shows,
///     an icon and whether pop-ups start off,
///     as an Android app describes a notification channel.
/// Why:
///     This notice has a channel of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Channel = { name: string; title: string; description: string };
/// ```
use monochromatic_desktop_notification::notice::Channel;
/// Import how long a notification stays.
/// What:
///     `Lifetime` says whether a notification goes by itself or waits until it is taken down.
/// Why:
///     This one goes by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Lifetime = 'untilWithdrawn' | 'goesByItself';
/// ```
use monochromatic_desktop_notification::notice::Lifetime;
/// Import one notification.
/// What:
///     `Notice` is the record of everything one notification says:
///     its texts,
///     urgency,
///     channel,
///     sound,
///     lifetime and buttons.
/// Why:
///     The watcher builds one for each file it puts back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Notice = { title: string; body: string; channel?: Channel };
/// ```
use monochromatic_desktop_notification::notice::Notice;
/// Import whether a notification may make a sound.
/// What:
///     `Sound` is "the desktop decides" or "silent".
/// Why:
///     This one leaves it to the desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sound = 'allowed' | 'silent';
/// ```
use monochromatic_desktop_notification::notice::Sound;
/// Import how much a notification asks for attention.
/// What:
///     `Urgency` is low,
///     normal or critical.
/// Why:
///     This one is normal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Urgency = 'low' | 'normal' | 'critical';
/// ```
use monochromatic_desktop_notification::notice::Urgency;
/// Import a JSON value.
/// What:
///     `serde_json` is the most used Rust library for JSON.
///     `Value` is any JSON value:
///     text,
///     number,
///     list,
///     object and so on.
/// Why:
///     The fields of an output line are JSON values,
///     and the edited path is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: any value `JSON.stringify` takes.
/// ```
use serde_json::Value;
/// Import the handle of a thread.
/// What:
///     `JoinHandle<T>` is what starting a thread gives back:
///     waiting on it yields the `T` the thread returned.
/// Why:
///     The watch asks each posting thread later what became of its notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A `Promise<T>` of work already started.
/// ```
use std::thread::JoinHandle;

/// What:
///  The application name the desktop attributes this watcher's notifications to.
///  `&str` is a borrowed text built into the program (its sibling `String` is owned and can change).
/// Why:
///  A person can tell the file-enforcer watcher from Pi and Claude Code notifications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTIFICATION_APP_NAME = 'file-enforcer';
/// ```
const NOTIFICATION_APP_NAME: &str = "file-enforcer";

/// What:
///  The title every write-protection notification carries.
/// Why:
///  The title is the same one the retired TypeScript watcher used,
/// so a popup is recognizable before it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTIFICATION_TITLE = 'file-enforcer: write protected';
/// ```
const NOTIFICATION_TITLE: &str = "file-enforcer: write protected";

/// What:
///  The channel's name,
/// which is never shown.
/// Why:
///  The desktop files the person's switches for this kind of notification under it,
/// so a change of this text loses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANNEL_NAME = 'monochromatic-generated-file-put-back';
/// ```
const CHANNEL_NAME: &str = "monochromatic-generated-file-put-back";

/// What:
///  The words System Settings lists the channel by.
/// Why:
///  A person finds the switches for this kind of notification by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANNEL_TITLE = 'Generated file put back';
/// ```
const CHANNEL_TITLE: &str = "Generated file put back";

/// What:
///  The sentence that says what the channel is for.
/// Why:
///  A person reads it before they switch the channel off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANNEL_DESCRIPTION = 'A hand edit of a generated file was undone';
/// ```
const CHANNEL_DESCRIPTION: &str = "A hand edit of a generated file was undone";

/// What:
///  `Post` is the type of a function that hands one notification to a desktop.
///  `type` gives a longer type a short name.
///  `fn(&Notice) -> Result<(), NotificationError>` is a plain function:
///  `&Notice` lends it the notification without handing it over,
///  and `Result` is "done" (`()` is the empty value) or the reason it was not.
/// Why:
///  The watcher posts on the session bus and a unit test puts a stand-in here,
/// so no test of this crate reaches a person's desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Post = (notice: Notice) => void; // throws NotificationError
/// ```
type Post = fn(&Notice) -> Result<(), NotificationError>;

/// What:
///  The notification for one generated file that was put back.
///  `path` is a borrowed repo-relative text (TS:
///  `string`).
/// Why:
///  The words are the ones the watcher always sent.
///  Urgency is normal and the notification goes by itself:
/// the file is already put back,
/// so nobody has to act,
/// and a critical notification stays on the screen until somebody closes it
/// (owner,
/// 2026-12-16:
/// "Make file-enforcer notifications not persistent.").
///  It pops up,
/// as it did before it had a channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeFor(path: string): Notice
/// ```
fn notice_for(path: &str) -> Notice {
    // What:     `Notice { .. }` builds the record. `.to_string()` copies a borrowed `&str` into an owned
    //           `String`, which the record needs because it travels to another thread.
    //           `format!` builds a new `String`, with `{path}` filled in like a template literal;
    //           `\"` is a quotation mark inside the text.
    //           `Some(..)` marks a value as present where "nothing" would also be allowed.
    //           `String::new()` is an empty text and `Vec::new()` an empty list.
    //           `Urgency::Normal` picks one member of an `enum`.
    // Why:      One path goes in,
    //           one notification comes out,
    //           so a test can compare all of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   title: NOTIFICATION_TITLE,
    //   body: `"${path}" was modified externally and has been reverted.`,
    //   urgency: 'normal',
    //   channel: { name: CHANNEL_NAME, title: CHANNEL_TITLE, description: CHANNEL_DESCRIPTION, icon: '', startsWithoutPopUp: false },
    //   sound: 'allowed', lifetime: 'goesByItself', buttons: [], afterPress: 'goes',
    // };
    // ```
    return Notice {
        title: NOTIFICATION_TITLE.to_string(),
        body: format!("\"{path}\" was modified externally and has been reverted."),
        urgency: Urgency::Normal,
        channel: Some(Channel {
            name: CHANNEL_NAME.to_string(),
            title: CHANNEL_TITLE.to_string(),
            description: CHANNEL_DESCRIPTION.to_string(),
            icon: String::new(),
            starts_without_pop_up: false,
        }),
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        buttons: Vec::new(),
        after_press: AfterPress::Goes,
    };
}

/// What:
///  Posts one notification on the session bus of the process and waits for the server's answer.
/// Why:
///  A process that ends before the answer loses the notification.
///  The connection,
/// the creation of the channel and the call each end within the limit the library sets for one bus step,
/// so a silent desktop is given up on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function postOnTheSessionBus(notice: Notice): Promise<void> // throws NotificationError
/// ```
fn post_on_the_session_bus(notice: &Notice) -> Result<(), NotificationError> {
    // What:     `AppIdentity { .. }` builds the record; `None` is "nothing" where a value could be.
    // Why:      Linux shows the name. The empty members are for systems and desktop files this program has none of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = { appName: 'file-enforcer', appIcon: '', desktopEntry: '' };
    // ```
    let identity: AppIdentity = AppIdentity {
        windows_toast_body_scheme: None,
        app_name: NOTIFICATION_APP_NAME.to_string(),
        app_icon: String::new(),
        desktop_entry: String::new(),
        bundle_identifier: String::new(),
        windows_app_user_model_id: String::new(),
        icon_file: None,
    };
    // What:     `Poster::session` makes a line to the session bus and `.post` sends the notification over it;
    //           `None` says no function is called for a button. `?` returns at once with the reason
    //           when it failed. The handle `.post` gives on success is dropped, which takes nothing down.
    // Why:      The watcher never changes or withdraws a notification.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await postNotification({ appName: identity.appName, ...notice });
    // ```
    Poster::session(identity).post(notice, None)?;
    // What:     `Ok(())` is the success side of `Result`, holding the empty value.
    // Why:      The server took the notification.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  The stand-in a test build posts through:
/// it takes every notification and shows none.
///  The `_` before `notice` says the value is not used.
/// Why:
///  The watch tests of this crate revert hand edits,
/// and none of them may reach the desktop of the person who runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const postNowhere: Post = () => {};
/// ```
fn post_nowhere(_notice: &Notice) -> Result<(), NotificationError> {
    // Success, with nothing done.
    return Ok(());
}

/// What:
///  The function a watch posts through.
///  `cfg!(test)` is `true` only while the crate is built for its own tests,
/// and `if` is a value here.
/// Why:
///  A watch posts on the session bus,
/// and a test build does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WATCH_POSTS_THROUGH: Post = isTest ? postNowhere : postOnTheSessionBus;
/// ```
const WATCH_POSTS_THROUGH: Post = if cfg!(test) {
    post_nowhere
} else {
    post_on_the_session_bus
};

/// What:
///  The warning that one notification could not be shown.
///  Both texts are borrowed.
/// Why:
///  The watch's server has no terminal and no log of its own,
/// so the reason travels to the client as an output line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notShown(path: string, reason: string): Event
/// ```
fn not_shown(
    path: &str,
    reason: &str,
) -> Event {
    // What:     `format!` builds the sentence with both texts filled in.
    // Why:      The person has to know which file and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `${path} was put back, but the desktop notification saying so was not confirmed: ${reason}`;
    // ```
    let message: String = format!(
        "{path} was put back, but the desktop notification saying so was not confirmed: {reason}"
    );
    // What:     `Event::new` makes the output line from its type, code and message.
    //           `&message` lends the sentence. `mut` lets the next two lines change the event.
    // Why:      A warning, because the file is as it should be and only the message is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const event = new Event('warning', 'notification-not-shown', message);
    // ```
    let mut event = Event::new("warning", "notification-not-shown", &message);
    // What:     `Some(..)` marks the hint as present; `.to_string()` makes an owned copy of the text.
    // Why:      It says where to look, and that a late server may still show it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // event.hint = 'check that a notification server answers ...';
    // ```
    event.hint = Some(
        "check that a notification server answers on the session bus the watch's server was started with; after no answer in time the notification may still have appeared"
            .to_string(),
    );
    // What:     `set_field` adds a member to the line; `Value::String` wraps a text as a JSON value.
    // Why:      A program reading the lines finds the file without reading the sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // event.path = path;
    // ```
    event.set_field("path", Value::String(path.to_string()));
    // Hand the finished line to the caller.
    return event;
}

/// What:
///  One notification that was handed to a thread,
/// with the file it is about.
///  `struct` is a record type.
///  `JoinHandle<Result<(), NotificationError>>` is the handle of a thread that returns "done" or the reason.
/// Why:
///  A failure can only be reported with the path when the two are kept together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pending = { path: string; posting: Promise<void> };
/// ```
struct Pending {
    /// The repo-relative path of the file that was put back.
    path: String,
    /// The thread that posts the notification.
    posting: JoinHandle<Result<(), NotificationError>>,
}

/// What:
///  Waits for one posting thread and reports a failure.
///  `&mut dyn EventSink` borrows anything that is an `EventSink`,
/// with the right to change it.
/// Why:
///  Both ways of collecting notifications end the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function report(pending: Pending, sink: EventSink): Promise<void>
/// ```
fn report(
    pending: Pending,
    sink: &mut dyn EventSink,
) {
    // What:     `.join()` waits for the thread. It answers with a `Result` around what the thread returned,
    //           which is itself a `Result`: `Err(_)` outside means the thread panicked (crashed),
    //           `Ok(Err(error))` means it says why the notification failed. `match` picks by these shapes,
    //           like a `switch`, and `{}` does nothing. `.to_string()` turns the reason into its words,
    //           and `&` lends them.
    // Why:      A notification never fails the watch run; it is reported and the watch goes on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await pending.posting; } catch (error) { sink.emit(notShown(pending.path, String(error))); }
    // ```
    match pending.posting.join() {
        Ok(Ok(())) => {}
        Ok(Err(error)) => sink.emit(not_shown(&pending.path, &error.to_string())),
        Err(_) => sink.emit(not_shown(&pending.path, "the thread posting it stopped")),
    }
}

/// What:
///  The notifications `watch` started and has not yet asked about.
///  `Vec<Pending>` is a growable list (its sibling `[Pending; N]` has a fixed length).
///  `pub` lets the other files of this crate name the type.
/// Why:
///  A desktop that is slow,
/// refusing or absent must not hold the round that puts a file back,
/// yet a notification still on its way when the next round starts or the watch ends is waited for,
/// so it is not cut off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchNotifier { post: Post; pending: Pending[] }
/// ```
pub struct WatchNotifier {
    /// The function that hands a notification to the desktop.
    post: Post,
    /// The notifications not yet asked about.
    pending: Vec<Pending>,
}

/// What:
///  `impl Default for ..` says how to make a `WatchNotifier` when nothing is told.
///  `Default` is a trait of the standard library,
/// TypeScript's interface.
/// Why:
///  A watch starts with no notification on its way and the usual way to post.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// constructor(post: Post = WATCH_POSTS_THROUGH) {}
/// ```
impl Default for WatchNotifier {
    /// A notifier that posts where this build posts.
    fn default() -> WatchNotifier {
        return WatchNotifier::posting_through(WATCH_POSTS_THROUGH);
    }
}

/// What:
///  Starting notifications and collecting what became of them.
///  `impl` holds the methods of a type.
/// Why:
///  `watch` asks for a notification after it reverts a hand edit and keeps watching while the desktop is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchNotifier { notifyEdited(path); reportFinished(sink); finish(sink) }
/// ```
impl WatchNotifier {
    /// What:
    ///  A notifier that posts through the given function.
    /// Why:
    ///  A test names a stand-in here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static postingThrough(post: Post): WatchNotifier
    /// ```
    fn posting_through(post: Post) -> WatchNotifier {
        // `Vec::new()` is an empty list.
        return WatchNotifier {
            post,
            pending: Vec::new(),
        };
    }

    /// What:
    ///  Starts posting one notification in a thread of its own.
    ///  `&mut self` borrows the notifier with the right to change it.
    /// Why:
    ///  The watch thread returns at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notifyEdited(path: string): void { this.pending.push({ path, posting: this.post(noticeFor(path)) }); }
    /// ```
    pub fn notify_edited(
        &mut self,
        path: &str,
    ) {
        // What:     The function and the notification are taken into local names.
        //           `std::thread::spawn` starts a thread; `move || ..` is an arrow function without
        //           arguments that takes ownership of what it uses, and `&notice` lends the notification.
        // Why:      The thread outlives this call, so it cannot borrow from `self` or `path`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const posting = (async () => post(notice))();
        // ```
        let post: Post = self.post;
        let notice: Notice = notice_for(path);
        let posting = std::thread::spawn(move || return post(&notice));
        // What:     `.push` appends to the list; `.to_string()` copies the borrowed path.
        // Why:      The path is needed again when the thread is asked what happened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending.push({ path, posting });
        // ```
        self.pending.push(Pending {
            path: path.to_string(),
            posting,
        });
    }

    /// What:
    ///  Reports the notifications whose posting is over,
    /// without waiting for any other.
    /// Why:
    ///  The watch loop asks on every turn,
    /// so a reason is printed soon after the failure even when no file changes again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportFinished(sink: EventSink): void
    /// ```
    pub fn report_finished(
        &mut self,
        sink: &mut dyn EventSink,
    ) {
        // What:     `let mut` declares a list that changes; `Vec<Pending>` is its type.
        //           `.drain(..)` empties `self.pending` and yields the entries one at a time.
        //           `.is_finished()` answers without waiting.
        // Why:      Finished ones are reported, the others are kept for a later turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const pending of this.pending.splice(0)) pending.done ? report(pending, sink) : still.push(pending);
        // ```
        let mut still_posting: Vec<Pending> = Vec::new();
        for pending in self.pending.drain(..) {
            if pending.posting.is_finished() {
                report(pending, sink);
            } else {
                still_posting.push(pending);
            }
        }
        self.pending = still_posting;
    }

    /// What:
    ///  Waits for every notification still on its way and reports the failures.
    /// Why:
    ///  A watch round calls it before it reads the files,
    /// so at most one round's notifications are ever on their way.
    ///  The wait ends with the library's limit on each bus step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(sink: EventSink): void { for (const pending of this.pending.splice(0)) await report(pending, sink); }
    /// ```
    pub fn finish(
        &mut self,
        sink: &mut dyn EventSink,
    ) {
        // Every entry leaves the list and is waited for.
        for pending in self.pending.drain(..) {
            report(pending, sink);
        }
    }
}

/// What:
///  Waits for every notification still on its way when a `WatchNotifier` is dropped.
///  `Drop` is the standard library's hook that runs when a value goes out of scope.
/// Why:
///  Every return of `watch_connection` drops its notifier,
/// so the watch ends only after the last notification was handed over or given up on.
///  Nobody is left to report a failure to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.asyncDispose](): Promise<void>
/// ```
impl Drop for WatchNotifier {
    /// Wait for every pending notification when the watch ends.
    fn drop(&mut self) {
        // What:     `let _ =` throws a value away on purpose.
        // Why:      The answer has no reader once the watch is over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await pending.posting.catch(() => {});
        // ```
        for pending in self.pending.drain(..) {
            let _ = pending.posting.join();
        }
    }
}

/// Keep behavior controls out of release artifacts.
#[cfg(test)]
#[path = "watch_notification_tests.rs"]
mod tests;
