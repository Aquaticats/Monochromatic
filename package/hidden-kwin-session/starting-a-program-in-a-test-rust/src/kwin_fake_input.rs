//! Keys sent into a hidden KWin through the `org_kde_kwin_fake_input` Wayland protocol.
//!
//! KWin's fake input backend gives a way to a test without a screen or a user's permission
//! (`FakeInputBackendPrivate::org_kde_kwin_fake_input_authenticate` in
//! `src/backends/fakeinput/fakeinputbackend.cpp` of KWin 6.8.4).
//! The protocol's interface is not in `wayland-protocols`,
//! so its few messages are described here.

/// Borrow a value reference.
/// What:
///     `Borrow` lets a key be looked up by a borrowed form.
/// Why:
///     The generated proxies borrow their object id as a map key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::borrow::Borrow;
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
/// Hash a value.
/// What:
///     `Hash` lets a proxy be a map key.
/// Why:
///     The generated proxies hash their object id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
/// Format values for debugging.
/// What:
///     `Debug` lets a proxy be printed.
/// Why:
///     The `Proxy` trait requires it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
/// Clone a value.
/// What:
///     `Clone` copies a proxy handle.
/// Why:
///     The `Proxy` trait requires it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
/// Compare two values for equality.
/// What:
///     `PartialEq` and `Eq` let proxies be compared.
/// Why:
///     The `Proxy` trait requires them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `===`.
/// ```
/// Equality of all values.
/// What:
///     `Eq` marks equality as reflexive.
/// Why:
///     The `Proxy` trait requires it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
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
/// An owned file descriptor.
/// What:
///     `OwnedFd` closes the descriptor when dropped.
/// Why:
///     `parse_event` takes an `OwnedFd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::os::unix::io::OwnedFd;
/// A shared reference to object data.
/// What:
///     `Arc` shares ownership across threads.
/// Why:
///     The connection keeps a share of the data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: object references are shared.
/// ```
use std::sync::Arc;
/// A Wayland connection to a compositor.
/// What:
///     `Connection` wraps a Unix socket to the compositor.
/// Why:
///     Keys go over such a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use wayland_client::Connection;
/// What an event handler provides.
/// What:
///     `Dispatch` is the trait that names what happens to events of one interface.
/// Why:
///     The registry and fake input objects need handlers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: an event listener interface.
/// ```
use wayland_client::Dispatch;
/// An error from parsing or writing a protocol message.
/// What:
///     `DispatchError` is the error a handler returns on a malformed event.
/// Why:
///     `parse_event` must name a type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an `Error`.
/// ```
use wayland_client::DispatchError;
/// What a Wayland proxy is.
/// What:
///     `Proxy` is the trait every generated object implements.
/// Why:
///     The fake input object is described by hand because its XML is not in the catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: a typed remote object interface.
/// ```
use wayland_client::Proxy;
/// A queue of events and the objects on it.
/// What:
///     `QueueHandle` names the queue a new object's events go to.
/// Why:
///     Binding the fake input global creates an object on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::QueueHandle;
/// An invalid object identifier.
/// What:
///     `InvalidId` is the error of a request on an object that is gone.
/// Why:
///     The `Proxy` methods return it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: an error thrown on a closed socket.
/// ```
use wayland_client::backend::InvalidId;
/// Receiver of an object's events.
/// What:
///     `ObjectData` is the user data attached to a proxy.
/// Why:
///     `Proxy` methods carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::ObjectData;
/// An identifier of a Wayland object.
/// What:
///     `ObjectId` is the number and interface of a protocol object.
/// Why:
///     `Proxy` methods take and answer one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::ObjectId;
/// A weak reference to the connection's backend.
/// What:
///     `WeakBackend` lets an object reach its connection without keeping it alive.
/// Why:
///     The `Proxy` trait keeps one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::WeakBackend;
/// What an argument of a request is.
/// What:
///     `Argument` is an int,
/// uint,
/// string,
/// object or new id on the wire.
/// Why:
///     The fake input requests carry strings,
/// uints and fixed numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: an array of primitive values.
/// ```
use wayland_client::backend::protocol::Argument;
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
/// One Wayland message on the wire.
/// What:
///     `Message` is the sender,
/// opcode and arguments of one request.
/// Why:
///     `write_request` builds one for the backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::backend::protocol::Message;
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
/// Check whether two descriptions are the same interface.
/// What:
///     `same_interface` compares by name.
/// Why:
///     `from_id` checks the id's interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `a === b`.
/// ```
use wayland_client::backend::protocol::same_interface;
/// Build a small list on the stack for up to four arguments.
/// What:
///     `smallvec` stores short vectors inline.
/// Why:
///     The backend's `Message` uses it for arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a normal array is always on the heap.
/// ```
use wayland_client::backend::smallvec;
/// An ignore handler for an interface with no events of interest.
/// What:
///     `delegate_noop!` writes an event handler that does nothing.
/// Why:
///     The fake input interface has no events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an event without a listener is ignored.
/// ```
use wayland_client::delegate_noop;
/// What the registry says it holds.
/// What:
///     `GlobalListContents` is the list of the compositor's services that `wayland-client` keeps.
/// Why:
///     The registry's handler names this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::globals::GlobalListContents;
/// Connect and list the compositor's services in one step.
/// What:
///     `registry_queue_init` answers the list and a queue of events.
/// Why:
///     The fake input service is found in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::globals::registry_queue_init;
/// The registry's object.
/// What:
///     `WlRegistry` is the protocol's list of services.
/// Why:
///     Its handler is declared for this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::protocol::wl_registry::WlRegistry;
/// One Wayland object that sends requests.
/// What:
///     `FakeInput` is KWin's `org_kde_kwin_fake_input` interface.
/// Why:
///     The test asks it to authenticate and then sends key events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a typed Wayland object.
/// ```
#[derive(Clone, Debug)]
pub struct FakeInput {
    /// The wire identifier of this object.
    id: ObjectId,
    /// The version both sides agreed on.
    version: u32,
    /// The user data attached to the proxy.
    data: Option<Arc<dyn ObjectData>>,
    /// The connection that owns this object.
    backend: WeakBackend,
}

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

