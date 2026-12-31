//! What Linux asks for as the system's text size factor,
//! through the desktop's settings portal.
//!
//! This file starts as the red test's stand-in listener:
//! it tells 100% without reading either setting,
//! so the new tests compile and fail on what the listener meets.

/// What:
///     The bus connection the portal is asked on.
/// Why:
///     `listen` takes one so a test can pass its own connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from "zbus";
/// ```
use zbus::Connection;

/// What:
///     The portal's bus name.
/// Why:
///     All settings of the desktop portal live under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PORTAL = "org.freedesktop.portal.Desktop";
/// ```
const PORTAL: &str = "org.freedesktop.portal.Desktop";

/// What:
///     The portal's object path.
/// Why:
///     The Settings interface is served at this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH = "/org/freedesktop/portal/desktop";
/// ```
const PATH: &str = "/org/freedesktop/portal/desktop";

/// What:
///     The settings interface of the portal.
/// Why:
///     `ReadOne` and `SettingChanged` both live on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTINGS = "org.freedesktop.portal.Settings";
/// ```
const SETTINGS: &str = "org.freedesktop.portal.Settings";

/// What:
///     GNOME's text scale namespace.
/// Why:
///     GNOME and other desktops answer the text scale under this namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GNOME_NAMESPACE = "org.gnome.desktop.interface";
/// ```
const GNOME_NAMESPACE: &str = "org.gnome.desktop.interface";

/// What:
///     GNOME's text scale key.
/// Why:
///     It holds the system's text scaling factor as a double.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GNOME_KEY = "text-scaling-factor";
/// ```
const GNOME_KEY: &str = "text-scaling-factor";

/// What:
///     KDE's General font namespace.
/// Why:
///     On KDE the portal answers the General font string under this namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KDE_NAMESPACE = "org.kde.kdeglobals.General";
/// ```
const KDE_NAMESPACE: &str = "org.kde.kdeglobals.General";

/// What:
///     KDE's General font key.
/// Why:
///     Its second field is the General font size in points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KDE_KEY = "font";
/// ```
const KDE_KEY: &str = "font";

/// What:
///     The smallest factor the table accepts.
/// Why:
///     Android's SettingsProvider accepts font scales from 0.25 to 5.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALLEST_FONT_SCALE = 0.25;
/// ```
const SMALLEST_FONT_SCALE: f64 = 0.25;

/// What:
///     The largest factor the table accepts.
/// Why:
///     Android's SettingsProvider accepts font scales from 0.25 to 5.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGEST_FONT_SCALE = 5.0;
/// ```
const LARGEST_FONT_SCALE: f64 = 5.0;

/// What:
///     The listener that follows the portal's settings.
/// Why:
///     The test build uses its connection until this placeholder is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listen(connection: Connection, tell: (factor: number) => void): Promise<void> {
///   tell(1.0);
/// }
/// ```
pub(crate) async fn listen(
    connection: &Connection,
    tell: impl Fn(f32) + 'static,
) -> zbus::Result<()> {
    let _ = connection;
    tell(1.0);
    return Ok(());
}

/// What:
///     Nothing is kept while the setting is followed.
/// Why:
///     The listening thread holds all it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Followed = {};
/// ```
pub(super) struct Followed;

/// What:
///     Follows the setting on a thread of its own and calls `tell` with each answer.
/// Why:
///     The window starts without waiting for the bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function follow(tell: (factor: number) => void): Followed {
///   tell(1.0);
///   return {};
/// }
/// ```
pub(super) fn follow(tell: impl Fn(f32) + Send + 'static) -> Followed {
    tell(1.0);
    return Followed;
}

/// Tests against a portal on a connection of their own.
#[cfg(test)]
#[path = "system_text_scale_from_the_linux_portal_tests.rs"]
mod tests;
