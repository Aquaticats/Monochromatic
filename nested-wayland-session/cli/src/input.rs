//! Synthetic pointer and keyboard input injected through the compositor's own seat.
//!
//! Because the fixture owns the seat,
//!  injecting input is a direct in-process call into the seat's pointer and keyboard handles:
//!  no `/dev/uinput`,
//!  no global input,
//!  and the events reach only the hosted client.
//!  Coordinates are logical;
//!  keys are evdev codes
//! (translated to the xkb keycode system by adding the 8-offset winit also applies).
//!
//! Every click writes one `info` line naming the surface the hit test found,
//!  the number of windows on screen and the cursor the hosted client last asked for,
//!  then a second one naming the surface the seat kept the pointer focus on.
//!  A click that changes nothing in the client can then be read from this side of the boundary:
//!  no surface under the point,
//!  a point over a client-drawn popup that takes no input,
//!  and a press the seat had a target for are three different stories.
//!  Which side dropped a press is decided with the client's own log,
//! not from these lines alone.

/// What:
///      Grouped `use` of the input state enums,
///  keyboard focus/keycode types,
///  the pointer event structs,
///  and the coordinate/serial utilities.
/// Why:
///       Everything the injection functions reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ButtonState, KeyState, Keycode, MotionEvent, ButtonEvent, ... } from "smithay";
/// ```
use smithay::{
    backend::input::{
        ButtonState,
        KeyState,
    },
    input::{
        keyboard::{
            Keycode,
            KeysymHandle,
            ModifiersState,
        },
        pointer::{
            ButtonEvent,
            MotionEvent,
        },
    },
    reexports::wayland_server::{
        Resource,
        protocol::wl_surface::WlSurface,
    },
    utils::{
        Logical,
        Point,
        SERIAL_COUNTER,
    },
};

/// What:
///      `use crate::{protocol::PointerButton, state::Compositor};`.
/// Why:
///       Injection reads the protocol's button enum and operates on the compositor state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PointerButton } from "./protocol";
/// import { Compositor } from "./state";
/// ```
use crate::{
    protocol::PointerButton,
    state::Compositor,
};

/// Milliseconds since program start,
///  used as the event timestamp.
///
/// What:
///      `fn event_time(state: &Compositor) -> u32`.
///  Read-only borrow;
///  returns a 32-bit millisecond count.
///  `.as_millis()` yields a 128-bit integer,
///  cast to `u32` (Wayland event times are 32-bit and wrap,
///  which clients tolerate).
/// Why:
///       Every synthetic event needs a monotonic-ish timestamp.
fn event_time(state: &Compositor) -> u32 {
    // What:     `state.start_time.elapsed().as_millis() as u32`. Elapsed time, in ms,
    //           narrowed to `u32`. Tail expression.
    // Why:      Provide the event timestamp.
    return state.start_time.elapsed().as_millis() as u32;
}

