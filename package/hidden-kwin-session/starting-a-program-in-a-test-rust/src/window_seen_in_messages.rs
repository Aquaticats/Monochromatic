//! One new window of a program,
//! followed through the messages the program and the compositor exchanged:
//! when the compositor took its first frame,
//! how large the frames were,
//! who draws the title bar,
//! what permission to take the focus it used and whether it got the keyboard.

/// One message of the protocol.
/// What:
///     `Message` is this crate's record of one line of `WAYLAND_DEBUG`;
///     `crate::` starts a path at this crate's own top.
/// Why:
///     A window is what these messages say about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Message } from './messages-of-wayland-debug.ts';
/// ```
use crate::messages_of_wayland_debug::Message;
/// When a line was written.
/// What:
///     `Moment` is the line's time stamp.
/// Why:
///     The first frame's two moments are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Moment } from './messages-of-wayland-debug.ts';
/// ```
use crate::messages_of_wayland_debug::Moment;
/// The number of an object an argument names.
/// What:
///     `object_named_by` reads `wl_surface#3` as 3.
/// Why:
///     Messages point at each other's objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { objectNamedBy } from './messages-of-wayland-debug.ts';
/// ```
use crate::messages_of_wayland_debug::object_named_by;
/// A table from numbers to values.
/// What:
///     `HashMap` is the standard library's table of keys and values,
///     the sibling of `BTreeMap`,
///     which keeps its keys in order.
/// Why:
///     A buffer's size is looked up by the buffer's number,
///     and no order is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Map`.
/// ```
use std::collections::HashMap;

/// What:
///     The mode number with which a compositor says it draws the title bar itself,
///     from the protocol `xdg-decoration-unstable-v1`
///     (enum `zxdg_toplevel_decoration_v1.mode`,
///     `server_side`).
/// Why:
///     A program that draws its own starts helper programs for fonts and colours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECORATED_BY_THE_COMPOSITOR = '2';
/// ```
const DECORATED_BY_THE_COMPOSITOR: &str = "2";

/// What:
///     The number of the object the argument at place `at` names,
///     or nothing when there is no such argument or it names none.
///     `usize` is the unsigned number for places in lists,
///     the sibling of `u32`;
///     `?` leaves with nothing.
/// Why:
///     Several messages name an object in one of their arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectAt = (message: Message, at: number) => objectNamedBy(message.arguments[at]);
/// ```
fn object_at(
    message: &Message,
    at: usize,
) -> Option<u32> {
    return object_named_by(message.arguments.get(at)?);
}

/// The number the argument at place `at` writes,
/// or nothing when there is no such argument or it is no number.
fn number_at(
    message: &Message,
    at: usize,
) -> Option<u32> {
    // `.parse::<u32>().ok()` reads an unsigned 32 bit number, or answers nothing.
    return message.arguments.get(at)?.parse::<u32>().ok();
}

/// What:
///     What the messages say about one window.
///     `#[derive(Clone, Debug, Default)]` has the compiler write copying,
///     printing and a record with everything empty.
/// Why:
///     A test judges a window by these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NewWindow = { surface: number; firstFrameShown?: Moment; frameSizes: [number, number][]; /* ... */ };
/// ```
#[derive(Clone, Debug, Default)]
pub struct NewWindow {
    /// The number of the window's surface.
    pub surface: u32,
    /// When the program sent the first commit that had a picture,
    /// or nothing when it sent none yet.
    pub first_frame_committed: Option<Moment>,
    /// When the compositor answered the frame callback of that commit:
    /// it has taken the picture into its output.
    pub first_frame_shown: Option<Moment>,
    /// The width and height of every picture committed to the window,
    /// in order.
    pub frame_sizes: Vec<(u32, u32)>,
    /// Whether the compositor said it draws the title bar.
    pub decorated_by_the_compositor: bool,
    /// The parts of the window that the program draws beside its own surface;
    /// a title bar the program draws itself is made of them.
    pub subsurfaces: usize,
    /// The permissions to take the focus the program used for this window.
    pub activated_with: Vec<String>,
    /// Whether the compositor gave the window the keyboard.
    pub has_had_the_keyboard: bool,
}

/// What:
///     The number of the surface of the first window the messages create,
///     with the number of its window object,
///     or nothing while there is none.
///     `(u32, u32)` is a pair of numbers,
///     a tuple.
///     `&[Message]` lends a list to read.
/// Why:
///     A window starts as a surface which is then made a top-level window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstWindowIn(messages: readonly Message[]): [surface: number, toplevel: number] | undefined;
/// ```
fn first_window_in(messages: &[Message]) -> Option<(u32, u32)> {
    // What:     `HashMap::new()` is an empty table. `for message in messages` walks the lent list.
    // Why:      The window object is made from an `xdg_surface`, which was made from the surface.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const surfaceOf = new Map<number, number>(); for (const message of messages) { ... }
    // ```
    let mut surface_of = HashMap::new();
    for message in messages {
        // What:     `message.name == "x"` compares owned text with a literal. `message.arguments.first()?` is
        //           the first argument or leaves the function; `?` does that for every missing part.
        // Why:      `get_xdg_surface(new id xdg_surface#31, wl_surface#30)` pairs the two numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (message.name === 'get_xdg_surface') surfaceOf.set(named(args[0]), named(args[1]));
        // ```
        if message.name == "get_xdg_surface" {
            let shell = object_named_by(message.arguments.first()?)?;
            let surface = object_named_by(message.arguments.get(1)?)?;
            surface_of.insert(shell, surface);
        }
        if message.name == "get_toplevel" && message.kind == "xdg_surface" {
            let window = object_named_by(message.arguments.first()?)?;
            // What:     `surface_of.get(&message.object)` lends the key and answers the value or nothing;
            //           `?` leaves when there is none. `*` copies the number out of the table.
            // Why:      That is the window's surface.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [surfaceOf.get(message.object)!, window];
            // ```
            return Some((*surface_of.get(&message.object)?, window));
        }
    }
    return None;
}

