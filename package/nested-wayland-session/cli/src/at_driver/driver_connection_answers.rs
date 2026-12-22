//! Queuing text responses and closing a broken AT Driver connection.
//!
//! The compositor thread never writes to a client socket directly;
//! every answer is queued for the connection's writer thread.

/// Warning logging for an unreachable connection queue.
use tracing::warn;
/// The root AT Driver value holding connection queues.
use super::AtDriver;
/// The response builder and unknown-error code.
use super::answers_and_events::error_response;
/// The unknown-error code constant.
use super::at_driver_commands::ERROR_UNKNOWN_ERROR;
/// The outbound message type.
use super::loopback_listener_and_connections::Outbound;

/// Closes the session connection and removes the active session after a helper failure.
///
/// What:
///      `pub(super) fn close_broken_session(driver, connection, reason)`.
/// Why:
///      A broken speech or Orca part must end the event stream visibly with close code 1011.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeBrokenSession(driver, connection, reason) {
///   driver.activeSession = undefined;
///   driver.connections.get(connection)?.trySend({ kind: "close", code: 1011, reason });
/// }
/// ```
pub(super) fn close_broken_session(
    driver: &mut AtDriver,
    connection: u64,
    reason: &str,
) {
    driver.active_session = None;
    let Some(sender) = driver.connections.get(&connection) else {
        return;
    };
    let _ = sender.try_send(Outbound::Close {
        code: 1011,
        reason: reason.to_string(),
    });
}

/// Sends one text message to a connection without blocking the compositor thread.
///
/// What:
///      `pub(super) fn send_text(driver, connection, text)`.
/// Why:
///      A disconnected or stalled client must not freeze the compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendText(driver, connection, text) {
///   const sender = driver.connections.get(connection);
///   if (!sender || sender.trySend({ kind: "text", text }).isErr()) console.warn("...");
/// }
/// ```
pub(super) fn send_text(
    driver: &AtDriver,
    connection: u64,
    text: String,
) {
    let Some(sender) = driver.connections.get(&connection) else {
        return;
    };
    if let Err(error) = sender.try_send(Outbound::Text(text)) {
        warn!("failed to queue an AT Driver response for connection {connection}: {error}");
    }
}

/// Sends an `unknown error` response carrying a broken helper's message.
///
/// What:
///      `pub(super) fn send_error_from_anyhow(driver, connection, id, error)`.
/// Why:
///      Every helper failure answers with the draft's error shape and names the part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sendErrorFromAnyhow = (driver, connection, id, error) =>
///   sendText(driver, connection, errorResponse(id, "unknown error", formatError(error)));
/// ```
pub(super) fn send_error_from_anyhow(
    driver: &AtDriver,
    connection: u64,
    id: u64,
    error: &anyhow::Error,
) {
    send_text(
        driver,
        connection,
        error_response(
            Some(id),
            ERROR_UNKNOWN_ERROR,
            &format!("{error:#}"),
        ),
    );
}
