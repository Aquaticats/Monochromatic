//! The following of a window,
//! through lines captured from a Slint window in a hidden KWin 6.8.4 with libwayland 1.26.

/// The following that is tested.
/// What:
///     `super::` is the file that holds these tests.
/// Why:
///     The tests call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newWindowIn } from './window-seen-in-messages.ts';
/// ```
use super::new_window_in;
/// The reading of a line.
/// What:
///     `message_of` of this crate.
/// Why:
///     The captured lines become messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { messageOf } from './messages-of-wayland-debug.ts';
/// ```
use crate::messages_of_wayland_debug::message_of;

/// What:
///     One window's lines,
///     in the order the program wrote them,
///     with the other lines between them left out.
///     `[&str; 18]` is a list of exactly eighteen lent texts.
/// Why:
///     A capture of the producer itself,
///     not a line written by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAPTURED = ['[03:38:36.207881]  -> ...', ...] as const;
/// ```
const CAPTURED: [&str; 18] = [
    "[03:38:36.207881]  -> wl_compositor#3.create_surface(new id wl_surface#39)",
    "[03:38:36.207898]  -> xdg_wm_base#14.get_xdg_surface(new id xdg_surface#40, wl_surface#39)",
    "[03:38:36.207905]  -> xdg_surface#40.get_toplevel(new id xdg_toplevel#41)",
    "[03:38:36.207912]  -> zxdg_decoration_manager_v1#15.get_toplevel_decoration(new id zxdg_toplevel_decoration_v1#42, xdg_toplevel#41)",
    "[03:38:36.207922]  -> zxdg_toplevel_decoration_v1#42.set_mode(2)",
    "[03:38:36.207968]  -> wl_surface#39.commit()",
    "[03:38:36.208419] zxdg_toplevel_decoration_v1#42.configure(2)",
    "[03:38:36.208456] xdg_toplevel#41.configure(0, 0, array[0])",
    "[03:38:36.208463] xdg_surface#40.configure(12)",
    "[03:38:36.208478]  -> xdg_surface#40.ack_configure(12)",
    "[03:38:36.209072]  -> wl_shm_pool#35.create_buffer(new id wl_buffer#46, 0, 400, 335, 1600, 1)",
    "[03:38:36.209091]  -> wl_shm_pool#47.create_buffer(new id wl_buffer#48, 0, 400, 335, 1600, 1)",
    "[03:38:36.209831]  -> wl_surface#39.frame(new id wl_callback#49)",
    "[03:38:36.209910]  -> wl_surface#39.attach(wl_buffer#48, 0, 0)",
    "[03:38:36.209921]  -> wl_surface#39.commit()",
    "[03:38:36.211737] wl_keyboard#20.enter(16, wl_surface#39, array[0])",
    "[03:38:36.211765] wl_callback#49.done(438398299)",
    "[03:38:36.211795] wl_keyboard#27.enter(16, wl_surface#39, array[0])",
];

/// What:
///     The window the lines create,
///     or nothing.
/// Why:
///     Each test reads some of the lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const windowIn = (lines: readonly string[]) => newWindowIn(lines.flatMap((line) => messageOf(line) ?? []));
/// ```
fn window_in(lines: &[&str]) -> Option<super::NewWindow> {
    // `.iter().filter_map(|line| message_of(line)).collect()` reads each line into the list of messages.
    let messages: Vec<_> = lines
        .iter()
        .filter_map(|line| return message_of(line))
        .collect();
    return new_window_in(&messages);
}

/// What:
///     Every fact of the captured window:
///     `#[test]` marks a function the test runner calls.
/// Why:
///     The picker's test judges these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a captured window is followed', () => { });
/// ```
#[test]
fn a_captured_window_is_followed_from_its_surface_to_its_first_frame_and_the_keyboard() {
    // `.expect(text)` takes the window or fails the test with the text.
    let window = window_in(&CAPTURED).expect("the lines create a window");
    // `assert_eq!(a, b)` fails unless both are equal, and shows both.
    assert_eq!(window.surface, 39);
    assert_eq!(window.frame_sizes, [(400, 335)]);
    // `assert!` fails unless the condition holds.
    assert!(window.decorated_by_the_compositor);
    assert!(window.has_had_the_keyboard);
    assert_eq!(window.subsurfaces, 0);
    assert!(window.activated_with.is_empty(), "{window:?}");
    let committed = window
        .first_frame_committed
        .expect("a commit with a picture");
    let shown = window
        .first_frame_shown
        .expect("its frame callback was answered");
    // What:     `UNIX_EPOCH` plus a span is a moment; the stamps are read against a start on the same day's count.
    // Why:      The difference between the two stamps is KWin's part of the frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Date('1970-01-01T03:38:36.000Z');
    // ```
    let start = std::time::UNIX_EPOCH + std::time::Duration::from_secs(3 * 60 * 60 + 38 * 60 + 36);
    let committed_after = committed.since(start).expect("after the start");
    let shown_after = shown.since(start).expect("after the start");
    assert_eq!(committed_after, std::time::Duration::from_micros(209_921));
    assert_eq!(shown_after, std::time::Duration::from_micros(211_765));
}

/// What:
///     Without the answer of the frame callback the window is not shown yet.
/// Why:
///     A test waits for that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('not shown before the callback is answered', () => { });
/// ```
#[test]
fn a_window_whose_frame_callback_is_not_answered_is_not_shown() {
    // `&CAPTURED[..CAPTURED.len() - 2]` lends the list without its last two lines: the callback's answer and the
    // second keyboard line.
    let window = window_in(&CAPTURED[..CAPTURED.len() - 2]).expect("the lines create a window");
    assert!(window.first_frame_committed.is_some());
    assert!(window.first_frame_shown.is_none());
}

/// What:
///     Lines before the window object is made create no window.
/// Why:
///     A test asks again until there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no window yet', () => { });
/// ```
#[test]
fn lines_without_a_window_object_create_no_window() {
    assert!(window_in(&CAPTURED[..2]).is_none());
}
