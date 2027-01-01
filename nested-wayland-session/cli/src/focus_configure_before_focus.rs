//! Sending a toplevel's initial configure before its keyboard focus.

/// Send a new toplevel's first configure and then give it keyboard focus.
///
/// What:
///      `pub fn configure_then_focus<C, F>(send_configure: C, give_focus: F)`.
///  Calls `send_configure`,
///  then `give_focus`,
///  so the client receives its configured state before `wl_keyboard.enter`.
///  `C` and `F` are closure types that each run once.
/// Why:
///       GTK 4 drops a focus-in event delivered before the surface's initial configure,
///  which leaves the window active with no focused widget;
///  passing both steps here keeps them in that order and lets a unit test check it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configureThenFocus(sendConfigure: () => void, giveFocus: () => void): void { sendConfigure(); giveFocus(); }
/// ```
pub fn configure_then_focus<C, F>(
    send_configure: C,
    give_focus: F,
) where
    C: FnOnce(),
    F: FnOnce(),
{
    send_configure();
    give_focus();
}