/// Click a button at a logical point:
///  move the pointer there,
///  press,
///  and release.
///
/// What:
///      `pub fn click(state: &mut Compositor, x: f64, y: f64, button: PointerButton)`.
///  Mutably borrows the state;
///  `x`/`y` are logical coordinates.
/// Why:
///       The `click` control command lands a full press+release at a spot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function click(state, x, y, button) { ... }
/// ```
///
/// @example
/// ```ts
/// click(state, 100, 40, PointerButton.Left);
/// ```
pub fn click(
    state: &mut Compositor,
    x: f64,
    y: f64,
    button: PointerButton,
) {
    // What:     `let pointer = state.seat.get_pointer().unwrap();`. Fetch the pointer
    //           handle. This is a cheap reference-counted clone, NOT a borrow of the seat,
    //           so `state` can still be passed mutably below.
    // Why:      Need the handle to send motion/button events.
    let pointer = state.seat.get_pointer().unwrap();

    // What:     `let location: Point<f64, Logical> = (x, y).into();`. Build a logical
    //           point from the coordinates.
    // Why:      Pointer events use logical coordinates.
    let location: Point<f64, Logical> = (x, y).into();

    // What:     `let under = state.surface_under(location);`. Hit-test which surface is at
    //           that point (`Option<(WlSurface, Point)>`). Borrows `state` read-only only
    //           for this statement.
    // Why:      Motion sets the pointer focus to whatever is under the cursor.
    let under = state.surface_under(location);

    // What:     `let hit = under.as_ref().map(hit_note);`. The protocol id of the hit surface
    //           with its origin.
    // Why:      `WlSurface` prints no useful identity, and the protocol id matches the ids the
    //           hosted client's own `WAYLAND_DEBUG` lines carry.
    let hit = under.as_ref().map(hit_note);

    // What:     `tracing::info!` with the point, the hit, the window count, and the cursor the
    //           hosted client last asked for.
    // Why:      The end-to-end failure file keeps this line beside the app's own log, so a click
    //           that changed nothing says whether the seat had a target at all and whether the app
    //           had already taken the pointer there.
    tracing::info!(
        x,
        y,
        hit = ?hit,
        windows = state.space.elements().count(),
        cursor = %crate::control_session::describe_cursor(&state.cursor_image),
        "sending a click: motion, press and release",
    );

    // What:     `let time = event_time(state);`. Timestamp for all three events.
    // Why:      Consistent timing across the click.
    let time = event_time(state);

    // What:     `pointer.motion(state, under, &MotionEvent { location, serial:
    //           SERIAL_COUNTER.next_serial(), time });`. Move the pointer, setting focus to
    //           `under`. `SERIAL_COUNTER.next_serial()` mints a fresh event serial.
    // Why:      The button events must land on a focused surface.
    pointer.motion(
        state,
        under,
        &MotionEvent {
            location,
            serial: SERIAL_COUNTER.next_serial(),
            time,
        },
    );

    // What:     `pointer.frame(state);`. Marks the end of a pointer event group.
    // Why:      Clients apply pointer events on frame boundaries.
    pointer.frame(state);

    // What:     `let code = button.evdev_code();`. The `BTN_*` code for this button.
    // Why:      `ButtonEvent.button` is the raw evdev code.
    let code = button.evdev_code();

    // What:     `pointer.button(state, &ButtonEvent { button: code, state:
    //           ButtonState::Pressed, serial: ..., time });`. Press the button.
    // Why:      Begin the click.
    pointer.button(
        state,
        &ButtonEvent {
            button: code,
            state: ButtonState::Pressed,
            serial: SERIAL_COUNTER.next_serial(),
            time,
        },
    );

    // What:     `pointer.frame(state);`. End the press group.
    // Why:      Flush the press.
    pointer.frame(state);

    // What:     `pointer.button(state, &ButtonEvent { ..., state: ButtonState::Released,
    //           ... });`. Release the button.
    // Why:      Complete the click.
    pointer.button(
        state,
        &ButtonEvent {
            button: code,
            state: ButtonState::Released,
            serial: SERIAL_COUNTER.next_serial(),
            time,
        },
    );

    // What:     `pointer.frame(state);`. End the release group.
    // Why:      Flush the release.
    pointer.frame(state);

    // What:     `state.held_pointer_buttons.release(code);`. Forget the button in the record
    //           `button down` keeps, because the release above also ends a held press.
    // Why:      The record must match what the seat delivered, or a later `button up` would
    //           answer `ok` for a button the seat no longer holds.
    state.held_pointer_buttons.release(code);

    // What:     `tracing::info!` with the surface the pointer focus was on once the release had
    //           gone out.
    // Why:      A button event reaches a client only through the pointer's focus, so this snapshot
    //           says which surface the seat had at the end of the click: paired with the hit test
    //           above, it separates a click aimed at a window from one aimed at nothing. It is a
    //           snapshot only; a grab or a focus change after an event was sent does not show here.
    tracing::info!(
        focus = ?pointer.current_focus().as_ref().map(protocol_id_of),
        "the click left the seat's pointer focus",
    );
}

