//! One app's way to post toasts:
//! post,
//! replace and withdraw,
//! Windows only.

/// What:
///     `AtomicU32` is a 32 bit number several threads may change safely.
/// Why:
///     Two posters must not give two toasts one tag.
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
///     The record of a toast is shared with its event handlers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference is shared.
/// ```
use std::sync::Arc;

/// What:
///     `NotificationSetting` is Windows' answer to "may this app notify".
/// Why:
///     It says whether toasts are switched off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Notification.permission
/// ```
use ::windows::UI::Notifications::NotificationSetting;

/// What:
///     `AfterPress` says whether a press leaves the notification up.
/// Why:
///     A toast that stays is shown again after a press.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AfterPress;

/// What:
///     `AppIdentity` is who the app is to each system.
/// Why:
///     It names the app a toast is posted for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `Notice` is one notification's words and settings,
///     the same on every system.
/// Why:
///     What is posted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Notice;

/// What:
///     `Permission` is what a system says about being allowed to notify.
/// Why:
///     `permission` answers with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `Urgency` says how much a notification asks for attention.
/// Why:
///     Low urgency gets no banner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Urgency } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Urgency;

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
///     `OneWarning` remembers that a failure was already warned about.
/// Why:
///     A missing service is warned about once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OneWarning } from '../what_every_system_shares/one_warning';
/// ```
use crate::what_every_system_shares::one_warning::OneWarning;

/// What:
///     `OnPress` is the shared function a button press calls.
/// Why:
///     The buttons call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OnPress } from '../what_every_system_shares/press';
/// ```
use crate::what_every_system_shares::press::OnPress;

/// What:
///     `is_registered` says whether the app's registry key is there.
/// Why:
///     Windows accepts and drops the toast of an unknown app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isRegistered } from './registration';
/// ```
use crate::windows::registration::is_registered;

/// What:
///     `NOT_REGISTERED` is the number Windows answers for an app it has nothing on.
/// Why:
///     Windows answers it before the first toast too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOT_REGISTERED } from './toast_errors';
/// ```
use crate::windows::toast_errors::NOT_REGISTERED;

/// What:
///     `TOO_LARGE` is the number Windows answers for a toast it will not take.
/// Why:
///     Such a toast is cut and posted again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TOO_LARGE } from './toast_errors';
/// ```
use crate::windows::toast_errors::TOO_LARGE;

/// What:
///     `explain` sorts a Windows error into a reason a caller can act on.
/// Why:
///     Other refusals get a reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { explain } from './toast_errors';
/// ```
use crate::windows::toast_errors::explain;

/// What:
///     `Heard` is what Windows reports of a toast.
/// Why:
///     A press is acted on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './posted_toast';
/// ```
use crate::windows::posted_toast::Heard;

/// What:
///     `PostedToast` is the record of one toast.
/// Why:
///     Each post makes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PostedToast } from './posted_toast';
/// ```
use crate::windows::posted_toast::PostedToast;

/// What:
///     `notifier_of` gives the object that shows one app's toasts.
/// Why:
///     The setting is read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { notifierOf } from './posted_toast';
/// ```
use crate::windows::posted_toast::notifier_of;

/// What:
///     `longest_text` counts a notice's longer text.
/// Why:
///     The first cut starts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { longestText } from './toast_xml';
/// ```
use crate::windows::toast_xml::longest_text;

/// What:
///     `notice_xml` writes the XML of one notification.
/// Why:
///     The toast is made of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noticeXml } from './toast_xml';
/// ```
use crate::windows::toast_xml::notice_xml;

/// What:
///     `pressed_key` reads the button's key out of what a press reports.
/// Why:
///     Only a button calls the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pressedKey } from './toast_xml';
/// ```
use crate::windows::toast_xml::pressed_key;

/// What:
///     The group of the toasts posted by `Poster`.
///     `const` is a value fixed when the program is built;
///     its type is written after the colon.
/// Why:
///     Tags are removed by tag and group together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
const NOTICES: &str = "notices";

