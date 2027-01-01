//! The requests,
//! event type and interface description of KWin's `org_kde_kwin_fake_input` Wayland protocol.
//!
//! The protocol's interface is not in `wayland-protocols`,
//! so its few messages are described here in wire order.
//! The proxy object that sends them is in `fake_input_wayland_proxy.rs`.

/// A type with no values.
/// What:
///     `Infallible` can never be constructed.
/// Why:
///     The phantom request variant can never be built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Equivalent to `never`.
/// ```
use std::convert::Infallible;
/// A phantom type marker.
/// What:
///     `PhantomData` holds no value but tells the type system about a lifetime.
/// Why:
///     A request enum has a lifetime parameter even when it borrows nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::marker::PhantomData;
/// A C char,
/// the element type of the protocol's C strings.
/// What:
///     `c_char` is C's plain `char`,
/// signed or unsigned by platform.
/// Why:
///     The C interface description points its names and signatures at byte strings of this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a byte in a C string.
/// ```
use std::os::raw::c_char;
/// The null pointer.
/// What:
///     `null()` builds a null raw pointer of the inferred type.
/// Why:
///     The protocol's messages pass no object interfaces,
/// so their type tables hold null pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `null`.
/// ```
use std::ptr::null;
/// The wire type of an argument.
/// What:
///     `ArgumentType` names each kind of wire argument.
/// Why:
///     The interface description lists the signature of each message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::protocol::ArgumentType;
/// The description of one protocol interface.
/// What:
///     `Interface` holds an interface's name,
/// version,
/// requests and events.
/// Why:
///     Binding needs its description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::protocol::Interface;
/// The description of one message.
/// What:
///     `MessageDesc` holds a message's name,
/// signature and version.
/// Why:
///     The requests are listed in their wire order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::protocol::MessageDesc;
/// The C form of one protocol interface.
/// What:
///     `wl_interface` is libwayland's struct that describes an interface by C pointers.
/// Why:
///     The system Wayland backend needs it when it binds the interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::protocol::wl_interface;
/// The C form of one protocol message.
/// What:
///     `wl_message` is libwayland's struct that holds a message's name,
/// signature and interface table.
/// Why:
///     `wl_interface` points its request table at these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::protocol::wl_message;

/// The requests of `org_kde_kwin_fake_input` this crate sends.
/// What:
///     `Request` is one of the fake input protocol's messages.
/// Why:
///     `write_request` turns one into its wire opcode and arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request =
///   | { kind: 'authenticate'; application: string; reason: string }
///   | { kind: 'keyboardKey'; button: number; state: number }
///   | { kind: 'keyboardKeysym'; keysym: number; state: number }
///   | { kind: 'pointerMotionAbsolute'; x: number; y: number }
///   | { kind: 'button'; button: number; state: number }
///   | { kind: 'destroy' };
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum Request<'a> {
    /// Tell KWin who asks for fake input;
    /// KWin 6.8.4 accepts any value.
    Authenticate {
        /// User-visible program name.
        application: String,
        /// Why the program wants fake input.
        reason: String,
    },
    /// Press or release an evdev key code.
    KeyboardKey {
        /// Linux input event code.
        button: u32,
        /// `1` for pressed,
        /// `0` for released.
        state: u32,
    },
    /// Press or release an X11 keysym.
    KeyboardKeysym {
        /// X11 keysym value.
        keysym: u32,
        /// `1` for pressed,
        /// `0` for released.
        state: u32,
    },
    /// Move the pointer to an absolute position in the compositor's logical coordinates.
    PointerMotionAbsolute {
        /// Horizontal position,
        /// in logical pixels from the left edge of the virtual desktop.
        x: f64,
        /// Vertical position,
        /// in logical pixels from the top edge of the virtual desktop.
        y: f64,
    },
    /// Press or release a mouse button by its Linux input event code.
    Button {
        /// Linux input event code,
        /// such as `0x110` for the left button.
        button: u32,
        /// `1` for pressed,
        /// `0` for released.
        state: u32,
    },
    /// Destroy the fake input object.
    Destroy,
    /// Never constructed;
    /// keeps the lifetime parameter of the generated request type.
    #[doc(hidden)]
    __Phantom {
        /// Lifetime marker.
        phantom: PhantomData<&'a ()>,
        /// Uninhabited marker.
        never: Infallible,
    },
}

