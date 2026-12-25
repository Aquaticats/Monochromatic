//! Asking a compositor for a permission to take the focus,
//! as the program that opens a link does for the program it starts
//! (protocol `xdg-activation-v1`).

/// Connect to a socket by its path.
/// What:
///     `UnixStream` is a connection to a socket that is a file.
/// Why:
///     The compositor's display is such a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The socket's path is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A connection to a compositor.
/// What:
///     `Connection` wraps a Unix socket to the compositor.
/// Why:
///     The request travels over one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use wayland_client::Connection;
/// What a handler of events has to provide.
/// What:
///     `Dispatch` is the trait that names what happens to each event of one kind of object;
///     a trait is a list of functions a type promises.
/// Why:
///     The permission arrives as an event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: implementing an event listener interface.
/// ```
use wayland_client::Dispatch;
/// Where new objects of a queue are registered.
/// What:
///     `QueueHandle` names the queue a new object's events go to.
/// Why:
///     The handlers' signatures carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::QueueHandle;
/// Ignore the events of one kind of object.
/// What:
///     `delegate_noop!` is a macro,
///     code that writes code,
///     which writes a handler that does nothing.
/// Why:
///     The granting service sends no event that is of interest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an event without a listener is ignored.
/// ```
use wayland_client::delegate_noop;
/// What the registry says it holds.
/// What:
///     `GlobalListContents` is the list of the compositor's services that `wayland-client` keeps;
///     `wayland-client` is the usual Rust library for the client side of Wayland.
/// Why:
///     The library asks for a handler of the registry's events that names this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a web page is handed its services, it does not list them.
/// ```
use wayland_client::globals::GlobalListContents;
/// Connect and list the compositor's services in one step.
/// What:
///     `registry_queue_init` answers that list and a queue of events.
/// Why:
///     The service that grants permissions has to be found in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::globals::registry_queue_init;
/// The registry's object.
/// What:
///     `wl_registry` is the protocol's list of services.
/// Why:
///     Its handler is declared for this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::protocol::wl_registry::WlRegistry;
/// The events of one asking.
/// What:
///     `Event` of that object,
///     named `TokenEvent` here.
/// Why:
///     The handler takes the permission out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TokenEvent = { kind: 'done'; token: string };
/// ```
use wayland_protocols::xdg::activation::v1::client::xdg_activation_token_v1::Event as TokenEvent;
/// The object of one asking.
/// What:
///     `XdgActivationTokenV1` is one request for a permission;
///     it answers with a `done` event.
/// Why:
///     Its event carries the permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a request object that resolves once.
/// ```
use wayland_protocols::xdg::activation::v1::client::xdg_activation_token_v1::XdgActivationTokenV1;
/// The service that grants permissions.
/// What:
///     `XdgActivationV1` is the compositor's side of `xdg-activation-v1`.
/// Why:
///     Askings are made from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1;

/// What:
///     The reason for a connection that could not be made.
///     `<E: std::fmt::Display>` makes the function take any error that can be written as text,
///     and `format!` builds text from a template;
///     the `!` marks a macro,
///     code that writes code.
/// Why:
///     Two steps of connecting fail with errors of two types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noConnection = (error: unknown) => `no connection: ${error}`;
/// ```
fn no_connection<E: std::fmt::Display>(error: E) -> String {
    return format!("no connection: {error}");
}

/// The reason for a list of services that did not come.
fn no_list_of_services<E: std::fmt::Display>(error: E) -> String {
    return format!("the list of services did not come: {error}");
}

/// The reason for a compositor without the granting service.
fn no_granting_service<E: std::fmt::Display>(error: E) -> String {
    return format!("the compositor grants no permissions: {error}");
}

/// The reason for an answer that did not come.
fn no_answer<E: std::fmt::Display>(error: E) -> String {
    return format!("the answer did not come: {error}");
}

/// The reason for an answer without a permission.
fn no_permission() -> String {
    // `.to_owned()` copies the literal into owned text.
    return "the compositor answered with no permission".to_owned();
}

/// What:
///     What the handlers fill in while one permission is asked for.
///     `Option<String>` is "a text or nothing yet".
/// Why:
///     The permission arrives in a handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asking = { token?: string };
/// ```
struct Asking {
    /// The permission,
    /// once it arrived.
    token: Option<String>,
}