/// What:
///     `static` is one value for the whole program;
///     `AtomicU32` a number several threads may change.
/// Why:
///     Two posters of one app must not give two toasts one tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextId = 1;
/// ```
static NEXT_ID: AtomicU32 = AtomicU32::new(1);

/// What:
///     What Windows says of the registered app called `id`:
///     `None` while it has nothing to say,
///     which is so until the app's first toast was shown (seen on Windows Server 2025,
///     build 26100).
///     `Result<A, E>` is either a success `Ok(A)` or a failure `Err(E)`;
///     `()` in the place of `A` means "success with nothing to hand back".
/// Why:
///     There may be no setting yet,
///     or no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // returns A or throws E
/// ```
fn setting_of(id: &str) -> Result<Option<NotificationSetting>, NotificationError> {
    // What:
    //     `.and_then(f)` goes on with a second step that can itself fail, only when the first succeeded.
    // Why:
    //     The setting is asked only of a notifier that was had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await first().then(second)
    // ```
    let asked = notifier_of(id).and_then(|notifier| return notifier.Setting());
    // What:
    //     `match` picks one branch by the case or the value; every possibility must have one, and `_` stands for all the others.
    // Why:
    //     Each answer of Windows means something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (value) { ... }
    // ```
    return match asked {
        // `Some` is the present case of "a setting or nothing".
        Ok(setting) => Ok(Some(setting)),
        Err(error) if error.code() == NOT_REGISTERED => Ok(None),
        Err(error) => Err(explain(error)),
    };
}

/// What:
///     Whether the app called `id` can show toasts:
///     `Ok(())`,
///     or the reason it cannot.
///     Asked at each showing,
///     because Windows accepts and drops a toast of an app that is unknown or switched off.
///     `fn name(input: Type) -> Type` declares a function;
///     the type after `->` is what it hands back.
/// Why:
///     Every showing asks this first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function name(input: Type): Type
/// ```
pub fn may_show(id: &str) -> Result<(), NotificationError> {
    if !is_registered(id) {
        // What:
        //     `Err(...)` builds the failure case of `Result`.
        // Why:
        //     An unregistered app has no service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        return Err(NotificationError::NoService(
            "the app's AppUserModelID is not registered".to_string(),
        ));
    }
    // What:
    //     `let Some(x) = value else { return }` names the value, or leaves when there is none.
    // Why:
    //     Without a setting nothing stands against showing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x = value; if (x === undefined) return;
    // ```
    let Some(setting) = setting_of(id)? else {
        return Ok(());
    };
    // `match` with `x if ...` picks the case by comparing; `_` is every other value.
    let why = match setting {
        value if value == NotificationSetting::Enabled => return Ok(()),
        value if value == NotificationSetting::DisabledForApplication => {
            "switched off for this app"
        }
        value if value == NotificationSetting::DisabledForUser => "switched off for this person",
        value if value == NotificationSetting::DisabledByGroupPolicy => "switched off by policy",
        _ => "switched off by the app's manifest or another rule",
    };
    return Err(NotificationError::Refused(why.to_string()));
}

/// What Windows says of the app called `id`,
/// as the permission every system answers with.
/// `NothingToAsk` where Windows has no way to say:
/// an app that is not registered,
/// or one that never showed a toast.
pub fn permission_of(id: &str) -> Permission {
    if !is_registered(id) {
        return Permission::NothingToAsk;
    }
    return match setting_of(id) {
        Ok(Some(setting)) if setting == NotificationSetting::Enabled => Permission::Allowed,
        Ok(Some(_)) => Permission::Refused,
        Ok(None) => Permission::NothingToAsk,
        Err(error) => {
            tracing::debug!(%error, "Windows' notification setting could not be read");
            Permission::NothingToAsk
        }
    };
}

/// What:
///     A notification that is up,
///     as far as the app knows.
///     `struct` is a record type with named fields.
/// Why:
///     A later replacement or withdrawal needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { field: Type };
/// ```
pub struct Shown {
    /// The number the log names it by.
    id: u32,
    /// The toast's record.
    toast: Arc<PostedToast>,
    /// What a press calls;
    /// `None` for a notification without buttons.
    on_press: Option<OnPress>,
}

