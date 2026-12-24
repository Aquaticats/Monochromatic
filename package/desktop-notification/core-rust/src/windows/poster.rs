//! One app's way to post toasts:
//! post,
//! replace and withdraw,
//! Windows only.

/// Imports the number that gives each toast of this process its own id.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
/// Imports the shared pointer to a toast's record.
use std::sync::Arc;

/// Imports Windows' answer to "may this app notify".
use ::windows::UI::Notifications::NotificationSetting;

/// Imports what the app says of itself and of one notification.
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Notice,
    Permission,
    Urgency,
};
/// Imports the reason a notification could not be had.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the one warning of a poster.
use crate::what_every_system_shares::one_warning::OneWarning;
/// Imports what a press calls.
use crate::what_every_system_shares::press::OnPress;
/// Imports the question whether the app is registered.
use crate::windows::registration::is_registered;
/// Imports the sorting of a Windows error and the two numbers that are acted on.
use crate::windows::toast_errors::{
    NOT_REGISTERED,
    TOO_LARGE,
    explain,
};
/// Imports the record of one toast.
use crate::windows::posted_toast::{
    Heard,
    PostedToast,
    notifier_of,
};
/// Imports the XML of a notice and the reading of a press.
use crate::windows::toast_xml::{
    longest_text,
    notice_xml,
    pressed_key,
};

/// The group of the toasts posted by `Poster`.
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

/// What Windows says of the registered app called `id`:
/// `None` while it has nothing to say,
/// which is so until the app's first toast was shown
/// (seen on Windows Server 2025,
/// build 26100).
fn setting_of(id: &str) -> Result<Option<NotificationSetting>, NotificationError> {
    // `.and_then` goes on only after a success.
    let asked = notifier_of(id).and_then(|notifier| return notifier.Setting());
    return match asked {
        // `Some` is the present case of "a setting or nothing".
        Ok(setting) => Ok(Some(setting)),
        Err(error) if error.code() == NOT_REGISTERED => Ok(None),
        Err(error) => Err(explain(error)),
    };
}

/// Whether the app called `id` can show toasts:
/// `Ok(())`,
/// or the reason it cannot.
/// Asked at each showing,
/// because Windows accepts and drops a toast of an app that is unknown or switched off.
pub fn may_show(id: &str) -> Result<(), NotificationError> {
    if !is_registered(id) {
        // `Err` is the failure case.
        return Err(NotificationError::NoService(
            "the app's AppUserModelID is not registered".to_string(),
        ));
    }
    // `?` returns a failure; `let ... else` returns early when there is no setting yet.
    let Some(setting) = setting_of(id)? else {
        return Ok(());
    };
    // `match` with `x if ...` picks the case by comparing; `_` is every other value.
    let why = match setting {
        value if value == NotificationSetting::Enabled => return Ok(()),
        value if value == NotificationSetting::DisabledForApplication => "switched off for this app",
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

/// A notification that is up,
/// as far as the app knows.
pub struct Shown {
    /// The number the log names it by.
    id: u32,
    /// The toast's record.
    toast: Arc<PostedToast>,
    /// What a press calls;
    /// `None` for a notification without buttons.
    on_press: Option<OnPress>,
}

/// Methods of `Shown`.
impl Shown {
    /// The number the log names it by.
    pub fn id(&self) -> u32 {
        return self.id;
    }
}

/// One app's way to post notifications.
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
        // `default()` is the value that has not warned.
        return Poster {
            identity,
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
        // The process number keeps the tags of two runs apart, so a new run replaces no old toast.
        let tag = format!("{}-{id}", std::process::id());
        let toast = self.show(&tag, notice, on_press.clone())?;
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
        // Before the new showing, so a press of the old one cannot put the old words back over it.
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
        let quietly = notice.urgency == Urgency::Low;
        // `None`: the texts are whole on the first try.
        let mut limit: Option<usize> = None;
        // `loop` runs until a `return`; the limit halves each round, so it ends.
        loop {
            // `.clone()` copies the pointer to the function and the list of keys for the handler.
            let call = on_press.clone();
            let keys: Vec<String> = notice.buttons.iter().map(|button| return button.key.clone()).collect();
            let toast = PostedToast::new(
                id,
                tag.to_string(),
                NOTICES,
                stays,
                notice_xml(notice, on_press.is_some(), limit),
                None,
                move |heard| hear(&heard, &keys, call.as_ref()),
            );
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
    // `let ... else` returns early for everything that is not a press.
    let Heard::Pressed(arguments) = heard else {
        return;
    };
    // A click on the body reports no key, as on Linux, where it calls nothing either.
    let Some(key) = pressed_key(arguments) else {
        tracing::debug!("a toast's body was clicked");
        return;
    };
    // `.iter().any(...)` is TypeScript's `.some(...)`.
    if let Some(call) = on_press
        && keys.iter().any(|known| return known == key)
    {
        tracing::info!("a notification's button was pressed");
        call(key);
    }
}

/// Tests of what is heard.
#[cfg(test)]
#[path = "poster_tests.rs"]
mod tests;