/// What:
///     The registry's events while asking:
///     nothing has to happen,
///     because the list is read once at the start.
///     `impl Trait<Kind, Data> for Type` writes the trait's functions for the type.
/// Why:
///     `registry_queue_init` requires this handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registry.addEventListener('global', () => {});
/// ```
impl Dispatch<WlRegistry, GlobalListContents> for Asking {
    /// Does nothing:
    /// a service that appears later is of no interest.
    fn event(
        // `_state` and the other names that begin with `_` are parameters that are not used.
        _state: &mut Self,
        _registry: &WlRegistry,
        _event: <WlRegistry as wayland_client::Proxy>::Event,
        _data: &GlobalListContents,
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
    }
}

// What:     The granting service's events are ignored.
// Why:      It sends none that matter.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(Asking: ignore XdgActivationV1);

/// What:
///     The events of one asking.
///     `()` is "no data",
///     attached to the object when it was made.
/// Why:
///     `done` holds the permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// request.addEventListener('done', (event) => { state.token = event.token; });
/// ```
impl Dispatch<XdgActivationTokenV1, ()> for Asking {
    /// Keeps the permission of the `done` event.
    fn event(
        state: &mut Self,
        _request: &XdgActivationTokenV1,
        event: TokenEvent,
        _data: &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
        // What:     `if let Pattern = value` runs the block when the event is of that kind and takes its field.
        // Why:      Only `done` carries a permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (event.kind === 'done') state.token = event.token;
        // ```
        if let TokenEvent::Done {
            token,
        } = event
        {
            state.token = Some(token);
        }
    }
}

/// What:
///     A permission from the compositor that listens at `socket`,
///     or the reason none came.
///     `Result<String, String>` is "the permission,
///     or why not".
/// Why:
///     A compositor that is still starting has no granting service yet,
///     which the caller tries again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askForAToken(socket: string): string; // throws with the reason
/// ```
pub fn ask_for_a_token(socket: &Path) -> Result<String, String> {
    // What:     `UnixStream::connect(...)` answers a `Result`; `.map_err(f)` turns its error into text with the
    //           named function and `?` leaves this function with it.
    // Why:      The socket is there once the compositor listens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = createConnection(socket); // throws on failure
    // ```
    let stream = UnixStream::connect(socket).map_err(no_connection)?;
    let connection = Connection::from_socket(stream).map_err(no_connection)?;
    // What:     `registry_queue_init::<Asking>` names the type that holds the state; it asks the compositor for
    //           its services and waits for the whole list. `let (globals, mut queue)` takes the pair apart.
    // Why:      The granting service is bound from that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { globals, queue } = await listServices(connection);
    // ```
    let (globals, mut queue) =
        registry_queue_init::<Asking>(&connection).map_err(no_list_of_services)?;
    let handle = queue.handle();
    // What:     `globals.bind::<XdgActivationV1, _, _>(&handle, 1..=1, ())` asks for version 1 of that service;
    //           `1..=1` is the range from one to one, `_` leaves a type for the compiler to fill in.
    // Why:      Version 1 has what is used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const activation = globals.bind('xdg_activation_v1', 1);
    // ```
    let activation = globals
        .bind::<XdgActivationV1, _, _>(&handle, 1..=1, ())
        .map_err(no_granting_service)?;
    // `get_activation_token` makes the asking's object; `commit` sends it with no seat, window or program named.
    let request = activation.get_activation_token(&handle, ());
    request.commit();
    // What:     `roundtrip` sends what is waiting and handles events until the compositor has answered
    //           everything sent before. `&mut asking` lends the state to the handlers.
    // Why:      A compositor answers an asking while handling it, so its `done` is among those events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await queue.roundtrip(asking);
    // ```
    let mut asking = Asking {
        token: None,
    };
    queue.roundtrip(&mut asking).map_err(no_answer)?;
    request.destroy();
    activation.destroy();
    // What:     `.ok_or_else(f)` turns "a value or nothing" into "a value or an error", calling `f` for the
    //           error. No `;`: this is the function's answer.
    // Why:      No `done` means no permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (asking.token === undefined) throw new Error('no token'); return asking.token;
    // ```
    return asking.token.ok_or_else(no_permission);
}