/// What:
///     Methods of `Shown`.
///     `impl Name { ... }` holds the methods of the type `Name`;
///     `&self` is `this`,
///     lent for reading,
///     and `&mut self` is `this`,
///     lent for changing.
/// Why:
///     The log names a notification by its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Name { method() {} }
/// ```
impl Shown {
    /// The number the log names it by.
    pub fn id(&self) -> u32 {
        return self.id;
    }
}

/// What:
///     One app's way to post notifications.
///     `struct` is a record type with named fields.
/// Why:
///     One per notifier's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { field: Type };
/// ```
pub struct Poster {
    /// The names with which the app introduces itself.
    identity: AppIdentity,
    /// The one warning of this poster.
    warning: OneWarning,
}

/// Methods of `Poster`.
impl Poster {
    /// Build a poster;
    /// nothing is asked of Windows yet.
    pub fn session(identity: AppIdentity) -> Poster {
        // The scheme is written into every toast by `show` and registered by `register_toast_body_scheme`.

        // `default()` is the value that has not warned.
        return Poster {
            identity,
            // What:
            //     `::default()` is the type's starting value.
            // Why:
            //     A new poster has not warned.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // new OneWarning()
            // ```
            warning: OneWarning::default(),
        };
    }

    /// Whether the person lets the app notify them,
    /// from the notifier's setting.
    pub fn permission(&self) -> Permission {
        return permission_of(&self.identity.windows_app_user_model_id);
    }

    /// Windows has no prompt for this,
    /// so nothing is opened and the answer is `permission`'s.
    pub fn ask_permission(&mut self) -> Permission {
        return self.permission();
    }

    /// Whether the one warning was logged.
    pub fn warned(&self) -> bool {
        return self.warning.warned();
    }

    /// Log a failure.
    pub fn failed(
        &mut self,
        what: &'static str,
        error: &NotificationError,
    ) {
        self.warning.failed(what, error);
    }

