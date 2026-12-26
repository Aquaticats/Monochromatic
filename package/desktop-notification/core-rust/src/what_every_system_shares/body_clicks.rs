//! A click on a notification itself,
//! not on one of its buttons:
//! the one thing an app can hear of it,
//! the same on every system.

/// What:
///     `OnceLock` is a box that is filled at most once,
///     safe to share between threads.
///     `Box<dyn Fn() + Send + Sync>` is "some function without arguments that threads may call".
/// Why:
///     A click arrives on a thread of the crate's,
///     long after the app said what to do with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let hearer: (() => void) | undefined;
/// ```
static HEARER: std::sync::OnceLock<Box<dyn Fn() + Send + Sync + 'static>> =
    std::sync::OnceLock::new();

/// Say what a click on the body of any of this app's notifications calls;
/// a click never presses a button.
/// Call it once,
/// before the first notification:
/// on Linux only a notification posted after this call can be clicked.
/// A later call changes nothing.
///
/// Where the system reports no such click (a Plasma job view,
/// a notification server without actions),
/// nothing is called.
pub fn hear_body_clicks(on_click: impl Fn() + Send + Sync + 'static) {
    // `set` gives the value back as an `Err` when the box was already filled.
    if HEARER.set(Box::new(on_click)).is_err() {
        tracing::debug!("clicks on a notification already have a hearer; this one is dropped");
    }
}

/// Whether an app listens,
/// so that a system which must be told offers the click.
/// `pub(crate)`:
/// seen inside this crate only.
#[cfg(target_os = "linux")]
pub(crate) fn somebody_hears() -> bool {
    return HEARER.get().is_some();
}

/// The person clicked a notification itself.
/// Windows launches the toast click scheme instead,
/// so nothing calls this there.
#[cfg(not(windows))]
pub(crate) fn clicked() {
    // `if let Some(hearer)` runs only when an app listens.
    if let Some(hearer) = HEARER.get() {
        tracing::info!("a notification was clicked");
        hearer();
    }
}