/// What:
///      `fn hit_note((surface, point): &(WlSurface, Point<f64, Logical>)) -> (u32, f64, f64)`.
///  The protocol id of a hit surface with the point the hit test returned for it.
/// Why:
///       A click line names its target by protocol id,
///  the only name that matches the hosted client's own `WAYLAND_DEBUG` lines.
fn hit_note((surface, point): &(WlSurface, Point<f64, Logical>)) -> (u32, f64, f64) {
    return (surface.id().protocol_id(), point.x, point.y);
}

/// What:
///      `fn protocol_id_of(surface: &WlSurface) -> u32`.
///  The protocol id of one surface.
/// Why:
///       The pointer focus is logged by id,
///  so a reader can match it against the target the same click named.
fn protocol_id_of(surface: &WlSurface) -> u32 {
    return surface.id().protocol_id();
}

/// Send one keyboard key event (press or release) through the seat's keyboard.
///
/// What:
///      `pub fn send_key(state: &mut Compositor, evdev: u32, key_state: KeyState)`.
/// Why:
///       Both `key` and `type_text` funnel through one place that does the 8-offset,
///  asks the Orca keyboard monitor whether the key is grabbed,
///  and forwards only keys the hosted app may see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendKey(state, evdev, keyState) {
///   const keyboard = state.seat.getKeyboard();
///   const keycode = evdev + 8;
///   const serial = nextSerial();
///   const [captured, modsChanged] = keyboard.inputIntercept(state, keycode, keyState, captureKeyEvent);
///   const event = { ...captured, released: keyState === "released" };
///   if (orcaKeyboardMonitor.interceptKey(state, event)) return;
///   keyboard.inputForward(state, keycode, keyState, serial, time, modsChanged);
/// }
/// ```
pub fn send_key(
    state: &mut Compositor,
    evdev: u32,
    key_state: KeyState,
) {
    // What: Keys sent while a text field is enabled and before fcitx holds its keyboard grab wait
    //       in state and are replayed when the grab request has been handled.
    // Why: An input method session starts fcitx after the program is focused; keys typed in the
    //      first moment with a text field enabled would otherwise reach the program directly instead
    //      of fcitx. With no text field enabled fcitx never grabs the keyboard, so queueing there
    //      would keep keyboard shortcuts from ever reaching the focused window.
    if state.input_method.is_some() && state.ime.enabled && !state.ime.keyboard_grabbed {
        tracing::debug!(
            evdev,
            "queued a key before the input method held the keyboard grab"
        );
        state
            .ime
            .pending_keys
            .push((evdev, matches!(key_state, KeyState::Pressed)));
        return;
    }
    // What:     `let keyboard = state.seat.get_keyboard().unwrap();`. The keyboard handle
    //           (a reference-counted clone, not a borrow of the seat).
    // Why:      Need it to inject the key.
    let keyboard = state.seat.get_keyboard().unwrap();

    // What:     `let time = event_time(state);`. Timestamp before the mutable seat call.
    // Why:      The event needs a time and this borrow must end before the `&mut state`
    //           call below.
    let time = event_time(state);

    // What:     `let keycode: Keycode = (evdev + 8).into();`. Convert the evdev code to the
    //           xkb keycode by adding 8 (the X11 keycode offset winit's backend also
    //           applies) and `into()`-ing it to `Keycode`.
    // Why:      Smithay's keyboard state is keyed by xkb keycodes, not raw evdev codes.
    let keycode: Keycode = (evdev + 8).into();

    // What:     `let serial = SERIAL_COUNTER.next_serial();`. Reserve the event's serial once.
    // Why:      Intercepting and forwarding are the two halves of the same Wayland key event.
    let serial = SERIAL_COUNTER.next_serial();

    // What:     `keyboard.input_intercept(state, keycode, key_state, capture_key_event)`.
    //           Updates xkb and returns the captured event data and whether modifiers changed,
    //           without forwarding to the client yet.
    // Why:      The Orca keyboard monitor must decide between intercepting and forwarding after
    //           seeing the same translated keysym and modifier state a client would see.
    let (mut event, mods_changed) =
        keyboard.input_intercept(state, keycode, key_state, capture_key_event);
    event.released = matches!(key_state, KeyState::Released);

    // What:     `if intercept_key(state, event) { return; }`. Ask the screen reader's keyboard
    //           monitor; a grabbed key must not reach the hosted app.
    // Why:      Orca shortcuts are consumed by Orca, while ordinary keys continue to the client.
    if crate::orca_keyboard_monitor::intercept_key(state, event) {
        return;
    }

    // What:     `keyboard.input_forward(state, keycode, key_state, serial, time, mods_changed)`.
    //           Sends any modifier update and the key event to the focused client.
    // Why:      Keys Orca did not grab reach the hosted app exactly as before.
    keyboard.input_forward(state, keycode, key_state, serial, time, mods_changed);
}

