//! Window binding for the app's own volume slider in Settings (D194).
//!
//! What:
//! loads the kept whole percentage into the screen state,
//! sends every slider step to the engine so the sound follows while it moves,
//! saves the value when the drag ends or a key changes it,
//! and projects the percentage and its text into the window.
//! Why:
//! the whole-percentage rules live in `music_player::app_volume` and the shared gain in `truepeak_core::app_volume`;
//! this module only wires them to the window and the engine.

/// Import the whole-percentage rules and wording.
use music_player::app_volume::{
    clamp_percent,
    volume_text,
};
/// Import the session that stores the setting.
use music_player::session::Session;
/// Import the component handle that reaches the window.
use slint::ComponentHandle;
/// Import the full percentage the state falls back to before loading.
use truepeak_core::app_volume::FULL_APP_VOLUME;

/// Import the window.
use crate::AppWindow;
/// Import the screen state accessors.
use crate::ui_screen::{
    read_screen,
    write_screen,
};

/// What:
/// `SaveAppVolume` is the function that persists the whole app volume percentage.
/// Why:
/// the production function writes the user's session file,
/// so the window tests swap in one that records the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SaveAppVolume = (percent: number) => void;
/// ```
type SaveAppVolume = fn(u8) -> std::io::Result<()>;

/// What:
/// `ApplyAppVolume` is the callable that hands a percentage to the running engine.
/// Why:
/// the window module sends through the engine's handle,
/// and its tests can plug in a recorder without starting an engine.
/// An `Rc` and not a `Box`,
/// so a call works on its own reference and the slot stays filled meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ApplyAppVolume = (percent: number) => void;
/// ```
type ApplyAppVolume = std::rc::Rc<dyn Fn(u8)>;

thread_local! {
    /// What:
    /// the persistence function of the app volume setting on this UI thread.
    /// Why:
    /// only the event-loop thread saves it,
    /// and tests replace it per test thread so a drag never writes the user's file.
    static SAVER: std::cell::Cell<SaveAppVolume> = const { std::cell::Cell::new(Session::save_app_volume_percent) };
    /// What:
    /// the callable that hands a new percentage to the engine,
    /// or `None` before the engine wiring set it.
    /// Why:
    /// the sound follows the slider while it moves,
    /// and window tests can record it without starting an engine.
    static APPLIER: std::cell::RefCell<Option<ApplyAppVolume>> = const { std::cell::RefCell::new(None) };
}

/// What:
/// `replace_saver` makes this thread persist the app volume through `saver`.
/// Why:
/// a test that drags the slider must never write the user's session file.
#[cfg(test)]
pub(crate) fn replace_saver(saver: SaveAppVolume) {
    SAVER.set(saver);
}

/// What:
/// `set_applier` gives this thread the callable that hands a percentage to the engine.
/// Why:
/// production passes the engine's handle through it,
/// and a window test can record what would have been sent.
pub(crate) fn set_applier(applier: impl Fn(u8) + 'static) {
    APPLIER.set(Some(std::rc::Rc::new(applier)));
}

/// What:
/// `load_into_state` reads the saved app volume into the screen state and tells the engine.
/// Why:
/// the percentage must be in the state before the first projection,
/// and the engine needs it before the first sound of this run.
pub(crate) fn load_into_state() {
    // What:     `let percent = Session::load_app_volume_percent();` reads the kept percentage or full volume.
    // Why:      A missing or unreadable value counts as 100%.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const percent = Session.loadAppVolumePercent();
    // ```
    let percent: u8 = Session::load_app_volume_percent();
    tracing::info!(percent, "loaded the app volume setting");
    // What:     Store the loaded percentage in the shared screen state.
    // Why:      The projection and later slider steps read it from there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScreen().appVolumePercent = percent;
    // ```
    write_screen().app_volume_percent = Some(percent);
    // What:     Send the loaded percentage to the engine when its handle exists.
    // Why:      The first sample after a start already has the kept volume.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applier?.(percent);
    // ```
    if let Some(apply) = APPLIER.with_borrow(Option::clone) {
        apply(percent);
    }
}

