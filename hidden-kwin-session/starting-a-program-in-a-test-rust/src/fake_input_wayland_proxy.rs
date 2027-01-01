//! The hand-written `wayland-client` proxy object for KWin's `org_kde_kwin_fake_input` protocol:
//! its object id,
//! version,
//! connection and trait implementations.
//!
//! The requests and interface description it writes are in `fake_input_wayland_protocol.rs`.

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

/// The fake input protocol's messages and interface description.
/// What:
///     `Event`,
/// `ORG_KDE_KWIN_FAKE_INPUT_INTERFACE` and `Request` of this crate.
/// Why:
///     The proxy writes these messages and names this interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Event, ORG_KDE_KWIN_FAKE_INPUT_INTERFACE, Request } from './fake-input-wayland-protocol.ts';
/// ```
use crate::fake_input_wayland_protocol::{
    Event,
    ORG_KDE_KWIN_FAKE_INPUT_INTERFACE,
    Request,
};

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
            Request::PointerMotionAbsolute {
                x,
                y,
            } => {
                let mut vec = smallvec::SmallVec::new();
                // What:     `Argument::Fixed` is the Wayland signed 24.8 fixed-point number, 256 units per logical
                //           pixel; `as i32` narrows the rounded value to the protocol's 32 bit integer.
                // Why:      `pointer_motion_absolute` takes its two coordinates as fixed-point numbers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // vec.push({ kind: 'fixed', value: Math.round(x * 256) });
                // ```
                vec.push(Argument::Fixed((x * 256.0).round() as i32));
                vec.push(Argument::Fixed((y * 256.0).round() as i32));
                (9u16, vec)
            }
            Request::Button {
                button,
                state,
            } => {
                let mut vec = smallvec::SmallVec::new();
                vec.push(Argument::Uint(button));
                vec.push(Argument::Uint(state));
                (2u16, vec)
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
