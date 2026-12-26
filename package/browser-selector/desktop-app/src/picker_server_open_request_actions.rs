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
/// Why:
///     Each window reports with its own request's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectActions(picker: Picker, number: number): void;
/// ```
pub(super) fn connect_actions(
    picker: &browser_selector::picker_window::Picker,
    number: u64,
) {
    // What:     `on_open_choice(move |index| ...)` stores an arrow function the window calls with the row number
    //           (an `i32`); `move` copies `number` into it. `let Ok(row) = usize::try_from(index) else
    //           { return; };` converts to the type lists are indexed with, or leaves when negative.
    // Why:      The action names the request and the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.onOpenChoice((index) => server.choose(number, index));
    // ```
    picker.on_open_choice(move |index| {
        let Ok(row) = usize::try_from(index) else {
            return;
        };
        super::with_server(|server| server.choose(number, row));
    });
    // Escape.
    picker.on_cancel(move || super::with_server(|server| server.cancel(number)));
    // What:     `.window().on_close_requested(...)` runs when the desktop asks the window to close; its answer
    //           `HideWindow` lets it close.
    // Why:      Closing is cancelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.onCloseRequested(() => { server.cancel(number); return 'hide'; });
    // ```
    picker.window().on_close_requested(move || {
        super::with_server(|server| server.cancel(number));
        return slint::CloseRequestResponse::HideWindow;
    });
}