    /// Put up a new notification.
    ///
    /// # Errors
    /// `NoService` for an app that is not registered,
    /// `Refused` when its notifications are switched off,
    /// else Windows' own refusal.
    pub fn post(
        &mut self,
        notice: &Notice,
        on_press: Option<OnPress>,
    ) -> Result<Shown, NotificationError> {
        // `fetch_add` hands out the number and counts on.
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        // What:
        //     `format!` builds a `String` from a pattern whose `{}` places are filled in; the `!` marks a macro, code written out while the program is built.
        // Why:
        //     The process number keeps the tags of two runs apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `text ${value}`
        // ```
        let tag = format!("{}-{id}", std::process::id());
        // What:
        //     `.clone()` makes a second copy of a value that must also stay where it is.
        // Why:
        //     The `Shown` keeps the function for a replacement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const copy = structuredClone(value);
        // ```
        let toast = self.show(&tag, notice, on_press.clone())?;
        // What:
        //     `Ok(...)` builds the success case of `Result`.
        // Why:
        //     The notification is up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return Ok(Shown {
            id,
            toast,
            on_press,
        });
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
        // The same tag is what makes Windows replace.
        let tag = shown.toast.tag().to_string();
        // What:
        //     `&value` lends the value to the call without giving it away; `&mut value` lends it so it can be changed.
        // Why:
        //     The old toast is told never to come back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in: TS passes objects by reference.
        // ```
        shown.toast.retire();
        shown.toast = self.show(&tag, notice, shown.on_press.clone())?;
        return Ok(());
    }

    /// Take a notification down;
    /// the person may have closed it already.
    ///
    /// # Errors
    /// Windows' refusal.
    pub fn withdraw(
        &mut self,
        shown: &Shown,
    ) -> Result<(), NotificationError> {
        return shown.toast.remove().map_err(explain);
    }

    /// Show `notice` under `tag`.
    /// When Windows says the toast is too large,
    /// both texts are cut to half of what they were and it is asked again:
    /// the limit is learned from the refusal,
    /// not written here.
    fn show(
        &self,
        tag: &str,
        notice: &Notice,
        on_press: Option<OnPress>,
    ) -> Result<Arc<PostedToast>, NotificationError> {
        let id = self.identity.windows_app_user_model_id.as_str();
        may_show(id)?;
        let stays = notice.after_press == AfterPress::Stays;
        // Low urgency waits in the notification center without a banner.
        // `Critical` is posted as `Normal` is, with its banner: Windows' `urgent` scenario is left unused,
        // because it breaks through only as the person's settings for the app allow.
        // `notice.channel` is not read: channels are Linux only.
        let quietly = notice.urgency == Urgency::Low;
        // `None`: the texts are whole on the first try.
        let mut limit: Option<usize> = None;
        // What:
        //     `loop` repeats until something inside leaves it, here a `return`.
        // Why:
        //     The texts are halved until Windows takes the toast, so it ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (;;) {}
        // ```
        loop {
            // `.clone()` copies the pointer to the function and the list of keys for the handler.
            let call = on_press.clone();
            // What:
            //     `.iter()` walks a list without taking it; `.map(..)` and `.collect()` make a new list from the walk.
            // Why:
            //     The handler needs the keys after the notice is gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // list.map(f)
            // ```
            let keys: Vec<String> = notice
                .buttons
                .iter()
                .map(|button| return button.key.clone())
                .collect();
            let toast = PostedToast::new(
                id,
                tag.to_string(),
                NOTICES,
                stays,
                notice_xml(
                    notice,
                    on_press.is_some(),
                    self.identity.windows_toast_body_scheme.as_deref(),
                    limit,
                ),
                None,
                // What:
                //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
                // Why:
                //     Windows calls it later, on a thread of its own.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // (input) => ...
                // ```
                move |heard| hear(&heard, &keys, call.as_ref()),
            );
            // What:
            //     `match` picks one branch by the case or the value; every possibility must have one, and `_` stands for all the others.
            // Why:
            //     A refusal for size is retried, any other ends the post.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (value) { ... }
            // ```
            match toast.show(quietly) {
                Ok(()) => {
                    // Asked again: before the app's first toast Windows had no setting to report.
                    may_show(id)?;
                    return Ok(toast);
                }
                Err(error) => {
                    // `.unwrap_or_else` computes the longest length only when no limit was set yet.
                    let tried = limit.unwrap_or_else(|| return longest_text(notice));
                    if error.code() != TOO_LARGE || tried <= 1 {
                        return Err(explain(error));
                    }
                    tracing::debug!(tried, "a toast was too large; its texts are cut");
                    limit = Some(tried / 2);
                }
            }
        }
    }
}

/// Act on what was heard of a notice:
/// only a press of one of its buttons calls the app.
/// `Option<&OnPress>` is "the function,
/// lent,
/// or nothing".
fn hear(
    heard: &Heard,
    keys: &[String],
    on_press: Option<&OnPress>,
) {
    // What:
    //     `let Some(x) = value else { return }` names the value, or leaves when there is none.
    // Why:
    //     Only a press is acted on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x = value; if (x === undefined) return;
    // ```
    let Heard::Pressed(arguments) = heard else {
        return;
    };
    // A click on the body reports no key: it presses no button. The body opens the toast click scheme,
    // which is a later start of the program, so nothing is told to the running player.
    let Some(key) = pressed_key(arguments) else {
        return;
    };
    // `.iter().any(...)` is TypeScript's `.some(...)`.
    if let Some(call) = on_press
        // What:
        //     `if let Some(x) = value` runs its block only when there is a value, and names it `x`.
        // Why:
        //     A function and a known key are both needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value !== undefined) { const x = value; }
        // ```
        && keys.iter().any(|known| return known == key)
    {
        tracing::info!("a notification's button was pressed");
        call(key);
    }
}

/// What:
///     Tests of what is heard.
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path]` names the file the module is read from.
/// Why:
///     The test calls `hear`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // progress.test.ts beside progress.ts
/// ```
#[cfg(test)]
#[path = "poster_tests.rs"]
mod tests;