/// What:
///     `impl PartialEq for FakeInput` compares two proxies by object id.
/// Why:
///     Proxies of one object are equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
impl PartialEq for FakeInput {
    /// Whether both handles name the same object.
    fn eq(
        &self,
        other: &FakeInput,
    ) -> bool {
        return self.id == other.id;
    }
}

/// What:
///     `Eq` marks the equality as reflexive.
/// Why:
///     `Proxy` requires it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
impl Eq for FakeInput {}

/// What:
///     `impl PartialEq<Weak<FakeInput>>` compares a proxy with a weak handle.
/// Why:
///     Generated proxies support comparing with weak handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
impl PartialEq<wayland_client::Weak<FakeInput>> for FakeInput {
    /// Whether the weak handle names the same object.
    fn eq(
        &self,
        other: &wayland_client::Weak<FakeInput>,
    ) -> bool {
        return self.id == other.id();
    }
}

/// What:
///     `impl Borrow<ObjectId>` lets a `FakeInput` be looked up by its id.
/// Why:
///     The backend maps objects by their id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
impl Borrow<ObjectId> for FakeInput {
    /// The borrowed id.
    fn borrow(&self) -> &ObjectId {
        return &self.id;
    }
}

/// What:
///     `impl Hash for FakeInput` hashes the object id.
/// Why:
///     The proxy is a map key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
impl std::hash::Hash for FakeInput {
    /// Add the id to the hasher.
    fn hash<H: std::hash::Hasher>(
        &self,
        state: &mut H,
    ) {
        self.id.hash(state);
    }
}

/// What:
///     `impl Proxy for FakeInput` is the hand-written proxy scan of the fake input protocol.
/// Why:
///     `wayland-client` sends and parses requests through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: implementing an interface.
/// ```
impl Proxy for FakeInput {
    /// This interface has no events.
    type Event = Event;
    /// The request type.
    type Request<'request> = Request<'request>;

    /// The protocol description.
    fn interface() -> &'static Interface {
        return &ORG_KDE_KWIN_FAKE_INPUT_INTERFACE;
    }

    /// The wire id.
    fn id(&self) -> ObjectId {
        return self.id.clone();
    }

    /// The agreed version.
    fn version(&self) -> u32 {
        return self.version;
    }

    /// The user data downcast to the requested type.
    fn data<U: Send + Sync + 'static>(&self) -> Option<&U> {
        if let Some(arc) = self.data.as_ref() {
            return arc.data_as_any().downcast_ref::<U>();
        }
        return None;
    }

    /// The user data without a type.
    fn object_data(&self) -> Option<&Arc<dyn ObjectData>> {
        return self.data.as_ref();
    }

    /// The backend weak handle.
    fn backend(&self) -> &WeakBackend {
        return &self.backend;
    }

    /// Send a request that creates no object.
    fn send_request(
        &self,
        req: Self::Request<'_>,
    ) -> Result<(), InvalidId> {
        let conn = Connection::from_backend(self.backend.upgrade().ok_or(InvalidId)?);
        let id = conn.send_request(self, req, None)?;
        debug_assert!(id.is_null());
        return Ok(());
    }

    /// Send a request that creates another object.
    fn send_constructor<I: Proxy>(
        &self,
        _req: Self::Request<'_>,
        _data: Arc<dyn ObjectData>,
    ) -> Result<I, InvalidId> {
        return Err(InvalidId);
    }

    /// Rebuild the object from its id.
    fn from_id(
        conn: &Connection,
        id: ObjectId,
    ) -> Result<Self, InvalidId> {
        if !same_interface(id.interface(), Self::interface()) && !id.is_null() {
            return Err(InvalidId);
        }
        let version = conn
            .object_info(id.clone())
            .map(|info| return info.version)
            .unwrap_or(0);
        let data = conn.get_object_data(id.clone()).ok();
        let backend = conn.backend().downgrade();
        return Ok(FakeInput {
            id,
            version,
            data,
            backend,
        });
    }

    /// Make an inert object with no connection.
    fn inert(backend: WeakBackend) -> Self {
        return FakeInput {
            id: ObjectId::null(),
            version: 0,
            data: None,
            backend,
        };
    }

    /// Parse an event;
    /// there are none.
    fn parse_event(
        _conn: &Connection,
        msg: Message<ObjectId, OwnedFd>,
    ) -> Result<(Self, Self::Event), DispatchError> {
        return Err(DispatchError::BadMessage {
            sender_id: msg.sender_id,
            interface: Self::interface().name,
            opcode: msg.opcode,
        });
    }

    /// Turn a request into its wire message.
    fn write_request<'a>(
        &self,
        _conn: &Connection,
        msg: Self::Request<'a>,
    ) -> Result<
        (
            Message<ObjectId, std::os::unix::io::BorrowedFd<'a>>,
            Option<(&'static Interface, u32)>,
        ),
        InvalidId,
    > {
        let (opcode, args) = match msg {
            Request::Authenticate {
                application,
                reason,
            } => {
                let mut vec = smallvec::SmallVec::new();
                vec.push(Argument::Str(Some(Box::new(
                    std::ffi::CString::new(application).expect("application has no interior null"),
                ))));
                vec.push(Argument::Str(Some(Box::new(
                    std::ffi::CString::new(reason).expect("reason has no interior null"),
                ))));
                (0u16, vec)
            }
            Request::KeyboardKey {
                button,
                state,
            } => {
                let mut vec = smallvec::SmallVec::new();
                vec.push(Argument::Uint(button));
                vec.push(Argument::Uint(state));
                (10u16, vec)
            }
            Request::Destroy => (11u16, smallvec::SmallVec::new()),
            Request::KeyboardKeysym {
                keysym,
                state,
            } => {
                let mut vec = smallvec::SmallVec::new();
                vec.push(Argument::Uint(keysym));
                vec.push(Argument::Uint(state));
                (12u16, vec)
            }
            Request::__Phantom {
                never,
                ..
            } => match never {},
        };
        return Ok((
            Message {
                sender_id: self.id.clone(),
                opcode,
                args,
            },
            None,
        ));
    }
}