/// What:
///     The first window the messages create,
///     with what they say about it,
///     or nothing while there is none.
/// Why:
///     A test looks at the messages since it started a program:
///     the first window among them is that start's window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newWindowIn(messages: readonly Message[]): NewWindow | undefined;
/// ```
pub fn new_window_in(messages: &[Message]) -> Option<NewWindow> {
    let (surface, toplevel) = first_window_in(messages)?;
    // What:     `NewWindow { surface, ..NewWindow::default() }` is a record with this surface and everything else
    //           empty, as `{ ...empty, surface }` in TS.
    // Why:      The walk fills it in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window: NewWindow = { ...emptyWindow(), surface };
    // ```
    let mut window = NewWindow {
        surface,
        ..NewWindow::default()
    };
    // What:     `size_of_buffer` maps a buffer's number to its width and height. `attached` is the buffer waiting
    //           for a commit. `asked` holds the frame callbacks asked for before the first picture was committed,
    //           `waiting` those of that commit. `decoration` is the object that talks about the title bar.
    // Why:      A commit applies what was said before it, so the walk keeps what is pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sizeOfBuffer = new Map(); let attached; const asked = []; let waiting = []; let decoration;
    // ```
    let mut size_of_buffer: HashMap<u32, (u32, u32)> = HashMap::new();
    let mut attached: Option<u32> = None;
    let mut asked: Vec<u32> = Vec::new();
    let mut waiting: Vec<u32> = Vec::new();
    let mut decoration: Option<u32> = None;
    for message in messages {
        let on_the_window = message.kind == "wl_surface" && message.object == surface;
        // `create_buffer(new id wl_buffer#B, offset, width, height, stride, format)`.
        if message.kind == "wl_shm_pool" && message.name == "create_buffer" {
            // What:     `if let (Some(a), ...) = (...)` runs only when all three are there.
            // Why:      The size of each picture is compared later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sizeOfBuffer.set(objectAt(message, 0), [numberAt(message, 2), numberAt(message, 3)]);
            // ```
            if let (Some(buffer), Some(width), Some(height)) = (
                object_at(message, 0),
                number_at(message, 2),
                number_at(message, 3),
            ) {
                size_of_buffer.insert(buffer, (width, height));
            }
        } else if on_the_window && message.name == "frame" {
            // `.extend` appends the value when there is one and nothing otherwise.
            asked.extend(object_at(message, 0));
        } else if on_the_window && message.name == "attach" {
            // `attach(nil, 0, 0)` names no object and takes the picture away.
            attached = object_at(message, 0);
        } else if on_the_window && message.name == "commit" {
            // What:     `attached.take()` hands out the waiting buffer and leaves none.
            // Why:      A commit without a new buffer draws no new picture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const buffer = attached; attached = undefined;
            // ```
            if let Some(buffer) = attached.take() {
                window
                    .frame_sizes
                    .extend(size_of_buffer.get(&buffer).copied());
                if window.first_frame_committed.is_none() {
                    window.first_frame_committed = Some(message.moment);
                    // `std::mem::take` hands out the list and leaves an empty one.
                    waiting = std::mem::take(&mut asked);
                }
            }
        } else if message.kind == "wl_callback"
            && message.name == "done"
            && window.first_frame_shown.is_none()
            && waiting.contains(&message.object)
        {
            window.first_frame_shown = Some(message.moment);
        } else if message.name == "get_toplevel_decoration"
            && object_at(message, 1) == Some(toplevel)
        {
            decoration = object_at(message, 0);
        } else if message.kind == "zxdg_toplevel_decoration_v1"
            && message.name == "configure"
            && decoration == Some(message.object)
        {
            // `.first().map(String::as_str)` is the first argument as lent text, or nothing.
            window.decorated_by_the_compositor =
                message.arguments.first().map(String::as_str) == Some(DECORATED_BY_THE_COMPOSITOR);
        } else if message.name == "get_subsurface" && object_at(message, 2) == Some(surface) {
            window.subsurfaces += 1;
        } else if message.name == "activate"
            && message.kind == "xdg_activation_v1"
            && object_at(message, 1) == Some(surface)
        {
            // What:     `activate("kwin-3", wl_surface#30)`: `.trim_matches('"')` takes the quotes off.
            // Why:      The test compares with the permission it asked the compositor for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // window.activatedWith.push(args[0].replace(/^"|"$/g, ''));
            // ```
            if let Some(token) = message.arguments.first() {
                window
                    .activated_with
                    .push(token.trim_matches('"').to_owned());
            }
        } else if message.kind == "wl_keyboard"
            && message.name == "enter"
            && object_at(message, 1) == Some(surface)
        {
            window.has_had_the_keyboard = true;
        }
    }
    return Some(window);
}

/// The tests of the following of a window,
/// in the file beside this one.
#[cfg(test)]
#[path = "window_seen_in_messages_tests.rs"]
mod window_seen_in_messages_tests;
