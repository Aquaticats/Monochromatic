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
    c_ptr: None,
};
