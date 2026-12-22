//! Handling AT Driver connection events and dispatching validated commands.
//!
//! Events arrive from connection threads through the calloop channel and run on the
//! compositor thread so commands can touch the seat and screen reader state.

/// The calloop channel event enum.
use smithay::reexports::calloop::channel::Event;
/// The compositor state holding the screen reader,
/// seat,
/// and endpoint.
use crate::state::Compositor;
/// The root AT Driver value holding connections and the active session.
use super::AtDriver;
/// The response builder.
use super::answers_and_events::error_response;
/// The incoming message parser.
use super::message_validation::parse_incoming;
/// The validated command types and error codes.
use super::at_driver_commands::{
    DriverCommand,
    ERROR_INVALID_ARGUMENT,
    ERROR_INVALID_SESSION_ID,
    ERROR_SESSION_NOT_CREATED,
    IncomingMessage,
};
/// The connection event and outbound message types.
use super::driver_connection_answers::send_text;
/// The connection event type from the transport.
use super::loopback_listener_and_connections::AtDriverEvent;
/// The interaction command runner.
use super::interaction_commands::run_user_intent;
/// The session creation command runner.
use super::session_new_commands::run_session_new;
/// The settings command runners.
use super::settings_commands::{
    run_settings_get,
    run_settings_set,
    run_settings_supported,
};

/// The calloop channel callback for connection events.
///
/// What:
///      `pub(super) fn on_event(event, _metadata, state)`.
/// Why:
///      Connection threads cannot touch the seat or screen reader,
///  so every event runs here on the compositor thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onEvent = (event, _, state) => { if (event.kind === "msg") handleEvent(state, event.msg); };
/// ```
pub(super) fn on_event(
    event: Event<AtDriverEvent>,
    _metadata: &mut (),
    state: &mut Compositor,
) {
    let Event::Msg(driver_event) = event else {
        return;
    };
    let Some(mut driver) = state.at_driver.take() else {
        return;
    };
    handle_driver_event(state, &mut driver, driver_event);
    state.at_driver = Some(driver);
}

/// Handles one connection event from a connection thread.
///
/// What:
///      `fn handle_driver_event(state, driver, event)`.
/// Why:
///      Connection lifetime,
///  binary refusal,
///  and text command dispatch all start from these four cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleDriverEvent(state, driver, event) { ... }
/// ```
fn handle_driver_event(
    state: &mut Compositor,
    driver: &mut AtDriver,
    event: AtDriverEvent,
) {
    match event {
        AtDriverEvent::Connected {
            connection,
            outbound,
        } => {
            driver.connections.insert(connection, outbound);
        }
        AtDriverEvent::Closed {
            connection,
        } => {
            driver.connections.remove(&connection);
            let ends_active = match driver.active_session.as_ref() {
                Some(session) => session.connection == connection,
                None => false,
            };
            if ends_active {
                driver.active_session = None;
            }
        }
        AtDriverEvent::Binary {
            connection,
        } => {
            send_text(
                driver,
                connection,
                error_response(
                    None,
                    ERROR_INVALID_ARGUMENT,
                    "binary WebSocket messages are not supported; send JSON text",
                ),
            );
        }
        AtDriverEvent::Text {
            connection,
            text,
        } => {
            handle_text_message(state, driver, connection, &text);
        }
    }
}

/// Parses and dispatches one incoming text message.
///
/// What:
///      `fn handle_text_message(state, driver, connection, text)`.
/// Why:
///      Parse errors answer with the draft's error shape,
///  and commands either run or answer the session-state error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleTextMessage(state, driver, connection, text) {
///   const incoming = parseIncoming(text);
///   if (incoming.error) { sendError(...); return; }
///   dispatchCommand(state, driver, connection, incoming.command);
/// }
/// ```
fn handle_text_message(
    state: &mut Compositor,
    driver: &mut AtDriver,
    connection: u64,
    text: &str,
) {
    let incoming = parse_incoming(text);
    let parsed = match incoming {
        IncomingMessage::Error(error) => {
            send_text(
                driver,
                connection,
                error_response(error.id, error.code, &error.message),
            );
            return;
        }
        IncomingMessage::Command(command) => command,
    };
    let session_state = match driver.active_session.as_ref() {
        Some(session) => {
            if session.connection == connection {
                SessionState::Active
            } else {
                SessionState::OtherConnection
            }
        }
        None => SessionState::None,
    };
    if matches!(parsed.command, DriverCommand::SessionNew { .. }) {
        run_session_new(
            state,
            driver,
            connection,
            parsed.id,
            &parsed.command,
        );
        return;
    }
    if !matches!(session_state, SessionState::Active) {
        send_text(
            driver,
            connection,
            error_response(
                Some(parsed.id),
                ERROR_INVALID_SESSION_ID,
                "this connection has no active session; send session.new first",
            ),
        );
        return;
    }
    run_active_command(
        state,
        driver,
        connection,
        parsed.id,
        &parsed.command,
    );
}

/// Whether a connection is associated with the active session.
///
/// What:
///      `enum SessionState { Active, OtherConnection, None }`.
/// Why:
///      The draft allows one active session and binds it to its connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SessionState = "active" | "otherConnection" | "none";
/// ```
enum SessionState {
    /// The command's connection owns the active session.
    Active,
    /// Another connection owns the active session.
    OtherConnection,
    /// No session is active.
    None,
}

/// Runs one non-static command for the active session.
///
/// What:
///      `fn run_active_command(state, driver, connection, id, command)`.
/// Why:
///      The session check already ran;
///  this dispatches the settings and interaction commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runActiveCommand(state, driver, connection, id, command) { ... }
/// ```
fn run_active_command(
    state: &mut Compositor,
    driver: &mut AtDriver,
    connection: u64,
    id: u64,
    command: &DriverCommand,
) {
    match command {
        DriverCommand::SessionNew { .. } => {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_SESSION_NOT_CREATED,
                    "a session is already active",
                ),
            );
        }
        DriverCommand::SettingsSupported => {
            run_settings_supported(state, driver, connection, id);
        }
        DriverCommand::SettingsGet {
            names,
        } => {
            run_settings_get(state, driver, connection, id, names);
        }
        DriverCommand::SettingsSet {
            settings,
        } => {
            run_settings_set(state, driver, connection, id, settings);
        }
        DriverCommand::UserIntent {
            intent,
        } => {
            run_user_intent(state, driver, connection, id, intent);
        }
    }
}
