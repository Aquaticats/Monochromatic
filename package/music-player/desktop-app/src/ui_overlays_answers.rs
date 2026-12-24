//! The answer to what a person just did that must not show twice (D148).

/// What:
///     The message queue's reader and the plain message of the parent module;
///     `super` is the module that declares this one.
/// Why:
///     The answer looks before it shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { overlays, showNotice } from './ui_overlays';
/// ```
use super::{
    overlays,
    show_notice,
};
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
///     `show_notice_unless_shown` shows `text` unless a message with the same text is already there.
///     `&str` is a borrowed text.
/// Why:
///     Choosing a row and starting it are two commands,
///     so one tap on a file that cannot be opened is answered twice and must show once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const showNoticeUnlessShown = (window: AppWindow, text: string): void => ...;
/// ```
pub(crate) fn show_notice_unless_shown(
    window: &AppWindow,
    text: &str,
) {
    // `.borrow()` reads the shared queue; `.visible()` copies the messages out, so the borrow ends here.
    let visible = overlays().borrow().queue.visible();
    for message in &visible {
        if message.text() == text {
            return;
        }
    }
    show_notice(window, text);
}
