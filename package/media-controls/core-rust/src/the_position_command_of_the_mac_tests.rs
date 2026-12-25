//! The answer of the position command,
//! against the framework's real command inside this process.
//! Nothing is published,
//! so the test claims no Now Playing and takes nobody's media keys.
//! It calls two private selectors,
//! seen on macOS 27.2.1,
//! which the crate itself does not use.

/// What:
///     `super::*` imports the names of the file that declares this one.
/// Why:
///     The function under test is private to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from './the_position_command_of_the_mac.ts';
/// ```
use super::*;
/// Imports the macro that sends an Objective-C message.
/// What:
///     `msg_send!` calls a method by its Objective-C name.
/// Why:
///     The two private methods have no Rust names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Reflect.apply(object[name], object, args);
/// ```
use objc2::msg_send;
/// Imports the owner of one Objective-C object.
/// What:
///     `Retained<T>` holds a counted reference and gives it back when dropped.
/// Why:
///     The made event is owned by the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference.
/// ```
use objc2::rc::Retained;
/// Imports the queue with a sending and a receiving end.
/// What:
///     `mpsc` is the standard library's channel.
/// Why:
///     The presses are collected through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const presses: Event[] = [];
/// ```
use std::sync::mpsc;
/// Imports the type of a length of time.
/// What:
///     `Duration` is the standard library's length of time.
/// Why:
///     The expected position is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// An answer as `playwire` 2.2.0 registers it stands first,
/// and must be gone afterwards.
/// Without the removal it runs too;
/// without the refusal a bad number would reach the app.
#[test]
fn a_position_that_is_none_is_refused_and_no_other_answer_is_left() {
    let center = unsafe { MPRemoteCommandCenter::sharedCommandCenter() };
    let command = unsafe { center.changePlaybackPositionCommand() };
    let (earlier_sender, earlier) = mpsc::channel::<()>();
    let stand_in = RcBlock::new(move |_event: NonNull<MPRemoteCommandEvent>| {
        // `let _ = ..` drops the send's result: the receiver outlives the command's use.
        let _ = earlier_sender.send(());
        return MPRemoteCommandHandlerStatus::Success;
    });
    unsafe {
        command.setEnabled(true);
        command.addTargetWithHandler(&stand_in);
    }
    let (sender, presses) = mpsc::channel::<Event>();
    register(move |event| {
        let _ = sender.send(event);
    });
    let done = RcBlock::new(|| {});
    // `[a, b]` is a fixed array; `for` takes each element.
    for seconds in [-1.0, f64::NAN, f64::INFINITY, 1e300, 5.0] {
        // `&*command` lends the command; `newCommandEventWithPositionTime:` hands over an owned event.
        let event: Retained<AnyObject> =
            unsafe { msg_send![&*command, newCommandEventWithPositionTime: seconds] };
        let () =
            unsafe { msg_send![&*command, invokeCommandWithEvent: &*event, completion: &*done] };
    }
    // `try_iter` takes what is queued now, without waiting; `collect` makes a list of it.
    let heard: Vec<Event> = presses.try_iter().collect();
    assert_eq!(heard, vec![Event::SeekTo(Duration::from_secs(5))]);
    assert_eq!(
        earlier.try_iter().count(),
        0,
        "an earlier answer of the command still runs"
    );
}
