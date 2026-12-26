//! Window binding for the Memory for track levels setting (D144):
//! the stepper and reset callbacks of the Settings page and the page's projection.
//!
//! What:
//! keeps the chosen whole-MB limit (or Automatic) in the screen state,
//! applies a step or reset through `music_player::memory_limit`,
//! sends the new limit to the peak cache actor without waiting,
//! saves the result to the session file and projects the wording and limits into the window.
//! Why:
//! the rules live in `music_player::memory_limit` and the file format in `session`;
//! this module only maps a press to them and shows the result at once,
//! so the cache takes the limit immediately and a restart restores it.

/// Imports the memory-limit rules and wording.
use music_player::memory_limit::{
    AUTOMATIC,
    MEMORY_LABEL,
    automatic_megabytes,
    clamp_megabytes,
    decrease_description,
    increase_description,
    largest_megabytes,
    next_power_of_two_megabytes,
    previous_power_of_two_megabytes,
    reset_line,
    shown_megabytes,
    step_megabytes,
    supporting_line,
};
/// Imports the session that stores the limit.
use music_player::session::Session;
/// Imports the component handle that reaches the window.
use slint::ComponentHandle;

/// Imports the window.
use crate::AppWindow;
/// Imports the projection and the state accessors of the screen.
use crate::ui_screen::{
    project,
    read_screen,
    write_screen,
};

/// What:
/// `AUTOMATIC` re-export keeps call sites naming the Automatic limit through this module's own wording.
/// Why:
/// the window module and its tests both speak of Automatic as the absent chosen size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUTOMATIC: number | null = null;
/// ```
pub(crate) const AUTOMATIC_LIMIT: Option<usize> = AUTOMATIC;

/// What:
/// `SaveMemoryLimit` is the function that persists the chosen whole-MB limit or Automatic.
/// Why:
/// the production function writes the user's session file,
/// so the window tests swap in one that records or fails the save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SaveMemoryLimit = (chosen: number | null) => void;
/// ```
type SaveMemoryLimit = fn(Option<usize>) -> std::io::Result<()>;

/// What:
/// `ApplyMemoryLimit` is the callable that hands a new limit to the running cache actor.
/// Why:
/// the window module sends through a closure the engine's handle,
/// and its tests can plug in a recorder.
/// An `Rc` and not a `Box`,
/// so a call works on its own reference and the slot stays filled meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ApplyMemoryLimit = (chosen: number | null) => void;
/// ```
type ApplyMemoryLimit = std::rc::Rc<dyn Fn(Option<usize>)>;

thread_local! {
    /// What:
    /// the persistence function of the memory setting on this UI thread.
    /// Why:
    /// only the event-loop thread saves it,
    /// and tests replace it per test thread so a stepper press never writes the user's file.
    static SAVER: std::cell::Cell<SaveMemoryLimit> = const { std::cell::Cell::new(Session::save_memory_limit) };
    /// What:
    /// the callable that sends a new limit to the cache actor,
    /// or `None` before the engine wiring set it.
    /// Why:
    /// the change is one fire-and-forget actor message,
    /// and the window tests can plug in a recorder without starting an engine.
    static APPLIER: std::cell::RefCell<Option<ApplyMemoryLimit>> = const { std::cell::RefCell::new(None) };
}

/// What:
/// `replace_saver` makes this thread persist the memory setting through `saver`.
/// Why:
/// a test that presses a stepper must never write the user's session file.
#[cfg(test)]
pub(crate) fn replace_saver(saver: SaveMemoryLimit) {
    SAVER.set(saver);
}

/// What:
/// `set_applier` gives this thread the callable that hands a new limit to the cache actor.
/// Why:
/// production passes the engine's handle through it,
/// and a window test can record what would be sent.
pub(crate) fn set_applier(applier: impl Fn(Option<usize>) + 'static) {
    APPLIER.set(Some(std::rc::Rc::new(applier)));
}

/// What:
/// `load_into_state` reads the saved memory limit into the screen state.
/// Why:
/// the limit must be in the state before the first projection,
/// so the first frame already shows Automatic or the saved size.
pub(crate) fn load_into_state() {
    // What:     Read the saved or Automatic limit from the session file.
    // Why:      The first frame shows the same limit the cache opens with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = Session.loadMemoryLimit();
    // ```
    let chosen: Option<usize> = Session::load_memory_limit();
    tracing::info!(?chosen, "loaded the memory limit setting");
    // What:     Store the loaded limit in the shared screen state.
    // Why:      The projection reads it from there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.memoryLimitMb = chosen;
    // ```
    write_screen().memory_limit_mb = chosen;
}