/// Replay input method keys that arrived before fcitx's keyboard grab was ready.
///
/// What:
///      `pub fn flush_pending_ime_keys(state: &mut Compositor)`.
///  Takes the queued keys in arrival order and forwards them through `send_key` now that the
///  grab is installed.
/// Why:
///       A test that types as soon as the window appears must still reach the input method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushPendingImeKeys(state) { const pending = state.ime.pendingKeys.splice(0); for (const [key, pressed] of pending) sendKey(state, key, pressed ? 'pressed' : 'released'); }
/// ```
pub fn flush_pending_ime_keys(state: &mut Compositor) {
    let pending = std::mem::take(&mut state.ime.pending_keys);
    tracing::debug!(
        keys = pending.len(),
        "replaying keys queued before the input method keyboard grab"
    );
    for (evdev, pressed) in pending {
        let key_state = if pressed {
            KeyState::Pressed
        } else {
            KeyState::Released
        };
        send_key(state, evdev, key_state);
    }
}

/// Captures the translated key data a `wl_keyboard` event would carry.
///
/// What:
///      `fn capture_key_event(_state, modifiers, handle) -> KeyEventData`.
///  Reads the effective xkb modifier mask,
///  keysym,
///  Unicode character,
///  and keycode,
///  leaving `released` for the caller that knows the key state.
/// Why:
///       `input_intercept` hands the closure transient keysym and modifier state;
///  copying it into `KeyEventData` lets the monitor outlive that borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function captureKeyEvent(_state, modifiers, handle): KeyEventData {
///   const sym = handle.modifiedSym();
///   return {
///     released: false,
///     state: modifiers.serialized.depressed | modifiers.serialized.latched | modifiers.serialized.locked,
///     keysym: sym.raw,
///     unichar: sym.keyChar?.codePointAt(0) ?? 0,
///     keycode: handle.rawCode,
///   };
/// }
/// ```
fn capture_key_event(
    _state: &mut Compositor,
    modifiers: &ModifiersState,
    handle: KeysymHandle<'_>,
) -> crate::orca_keyboard_monitor::KeyEventData {
    let state_mask =
        modifiers.serialized.depressed | modifiers.serialized.latched | modifiers.serialized.locked;
    let keysym = handle.modified_sym();
    let unichar = keysym.key_char().map(u32::from).unwrap_or(0);
    let keycode = u16::try_from(handle.raw_code().raw()).unwrap_or(u16::MAX);
    return crate::orca_keyboard_monitor::KeyEventData {
        released: false,
        state: state_mask,
        keysym: keysym.raw(),
        unichar,
        keycode,
    };
}