/// The protocol has no events.
/// What:
///     `Event` is an empty enum because KWin sends no event on this interface.
/// Why:
///     `Proxy` requires an event type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Event = never;
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum Event {}

/// The description of `org_kde_kwin_fake_input` version 6.
/// What:
///     `ORG_KDE_KWIN_FAKE_INPUT_INTERFACE` lists every request in wire order.
/// Why:
///     The backend indexes requests by their position in this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORG_KDE_KWIN_FAKE_INPUT_INTERFACE = { name: 'org_kde_kwin_fake_input', version: 6, requests: [/* ... */] };
/// ```
pub static ORG_KDE_KWIN_FAKE_INPUT_INTERFACE: Interface = Interface {
    name: "org_kde_kwin_fake_input",
    version: 6,
    requests: &[
        // authenticate
        MessageDesc {
            name: "authenticate",
            signature: &[
                ArgumentType::Str(wayland_client::backend::protocol::AllowNull::No),
                ArgumentType::Str(wayland_client::backend::protocol::AllowNull::No),
            ],
            since: 1,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // pointer_motion
        MessageDesc {
            name: "pointer_motion",
            signature: &[ArgumentType::Fixed, ArgumentType::Fixed],
            since: 1,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // button
        MessageDesc {
            name: "button",
            signature: &[ArgumentType::Uint, ArgumentType::Uint],
            since: 1,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // axis
        MessageDesc {
            name: "axis",
            signature: &[ArgumentType::Uint, ArgumentType::Fixed],
            since: 1,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // touch_down
        MessageDesc {
            name: "touch_down",
            signature: &[ArgumentType::Uint, ArgumentType::Fixed, ArgumentType::Fixed],
            since: 2,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // touch_motion
        MessageDesc {
            name: "touch_motion",
            signature: &[ArgumentType::Uint, ArgumentType::Fixed, ArgumentType::Fixed],
            since: 2,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // touch_up
        MessageDesc {
            name: "touch_up",
            signature: &[ArgumentType::Uint],
            since: 2,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // touch_cancel
        MessageDesc {
            name: "touch_cancel",
            signature: &[],
            since: 2,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // touch_frame
        MessageDesc {
            name: "touch_frame",
            signature: &[],
            since: 2,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // pointer_motion_absolute
        MessageDesc {
            name: "pointer_motion_absolute",
            signature: &[ArgumentType::Fixed, ArgumentType::Fixed],
            since: 3,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // keyboard_key
        MessageDesc {
            name: "keyboard_key",
            signature: &[ArgumentType::Uint, ArgumentType::Uint],
            since: 4,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
        // destroy
        MessageDesc {
            name: "destroy",
            signature: &[],
            since: 5,
            is_destructor: true,
            child_interface: None,
            arg_interfaces: &[],
        },
        // keyboard_keysym
        MessageDesc {
            name: "keyboard_keysym",
            signature: &[ArgumentType::Uint, ArgumentType::Uint],
            since: 6,
            is_destructor: false,
            child_interface: None,
            arg_interfaces: &[],
        },
    ],
    events: &[],
    c_ptr: Some(&FAKE_INPUT_C_INTERFACE),
};

/// What:
///     A raw pointer wrapped so a static can hold it across threads.
/// Why:
///     The C interface tables point at other static tables,
///     which are shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: module-level arrays are shared.
/// ```
struct SyncTable<T> {
    /// The table the C interface points at.
    table: T,
}

/// What:
///     `SyncTable` can cross threads by a shared reference.
/// Why:
///     A static table must be `Sync`,
///     and its contents never change after start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: module-level arrays are shared.
/// ```
unsafe impl<T> Sync for SyncTable<T> {}

/// What:
///     The null interface pointers every message of the fake input protocol carries,
///     one for each argument of its longest message.
/// Why:
///     None of the requests creates or names another object interface.
static FAKE_INPUT_ARGUMENT_INTERFACES: SyncTable<[*const wl_interface; 3]> = SyncTable {
    table: [null(); 3],
};

/// What:
///     The C descriptions of the 13 requests of `org_kde_kwin_fake_input`,
///     in wire order.
/// Why:
///     libwayland's system backend reads this table to send a request.
static FAKE_INPUT_REQUESTS: SyncTable<[wl_message; 13]> = SyncTable {
    table: [
        // authenticate(application: string, reason: string)
        wl_message {
            name: b"authenticate\0".as_ptr() as *const c_char,
            signature: b"ss\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // pointer_motion(delta_x: fixed, delta_y: fixed)
        wl_message {
            name: b"pointer_motion\0".as_ptr() as *const c_char,
            signature: b"ff\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // button(button: uint, state: uint)
        wl_message {
            name: b"button\0".as_ptr() as *const c_char,
            signature: b"uu\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // axis(axis: uint, value: fixed)
        wl_message {
            name: b"axis\0".as_ptr() as *const c_char,
            signature: b"uf\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // touch_down(id: uint, x: fixed, y: fixed), since version 2
        wl_message {
            name: b"touch_down\0".as_ptr() as *const c_char,
            signature: b"2uff\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // touch_motion(id: uint, x: fixed, y: fixed), since version 2
        wl_message {
            name: b"touch_motion\0".as_ptr() as *const c_char,
            signature: b"2uff\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // touch_up(id: uint), since version 2
        wl_message {
            name: b"touch_up\0".as_ptr() as *const c_char,
            signature: b"2u\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // touch_cancel(), since version 2
        wl_message {
            name: b"touch_cancel\0".as_ptr() as *const c_char,
            signature: b"2\0".as_ptr() as *const c_char,
            types: null(),
        },
        // touch_frame(), since version 2
        wl_message {
            name: b"touch_frame\0".as_ptr() as *const c_char,
            signature: b"2\0".as_ptr() as *const c_char,
            types: null(),
        },
        // pointer_motion_absolute(x: fixed, y: fixed), since version 3
        wl_message {
            name: b"pointer_motion_absolute\0".as_ptr() as *const c_char,
            signature: b"3ff\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // keyboard_key(button: uint, state: uint), since version 4
        wl_message {
            name: b"keyboard_key\0".as_ptr() as *const c_char,
            signature: b"4uu\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
        // destroy(), since version 5
        wl_message {
            name: b"destroy\0".as_ptr() as *const c_char,
            signature: b"5\0".as_ptr() as *const c_char,
            types: null(),
        },
        // keyboard_keysym(keysym: uint, state: uint), since version 6
        wl_message {
            name: b"keyboard_keysym\0".as_ptr() as *const c_char,
            signature: b"6uu\0".as_ptr() as *const c_char,
            types: FAKE_INPUT_ARGUMENT_INTERFACES.table.as_ptr(),
        },
    ],
};

/// What:
///     The C interface description of `org_kde_kwin_fake_input` version 6.
/// Why:
///     The system Wayland backend checks the C interface's name and needs its table.
static FAKE_INPUT_C_INTERFACE: wl_interface = wl_interface {
    name: b"org_kde_kwin_fake_input\0".as_ptr() as *const c_char,
    version: 6,
    request_count: 13,
    requests: FAKE_INPUT_REQUESTS.table.as_ptr(),
    event_count: 0,
    events: null(),
};
