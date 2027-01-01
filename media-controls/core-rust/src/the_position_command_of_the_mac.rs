//! The Mac's "move to this position" command,
//! answered by this crate instead of by `playwire`.
//!
//! `playwire` 2.2.0 turns the number the system hands over into a length of time with `Duration::from_secs_f64`,
//! which panics on a negative number,
//! on one that is not a number
//! and on one too large for the type.
//! The panic starts inside a block that the MediaPlayer framework calls,
//! so nothing of ours can catch it,
//! and the player ends.
//! So the framework's list of answers for this one command is emptied of `playwire`'s
//! and given one that refuses such a number.

/// Imports the pointer that is never empty.
/// What:
///     `NonNull<T>` is a raw pointer that cannot be the null pointer;
///     its siblings are `*const T` and `*mut T`,
/// which can.
/// Why:
///     The framework hands each press to the answer as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an object reference, so there is nothing to import.
/// ```
use std::ptr::NonNull;

/// Imports the maker of an Objective-C block.
/// What:
///     `block2` is the library for Apple's blocks,
/// which are function values with their captured variables.
///     `RcBlock` is one on the heap,
/// freed when its last holder lets go.
/// Why:
///     The framework takes a command's answer as a block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every arrow function is one, so there is nothing to import.
/// ```
use block2::RcBlock;
/// Imports the queue of the program's first thread.
/// What:
///     `dispatch2` is the library for Grand Central Dispatch,
/// Apple's queues of work.
///     `DispatchQueue::main()` is the queue the first thread empties while its event loop runs.
/// Why:
///     `playwire` registers its answers there,
/// so ours has to go there too,
/// after them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: queueMicrotask.
/// ```
use dispatch2::DispatchQueue;
/// Imports the proof of being on the first thread.
/// What:
///     `objc2` is the library that calls Objective-C from Rust.
///     `MainThreadMarker::new()` gives a value only on the program's first thread.
/// Why:
///     On that thread the work is done at once,
/// as `playwire` does,
/// so the two keep their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMainThread } from 'node:worker_threads';
/// ```
use objc2::MainThreadMarker;
/// Imports the root type of every Objective-C object.
/// What:
///     `AnyObject` is "some object",
/// as `unknown` narrowed to objects.
/// Why:
///     The event arrives as a general one and is asked whether it is the position's kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `object`.
/// ```
use objc2::runtime::AnyObject;
/// Imports the event of a move to a position.
/// What:
///     `objc2_media_player` is the library of Rust names for Apple's MediaPlayer framework.
///     This class carries the position asked for.
/// Why:
///     The number is read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the DOM's MediaSessionActionDetails.seekTime.
/// ```
use objc2_media_player::MPChangePlaybackPositionCommandEvent;
/// Imports the list of the system's commands.
/// What:
///     `MPRemoteCommandCenter` holds one command object for each thing a key or panel can ask.
/// Why:
///     The position's command is taken from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: navigator.mediaSession.
/// ```
use objc2_media_player::MPRemoteCommandCenter;
/// Imports the general event of a command.
/// What:
///     `MPRemoteCommandEvent` is the parent class of every command's event.
/// Why:
///     The framework's signature of an answer names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Event.
/// ```
use objc2_media_player::MPRemoteCommandEvent;
/// Imports what an answer tells the system.
/// What:
///     A number that says the command succeeded or failed.
/// Why:
///     A refused position is a failed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Status = 'success' | 'commandFailed';
/// ```
use objc2_media_player::MPRemoteCommandHandlerStatus;

/// Imports the press the rest of the crate understands.
/// What:
///     `playwire`'s "the person pressed something".
/// Why:
///     A good position goes on as the same event `playwire` would have sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSessionAction } from 'lib.dom';
/// ```
use playwire::Event;

/// Imports the reading of the system's number.
/// What:
///     This crate's own function.
/// Why:
///     The rule that refuses a number is tested on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askedPosition } from './what_a_press_asks_for.ts';
/// ```
use crate::what_a_press_asks_for::asked_position;

/// What:
///     `impl Fn(Event) + Send + 'static` is any function taking an event that may move to another thread
///     and borrows nothing that could vanish.
///     `Send` is that permission to move.
/// Why:
///     Call it once `playwire`'s controls are made,
///     from the thread that made them:
///     the registration runs on the first thread,
///     after `playwire`'s own,
///     because both wait in the same queue in the order they were put there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerThePositionCommand(press: (event: Event) => void): void
/// ```
pub(crate) fn answer_the_position_command(press: impl Fn(Event) + Send + 'static) {
    // `is_some` is "there is a value": this is the first thread.
    if MainThreadMarker::new().is_some() {
        register(press);
    } else {
        // `move || ..` is a function that takes `press` with it; `exec_async` queues it and returns at once.
        DispatchQueue::main().exec_async(move || {
            return register(press);
        });
    }
}

/// What:
///     `unsafe { .. }` marks calls whose rules the compiler cannot check;
///     Objective-C calls are such.
///     `&*handler` lends the block inside the `RcBlock`.
/// Why:
///     Removing every answer of the command (`None` names all of them) takes `playwire`'s away;
///     then ours is the only one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(press: (event: Event) => void): void
/// ```
fn register(press: impl Fn(Event) + 'static) {
    // `RcBlock::new` puts the closure on the heap as a block; `|event: ..|` is its argument.
    let handler = RcBlock::new(move |event: NonNull<MPRemoteCommandEvent>| {
        // `as_ref` turns the pointer into a borrow; the framework keeps the event alive during the call.
        let general: &MPRemoteCommandEvent = unsafe { event.as_ref() };
        // `let .. : &AnyObject` widens the class to "some object", which can be asked for its real class.
        let object: &AnyObject = general.as_ref();
        // `downcast_ref` is a checked `instanceof`: nothing, when the object is of another class.
        let Some(position) = object.downcast_ref::<MPChangePlaybackPositionCommandEvent>() else {
            tracing::warn!("a position command came without a position");
            return MPRemoteCommandHandlerStatus::CommandFailed;
        };
        let seconds: f64 = unsafe { position.positionTime() };
        let Some(asked) = asked_position(seconds) else {
            tracing::warn!(
                seconds,
                "the system asked for a position that is none, which is refused"
            );
            return MPRemoteCommandHandlerStatus::CommandFailed;
        };
        press(Event::SeekTo(asked));
        return MPRemoteCommandHandlerStatus::Success;
    });
    let center = unsafe { MPRemoteCommandCenter::sharedCommandCenter() };
    let command = unsafe { center.changePlaybackPositionCommand() };
    unsafe {
        command.removeTarget(None);
        // The command copies the block and keeps it; the returned token is for removing it, which nothing does.
        command.addTargetWithHandler(&handler);
    }
}

/// What:
///     The test file beside this one,
///     compiled only for tests.
/// Why:
///     The registration is tried against the real command,
///     inside the test's own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the_position_command_of_the_mac.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_position_command_of_the_mac_tests.rs"]
mod tests;