/// The state while the registry is read.
/// What:
///     `Asking` holds no state because the fake input interface has no events.
/// Why:
///     `registry_queue_init` needs a handler type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asking = {};
/// ```
struct Asking;

/// The registry's events while binding.
/// What:
///     `impl Dispatch<WlRegistry, GlobalListContents> for Asking` ignores new globals.
/// Why:
///     The list is read once at the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registry.addEventListener('global', () => {});
/// ```
impl Dispatch<WlRegistry, GlobalListContents> for Asking {
    /// Ignore a registry event.
    fn event(
        _state: &mut Self,
        _registry: &WlRegistry,
        _event: <WlRegistry as Proxy>::Event,
        _data: &GlobalListContents,
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
    }
}

// What:     The fake input interface has no events.
// Why:      An event handler is still required by `Dispatch`.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(Asking: ignore FakeInput);

/// What:
///     Sends `keysyms` into the compositor listening at `socket`,
///     each as a press then a release,
///     with a short pause so the input method can answer each one.
/// Why:
///     A test types text through the compositor's input method without a screen or a real keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendKeysyms(socket: string, keysyms: number[]): void;
/// ```
pub fn send_keysyms(
    socket: &std::path::Path,
    keysyms: &[u32],
) {
    // What:     `UnixStream::connect` connects to the compositor's socket; `.expect(text)` stops the test with the
    //           text on failure.
    // Why:      Fake input travels over an ordinary Wayland client connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = createConnection(socket); // throws on failure
    // ```
    let stream =
        std::os::unix::net::UnixStream::connect(socket).expect("connect to the session display");
    let connection = Connection::from_socket(stream).expect("make a Wayland connection");
    let (globals, mut queue) =
        registry_queue_init::<Asking>(&connection).expect("list the compositor's services");
    let handle = queue.handle();
    // What:     `globals.bind::<FakeInput, _, _>` asks for version 6 of the fake input service, falling back when
    //           the compositor offers less.
    // Why:      `keyboard_keysym` arrived in version 6; KWin 6.8.4 offers it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fake = globals.bind('org_kde_kwin_fake_input', 1, 6);
    // ```
    let fake = globals
        .bind::<FakeInput, _, _>(&handle, 1..=6, ())
        .expect("find org_kde_kwin_fake_input");
    fake.send_request(Request::Authenticate {
        application: "monochromatic-hidden-kwin-test".to_owned(),
        reason: "type into an input method in a test".to_owned(),
    })
    .expect("ask KWin for fake input");
    // Flush the far end's connection and give KWin time to mark the device authenticated.
    queue
        .roundtrip(&mut Asking)
        .expect("wait for KWin to accept fake input");
    for keysym in keysyms {
        let _ = fake.send_request(Request::KeyboardKeysym {
            keysym: *keysym,
            state: 1,
        });
        let _ = fake.send_request(Request::KeyboardKeysym {
            keysym: *keysym,
            state: 0,
        });
        let _ = connection.flush();
        // A short pause lets KWin, fcitx and the focused program process one key before the next.
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    let _ = fake.send_request(Request::Destroy);
    let _ = connection.flush();
}