/// What:
/// `wire_callbacks` registers the memory setting's step,
/// reset and page callbacks.
/// Why:
/// split from `load_into_state` so the window tests register the same callbacks without reading the user's session file.
pub(crate) fn wire_callbacks(app: &AppWindow) {
    // What:     Keep a weak window handle for the step callback.
    // Why:      Slint callbacks may outlive the window and upgrade to `None` then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepWeak = app.asWeak();
    // ```
    let step_weak = app.as_weak();
    app.on_settings_step_memory(move |step| {
        if let Some(window) = step_weak.upgrade() {
            step_memory(&window, step);
        }
    });
    let reset_weak = app.as_weak();
    app.on_settings_reset_memory(move || {
        if let Some(window) = reset_weak.upgrade() {
            reset_memory(&window);
        }
    });
    page::wire_callbacks(app);
}

/// What:
/// `step_memory` moves the shown size to the next smaller or larger power of two in MB,
/// saves it and shows it.
/// Why:
/// a stepper press picks a chosen size even while Automatic held,
/// because the shown number is then a chosen number,
/// and a press past an end changes nothing and saves nothing.
fn step_memory(
    window: &AppWindow,
    step: i32,
) {
    // What:     Read the current choice, the device's automatic and largest sizes and the shown size.
    // Why:      The buttons step from the number shown, which is the automatic size while Automatic holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = readScreen().memoryLimitMb;
    // ```
    let chosen: Option<usize> = read_screen().memory_limit_mb;
    let automatic: usize = automatic_megabytes();
    let largest: usize = largest_megabytes();
    let shown: usize = shown_megabytes(chosen, automatic);
    // What:     Compute the next power of two in the pressed direction.
    // Why:      Minus and plus go to the next smaller or larger power of two in MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = step < 0 ? previousPowerOfTwoMegabytes(shown) : nextPowerOfTwoMegabytes(shown, largest);
    // ```
    let target: Option<usize> = if step < 0 {
        previous_power_of_two_megabytes(shown)
    } else {
        next_power_of_two_megabytes(shown, largest)
    };
    // What:     Stop quietly when the button has no size left in that direction.
    // Why:      A press at an end changes nothing and saves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (target === null) return;
    // ```
    let Some(step_target) = target else {
        tracing::debug!(
            step,
            shown,
            "the memory limit is at its end; nothing changes"
        );
        return;
    };
    let next: Option<usize> = Some(step_target);
    if next == chosen {
        tracing::debug!(
            step,
            shown,
            "the stepped memory limit is the one already in force; nothing changes"
        );
        return;
    }
    tracing::info!(from = ?chosen, to = ?next, step, "stepped the memory limit");
    apply_limit(window, next);
}

/// What:
/// `reset_memory` puts the limit back to Automatic,
/// saves it and shows it.
/// Why:
/// the Reset to Automatic row restores the default,
/// and at Automatic there is nothing to do and nothing is saved.
pub(crate) fn reset_memory(window: &AppWindow) {
    // What:     Check whether a size was chosen.
    // Why:      The reset is inactive at Automatic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = readScreen().memoryLimitMb;
    // ```
    let chosen: Option<usize> = read_screen().memory_limit_mb;
    if chosen.is_none() {
        tracing::debug!("the memory limit is already Automatic; nothing to reset");
        return;
    }
    tracing::info!(?chosen, "reset the memory limit to Automatic");
    apply_limit(window, AUTOMATIC_LIMIT);
}

