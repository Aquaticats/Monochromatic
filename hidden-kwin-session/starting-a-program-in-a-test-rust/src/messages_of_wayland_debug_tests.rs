//! The reading of lines,
//! through lines captured from libwayland 1.26.

/// The reading that is tested.
/// What:
///     `super::` is the file that holds these tests.
/// Why:
///     The tests call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { messageOf } from './messages-of-wayland-debug.ts';
/// ```
use super::message_of;
/// The number an argument names.
/// What:
///     The second function of that file.
/// Why:
///     It is tested on captured arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { objectNamedBy } from './messages-of-wayland-debug.ts';
/// ```
use super::object_named_by;

/// What:
///     A request with a text argument,
///     as libwayland 1.26 wrote it for a Slint window.
///     `#[test]` marks a function the test runner calls.
/// Why:
///     The quotes keep the text in one argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a request is read', () => { });
/// ```
#[test]
fn a_captured_request_is_read() {
    // `r#"..."#` is text in which quotes and backslashes stand for themselves.
    let message = message_of(
        r#"[03:38:35.296890]  -> xdg_activation_v1#16.activate("kwin-6", wl_surface#30)"#,
    )
    .expect("the line is a message");
    assert!(message.sent);
    assert_eq!(message.kind, "xdg_activation_v1");
    assert_eq!(message.object, 16);
    assert_eq!(message.name, "activate");
    assert_eq!(message.arguments, [r#""kwin-6""#, "wl_surface#30"]);
    assert_eq!(object_named_by(&message.arguments[1]), Some(30));
}

/// What:
///     An event with a queue's name in front,
///     as libwayland 1.26 wrote it.
/// Why:
///     The queue is no part of the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an event of a named queue is read', () => { });
/// ```
#[test]
fn a_captured_event_of_a_named_queue_is_read() {
    let message = message_of("[03:38:34.547151] {Display Queue} wl_display#1.delete_id(3)")
        .expect("a message");
    assert!(!message.sent);
    assert_eq!(message.kind, "wl_display");
    assert_eq!(message.arguments, ["3"]);
}

/// What:
///     Lines of a program's own are no messages.
/// Why:
///     The server's log holds both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('other lines are not messages', () => { });
/// ```
#[test]
fn a_line_of_the_server_s_own_is_no_message() {
    // The line the picker server writes, built the way `src/picker_server_open_requests.rs` of the picker writes it.
    assert!(message_of("picker server: request 1: window opened").is_none());
    assert!(message_of("").is_none());
}
