//! Refuse a pointer command while no hosted window can receive it.
//!
//! Until a client has committed its first buffer its window has no extent,
//!  so no point of the screen belongs to it and anything sent to the pointer reaches nobody.
//!  Answering `ok` to that reads as a lost click in the app.
//!  The check runs once,
//!  before any step of the command,
//!  so a refused command sends nothing at all,
//!  held modifier keys included.

/// The message shared with the refusal of a wheel beside every window.
/// What:
///      `no_surface_message` builds the text of that refusal.
/// Why:
///       Every pointer verb says the same thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noSurfaceMessage } from "./input_wheel";
/// ```
use crate::input_wheel::no_surface_message;
/// The request and button-action types of the control protocol.
/// What:
///      `Command` is a tagged union of every control request,
///  `ButtonAction` is `Down` or `Up`.
/// Why:
///       The check depends on which verb was asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ButtonAction, Command } from "./protocol";
/// ```
use crate::protocol::{
    ButtonAction,
    Command,
};
/// The live compositor.
/// What:
///      `Compositor` holds the windows,
///  the seat and the held buttons.
/// Why:
///       The check reads all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Compositor } from "./state";
/// ```
use crate::state::Compositor;
/// The question whether any window is mapped.
/// What:
///      `any_window_is_mapped` is true once some window has drawn.
/// Why:
///       Beside a mapped window a pointer command keeps its usual answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyWindowIsMapped } from "./window_list";
/// ```
use crate::window_list::any_window_is_mapped;

/// The verb and point a command sends the pointer to.
///
/// What:
///      `fn destination(state: &Compositor, command: &Command) -> Option<(&'static str, f64, f64)>`.
///  `Option` is "a value or `undefined`";
///  `&'static str` is a text built into the program.
///  `None` for a command that does not use the pointer,
///  and for `button up` of a held button.
/// Why:
///       A held button must stay releasable after its window has gone,
///  or it would stay down forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destination(state: Compositor, command: Command): [string, number, number] | undefined
/// ```
fn destination(
    state: &Compositor,
    command: &Command,
) -> Option<(&'static str, f64, f64)> {
    // What:     `match` picks the branch by the command's variant; `*x` copies the number out of the
    //           borrowed command, and `..` ignores the other fields.
    // Why:      Each verb keeps its point in its own fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (command.kind) { case "click": return ["click", command.x, command.y]; /* ... */ }
    // ```
    match command {
        // `Some(...)` is the "there is a value" side of `Option`.
        Command::Click {
            x,
            y,
            ..
        } => return Some(("click", *x, *y)),
        Command::Move {
            x,
            y,
        } => return Some(("move", *x, *y)),
        Command::Drag {
            from,
            ..
        } => return Some(("drag", from.0, from.1)),
        Command::Wheel {
            x,
            y,
            ..
        } => return Some(("wheel", *x, *y)),
        Command::Scroll {
            x,
            y,
            ..
        } => return Some(("scroll", *x, *y)),
        Command::Button {
            action,
            button,
        } => {
            // What:     `==` compares the variant; `contains` asks the list of held buttons.
            // Why:      Releasing a held button is always allowed.
            if *action == ButtonAction::Up
                && state.held_pointer_buttons.contains(button.evdev_code())
            {
                // `None` is the "no value" side of `Option`.
                return None;
            }
            // What:     `?` returns `None` early when the seat has no pointer.
            // Why:      `button` acts where the pointer is; without a pointer the command says so itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pointer = state.seat.getPointer(); if (!pointer) return undefined;
            // ```
            let location = state.seat.get_pointer()?.current_location();
            return Some(("button", location.x, location.y));
        }
        // `_` is the `default:` branch.
        _ => return None,
    }
}

/// The reason to refuse a command,
///  if there is one.
///
/// What:
///      `pub fn refusal(state: &Compositor, command: &Command) -> Option<String>`.
///  `&` lends the state and the command for reading only;
///  `String` is a text the caller owns.
/// Why:
///       A pointer command with no window to receive it must answer `err`,
///  while a point beside a mapped window stays allowed,
///  because leaving a window is an event a test may want,
///  and a popup that covers the point counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(state: Compositor, command: Command): string | undefined
/// ```
#[must_use]
pub fn refusal(
    state: &Compositor,
    command: &Command,
) -> Option<String> {
    // `?` again: a command that does not use the pointer is never refused.
    let (what, x, y) = destination(state, command)?;
    // What:     `.into()` turns the pair of numbers into a point; `is_some()` asks whether there is a value.
    // Why:      A surface under the point can receive it even with no mapped window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (anyWindowIsMapped(state) || state.surfaceUnder([x, y]) !== undefined) return undefined;
    // ```
    if any_window_is_mapped(state) || state.surface_under((x, y).into()).is_some() {
        return None;
    }
    // `Some(...)` carries the message.
    return Some(no_surface_message(what, x, y));
}
