//! Connecting one picker window's actions to its request.

/// The methods every Slint window has.
/// What:
///     `ComponentHandle` is Slint's trait with `as_weak`,
///     `window`,
///     `show` and `hide`.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BrowserWindow } from 'electron';
/// ```
use slint::ComponentHandle;

/// What:
///     Connects the actions of one window to the events of its request:
///     choosing a row,
///     Escape and the close button.
///     `&Picker` lends the window.
///     `choose` and `cancel` are what the caller does with a row and with a cancelled request;
///     `'static` lets the window keep them,
///     and `Clone` lets two events share `cancel`.
/// Why:
///     The caller knows the request each window belongs to,
///     so this file knows only the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectActions(picker: Picker, choose: (row: number) => void, cancel: () => void): void;
/// ```
pub(super) fn connect_actions(
    picker: &browser_selector::picker_window::Picker,
    choose: impl Fn(usize) + 'static,
    cancel: impl Fn() + Clone + 'static,
) {
    // What:     `on_open_choice(move |index| ...)` stores an arrow function the window calls with the row number
    //           (an `i32`); `move` moves `choose` into it. `let Ok(row) = usize::try_from(index) else
    //           { return; };` converts to the type lists are indexed with, or leaves when negative.
    // Why:      The action names the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.onOpenChoice((index) => choose(index));
    // ```
    picker.on_open_choice(move |index| {
        let Ok(row) = usize::try_from(index) else {
            return;
        };
        choose(row);
    });
    // `.clone()` makes a second value that does the same, because each event keeps its own.
    let cancel_on_close = cancel.clone();
    // Escape.
    picker.on_cancel(cancel);
    // What:     `.window().on_close_requested(...)` runs when the desktop asks the window to close; its answer
    //           `HideWindow` lets it close.
    // Why:      Closing is cancelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.onCloseRequested(() => { cancel(); return 'hide'; });
    // ```
    picker.window().on_close_requested(move || {
        cancel_on_close();
        return slint::CloseRequestResponse::HideWindow;
    });
}