/// What:
/// `apply_limit` keeps `chosen` in the state,
/// shows it in the window,
/// tells the cache actor and saves it to the session.
/// Why:
/// every change ends the same way:
/// the limit and the actor hold it before the save is done,
/// a failed save is logged and leaves the limit in force for this run,
/// and the end-to-end run reads the change from the log line.
pub(crate) fn apply_limit(
    window: &AppWindow,
    chosen: Option<usize>,
) {
    // What:     Store the chosen size or Automatic in the screen state.
    // Why:      The projection and later steps read it from there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScreen().memoryLimitMb = chosen;
    // ```
    write_screen().memory_limit_mb = chosen;
    project(window);
    // What:     Send the limit to the peak cache actor when a handle exists.
    // Why:      The library cap and the gain table change at once without waiting for a reply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cache) cache.setMemoryLimit(chosen);
    // ```
    if let Some(apply) = APPLIER.with_borrow(Option::clone) {
        apply(chosen);
    }
    if let Err(error) = SAVER.get()(chosen) {
        tracing::warn!(?error, ?chosen, "failed to save the memory limit setting");
    }
    crate::ui_state_log::emit(window, "memory-limit");
}

/// What:
/// `project_limit` writes the chosen size or Automatic and the derived wording and limits into the window.
/// Why:
/// the Settings row and the Memory page read the window properties,
/// so one projection keeps them all current.
pub(crate) fn project_limit(window: &AppWindow) {
    // What:     Read the choice and compute the sizes every visible part shows.
    // Why:      The row's line, the stepper's number, limits and descriptions all come from one state read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = readScreen().memoryLimitMb;
    // ```
    let chosen: Option<usize> = read_screen().memory_limit_mb;
    let automatic: usize = automatic_megabytes();
    let largest: usize = largest_megabytes();
    let shown: usize = shown_megabytes(chosen, automatic);
    // What:     Narrow the whole MB figures to the Slint integer property type, saturating at its maximum.
    // Why:      Slint properties are 32-bit integers; no realistic device memory exceeds that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const intOf = (n: number) => Math.min(n, 2147483647);
    // ```
    let value: i32 = i32::try_from(shown).unwrap_or(i32::MAX);
    let largest_i32: i32 = i32::try_from(largest).unwrap_or(i32::MAX);
    let step: i32 = i32::try_from(step_megabytes(shown, largest)).unwrap_or(1);
    window.set_memory_label(MEMORY_LABEL.into());
    window.set_memory_summary(supporting_line(chosen, automatic).into());
    window.set_memory_value(value);
    window.set_memory_minimum(1);
    window.set_memory_maximum(largest_i32);
    window.set_memory_step(step);
    window.set_memory_decrease_description(decrease_description(shown).into());
    window.set_memory_increase_description(increase_description(shown, largest).into());
    window.set_memory_can_decrease(previous_power_of_two_megabytes(shown).is_some());
    window.set_memory_can_increase(next_power_of_two_megabytes(shown, largest).is_some());
    window.set_memory_chosen(chosen.is_some());
    window.set_memory_reset_line(reset_line(chosen, automatic).into());
}

/// What:
/// `set_typed_memory` holds a typed whole MB inside one MB to the device's memory and applies it.
/// Why:
/// a typed number is saved the same way and shows at once,
/// and a number that equals the current choice saves nothing.
pub(crate) fn set_typed_memory(
    window: &AppWindow,
    value: i32,
) {
    // What:     Read the current choice and the largest allowed whole MB.
    // Why:      The typed size is clamped to the device range before it is compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = readScreen().memoryLimitMb;
    // ```
    let chosen: Option<usize> = read_screen().memory_limit_mb;
    let largest: usize = largest_megabytes();
    // What:     Turn the Slint integer into a non-negative whole MB count. A negative value becomes one.
    // Why:      `usize` cannot hold a negative number, and one MB is the smallest allowed size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const typed = Math.max(0, value);
    // ```
    let typed: usize = usize::try_from(value).unwrap_or(1);
    let held: usize = clamp_megabytes(typed, largest);
    let next: Option<usize> = Some(held);
    if next == chosen {
        tracing::debug!(
            value,
            mb = held,
            "the typed memory limit is the one already in force; nothing changes"
        );
        return;
    }
    tracing::info!(from = ?chosen, to = ?next, value, "typed a memory limit");
    apply_limit(window, next);
}

/// What:
/// `mod page;` loads the sibling `src/ui_memory_page.rs`,
/// which opens and closes the Memory page and applies typed sizes.
/// Why:
/// the page route and typed input are their own roles,
/// and the stepping and saving stay in this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as page from "./ui_memory_page";
/// ```
#[path = "ui_memory_page.rs"]
mod page;

/// Re-exports the page entry points other modules call at this module's path.
pub(crate) use page::close_memory_page;
