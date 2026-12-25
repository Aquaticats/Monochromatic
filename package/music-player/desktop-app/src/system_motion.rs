//! Whether the system asks for less motion,
//! so the round button's deck appears and goes without travelling (D162).
//!
//! Slint 1.19 drops animations by itself on Windows alone.
//! On Linux the desktop's settings portal says it,
//! as `org.freedesktop.appearance` `reduced-motion`
//! (`org.freedesktop.portal.Settings`:
//! 1 asks for reduced motion,
//! every other value asks for nothing).
//! On macOS nothing is read yet.
//!
//! The portal is asked once and then listened to on a thread of its own,
//! which sleeps until the setting changes.
//! No portal,
//! or an older one without the key,
//! leaves the motion as it is.

/// The next message of a D-Bus signal stream.
use futures_util::StreamExt;
/// The bus connection,
/// its match rules and its messages.
use zbus::{Connection, MatchRule, MessageStream};
/// A D-Bus value of any type.
use zbus::OwnedVariant;

/// The portal's bus name.
const PORTAL: &str = "org.freedesktop.portal.Desktop";
/// The portal's object.
const PATH: &str = "/org/freedesktop/portal/desktop";
/// The settings interface of the portal.
const SETTINGS: &str = "org.freedesktop.portal.Settings";
/// The namespace of the settings every desktop shares.
const APPEARANCE: &str = "org.freedesktop.appearance";
/// The setting's key.
const KEY: &str = "reduced-motion";

/// Whether a setting's value asks for reduced motion.
fn asks_for_less(value: &OwnedVariant) -> bool {
    return u32::try_from(value).is_ok_and(|set| return set == 1);
}

/// Tells `tell` what the portal behind `connection` asks for,
/// now and at every change,
/// until the connection ends.
///
/// # Errors
///
/// The bus refuses to be listened to or the portal does not answer.
pub(crate) async fn listen(
    connection: &Connection,
    tell: impl Fn(bool),
) -> zbus::Result<()> {
    // Listening begins before the first question, so a change in between is not lost.
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(SETTINGS)
        .member("SettingChanged")
        .path(PATH)
        .build()?;
    let mut changes = MessageStream::for_match_rule(rule, connection, None).await?;
    let reply = connection
        .call_method(Some(PORTAL), PATH, Some(SETTINGS), "ReadOne", &(APPEARANCE, KEY))
        .await?;
    let now: OwnedVariant = reply.body().deserialize()?;
    tell(asks_for_less(&now));
    while let Some(change) = changes.next().await {
        let message = change?;
        let body = message.body();
        let (namespace, key, value): (String, String, OwnedVariant) = body.deserialize()?;
        if namespace == APPEARANCE && key == KEY {
            tell(asks_for_less(&value));
        }
    }
    return Ok(());
}

/// Follows the system's setting on a thread of its own and hands each answer to the window.
pub(crate) fn follow(app: &crate::AppWindow) {
    let weak = slint::ComponentHandle::as_weak(app);
    let started = std::thread::Builder::new()
        .name("system-motion".to_owned())
        .spawn(move || {
            let outcome = zbus::block_on(async move {
                let connection = Connection::session().await?;
                return listen(&connection, |less| {
                    tracing::info!(less, "the system's reduced motion setting");
                    if let Err(error) = weak.upgrade_in_event_loop(move |window| window.set_reduced_motion(less)) {
                        tracing::debug!(%error, "the window is gone, so it is not told about motion");
                    }
                })
                .await;
            });
            if let Err(error) = outcome {
                tracing::info!(%error, "the settings portal does not say whether motion is reduced");
            }
        });
    if let Err(error) = started {
        tracing::warn!(%error, "the thread that follows the motion setting did not start");
    }
}

/// Tests against a portal on a connection of their own.
#[cfg(test)]
#[path = "system_motion_tests.rs"]
mod tests;
