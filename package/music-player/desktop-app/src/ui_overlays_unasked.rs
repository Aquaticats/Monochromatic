//! A message that came about by itself and no system notification could carry (D148).

/// What:
///     The queue's way in and its repaint,
///     from the parent module (`super`).
/// Why:
///     The message joins the window's messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addMessage, project } from './ui_overlays';
/// ```
use super::{
    add_message,
    project,
};
/// What:
///     The kinds of message and of visible time.
/// Why:
///     This one stacks,
///     and stays longer when it has a button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FeedbackKind, Hold } from './feedback';
/// ```
use music_player::feedback::FeedbackKind;
/// What:
///     How long a message stays,
///     of the window's message model.
/// Why:
///     The one with a button stays longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Hold } from './ui_overlays_model';
/// ```
use crate::ui_overlays_model::Hold;
/// What:
///     The generated window type.
/// Why:
///     The message is drawn in this window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow } from './ui';
/// ```
use crate::AppWindow;

/// What:
///     `show_unasked` shows `text`,
///     with Unlock when `unlock` is true.
///     `&str` is a borrowed text.
/// Why:
///     The notifier calls it for what it could not hand to the system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const showUnasked = (window: AppWindow, text: string, unlock: boolean): void => ...;
/// ```
pub(crate) fn show_unasked(
    window: &AppWindow,
    text: &str,
    unlock: bool,
) {
    // With a button it stays as long as Undo does.
    let (hold, action) = if unlock {
        // `Some` is the present case.
        (Hold::Long, Some("Unlock"))
    } else {
        (Hold::Brief, None)
    };
    add_message(FeedbackKind::Unasked, text, hold, action, None);
    project(window);
}