/// What:
/// `wire_callbacks` registers the Volume slider's live and committed callbacks.
/// Why:
/// split from `load_into_state` so the window tests register the same callbacks without reading the user's session file.
pub(crate) fn wire_callbacks(app: &AppWindow) {
    // What:     Keep a weak window handle for the live slider callback.
    // Why:      Slint callbacks may outlive the window and upgrade to `None` then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changedWeak = app.asWeak();
    // ```
    let changed_weak = app.as_weak();
    app.on_settings_volume_changed(move |percent| {
        if let Some(window) = changed_weak.upgrade() {
            preview_volume(&window, percent);
        }
    });
    let committed_weak = app.as_weak();
    app.on_settings_volume_committed(move |percent| {
        if let Some(window) = committed_weak.upgrade() {
            commit_volume(&window, percent);
        }
    });
}

/// What:
/// `preview_volume` keeps a whole percentage in the state,
/// applies it to the engine and shows it at once.
/// Why:
/// the slider is heard while it moves and the row follows without waiting for a save.
pub(crate) fn preview_volume(
    window: &AppWindow,
    value: i32,
) {
    // What:     Hold the signed slider value between 0% and full.
    // Why:      The engine and the text take a whole unsigned percentage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const percent = clampPercent(value);
    // ```
    let percent: u8 = clamp_percent(value);
    // What:     Store the percentage in the screen state and write it into the window.
    // Why:      The icon, the text and the handle all read the window property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScreen().appVolumePercent = percent; window.appVolumePercent = percent;
    // ```
    write_screen().app_volume_percent = Some(percent);
    window.set_app_volume_percent(i32::from(percent));
    window.set_app_volume_text(volume_text(percent).into());
    // What:     Send the percentage to the engine when its handle exists.
    // Why:      The sound follows while the slider moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (apply) apply(percent);
    // ```
    if let Some(apply) = APPLIER.with_borrow(Option::clone) {
        apply(percent);
    }
    tracing::debug!(percent, "changed the app volume while moving");
}

/// What:
/// `commit_volume` holds the final percentage,
/// shows it and saves it to the session file.
/// Why:
/// the drag's end is where the setting is written to disk,
/// not every step;
/// a failed save is logged and leaves the value in force for this run.
pub(crate) fn commit_volume(
    window: &AppWindow,
    value: i32,
) {
    // What:     Hold the signed value between 0% and full.
    // Why:      The state and the saved field take a whole unsigned percentage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const percent = clampPercent(value);
    // ```
    let percent: u8 = clamp_percent(value);
    // What:     Keep the final percentage in the state and window even if a commit arrives without a preview.
    // Why:      A key change or a test may call the committed callback directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScreen().appVolumePercent = percent; window.appVolumePercent = percent;
    // ```
    write_screen().app_volume_percent = Some(percent);
    window.set_app_volume_percent(i32::from(percent));
    window.set_app_volume_text(volume_text(percent).into());
    tracing::info!(
        percent,
        volume = volume_text(percent),
        "saved the app volume"
    );
    // What:     Save the final percentage through this thread's saver.
    // Why:      The drag has ended and the session keeps the setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!saver(percent)) console.warn("failed to save the app volume setting");
    // ```
    if let Err(error) = SAVER.get()(percent) {
        tracing::warn!(?error, percent, "failed to save the app volume setting");
    }
    // What:     Write one state line the end-to-end run can read.
    // Why:      The change is observable from the log after the save.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitStateLog(window, "app-volume");
    // ```
    crate::ui_state_log::emit(window, "app-volume");
}

/// What:
/// `project_volume` writes the effective app volume percentage into the window.
/// Why:
/// the Settings row and its text read the window property,
/// so one projection keeps them current.
pub(crate) fn project_volume(window: &AppWindow) {
    // What:     Read the stored percentage, or full volume before Settings loaded one.
    // Why:      A fresh window shows 100% rather than 0%.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const percent = readScreen().appVolumePercent ?? FULL_APP_VOLUME;
    // ```
    let percent: u8 = read_screen().app_volume_percent.unwrap_or(FULL_APP_VOLUME);
    window.set_app_volume_percent(i32::from(percent));
    window.set_app_volume_text(volume_text(percent).into());
}
