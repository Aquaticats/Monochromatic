//! The tungstenite opening handshake for one AT Driver connection.
//!
//! The callback refuses any present `Origin` header with `403`,
//! and any path other than `/<secret>/session` with `404`,
//! before tungstenite writes the `101` response.
//! The WebSocket configuration bounds both frames and messages.

/// The constant-time secret path comparison.
use super::random_secret_and_identifiers::constant_time_equal;
/// Standard output needed to write a raw refusal on the connection stream.
use std::io::Write;
/// Logging for refusal writes that fail.
use tracing::warn;
/// The handshake request,
/// response,
/// refusal,
/// and response writer types.
use tungstenite::handshake::server::{
    ErrorResponse,
    Request,
    Response,
    write_response,
};
/// The generic HTTP response type used to build an `ErrorResponse`.
use tungstenite::http::Response as HttpResponse;
/// The HTTP header names and value type.
use tungstenite::http::{
    HeaderValue,
    StatusCode,
    header,
};
/// The bounded WebSocket configuration type.
use tungstenite::protocol::WebSocketConfig;

/// Largest WebSocket frame payload and reassembled message accepted.
///
/// What:
///      `pub(super) const MAXIMUM_MESSAGE_BYTES: usize = 1_048_576;`.
///  `usize` addresses memory on this platform (the siblings are `u32` and `u64`).
/// Why:
///      AT Driver commands and events are small;
///  one megabyte bounds memory while accepting any realistic settings or key list,
///  and both tungstenite's frame limit and message limit use this same number,
///  so a frame cannot reserve more than the message bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_MESSAGE_BYTES = 1024 * 1024;
/// ```
pub(super) const MAXIMUM_MESSAGE_BYTES: usize = 1_048_576;

/// Checks the request against the endpoint's origin and secret-path policy.
///
/// What:
///      `fn guard_request(request, expected_path) -> Result<(), ErrorResponse>`.
///  Refuses any present `Origin` with `403` and any other path with `404`.
/// Why:
///      The accepted decision requires a secret in the URL and refuses browser origins,
///  and every opening path calls this before answering,
///  including a refusal while the door is under pressure or ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guardRequest = (request, expectedPath) => {
///   if (request.headers.has("origin")) throw refusal(403, "browser origins are refused");
///   if (request.uri.path !== expectedPath) throw refusal(404, "not found");
/// };
/// ```
pub(super) fn guard_request(
    request: &Request,
    expected_path: &str,
) -> std::result::Result<(), ErrorResponse> {
    if request.headers().contains_key("Origin") {
        return Err(http_refusal(
            StatusCode::FORBIDDEN,
            "browser origins are refused",
        ));
    }
    if !constant_time_equal(request.uri().path(), expected_path) {
        return Err(http_refusal(StatusCode::NOT_FOUND, "not found"));
    }
    return Ok(());
}

/// Builds one plain-text HTTP refusal response whose body names the reason.
///
/// What:
///      `fn http_refusal(status: StatusCode, body: &str) -> ErrorResponse`.
/// Why:
///      `tungstenite` writes the response and this body before closing a refused handshake,
///  so a probe sees a real `403` or `404` instead of an upgrade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const httpRefusal = (status: number, body: string) => new Response(body, {
///   status, headers: { "content-type": "text/plain; charset=utf-8", "content-length": body.length, connection: "close" },
/// });
/// ```
pub(super) fn http_refusal(
    status: StatusCode,
    body: &str,
) -> ErrorResponse {
    let mut response: ErrorResponse = HttpResponse::new(Some(body.to_string()));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(body.len()));
    headers.insert(header::CONNECTION, HeaderValue::from_static("close"));
    return response;
}

/// Writes one HTTP refusal response directly on a stream.
///
/// What:
///      `pub(super) fn write_http_refusal(stream, status, body)`.
///  Writes the status line,
///  headers and body of `http_refusal` without going through the WebSocket handshake.
/// Why:
///      A request that stopped halfway or failed handshake parsing still must hear an HTTP answer
///  before the connection closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeHttpRefusal = (stream, status, body) => stream.write(renderHttpResponse(status, body));
/// ```
pub(super) fn write_http_refusal(
    stream: &mut impl Write,
    status: StatusCode,
    body: &str,
) {
    let response = http_refusal(status, body);
    if let Err(error) = write_response(&mut *stream, &response) {
        warn!("writing an AT Driver HTTP refusal head failed: {error}");
        return;
    }
    if let Err(error) = stream.write_all(body.as_bytes()) {
        warn!("writing an AT Driver HTTP refusal body failed: {error}");
        return;
    }
    if let Err(error) = stream.flush() {
        warn!("flushing an AT Driver HTTP refusal failed: {error}");
    }
}

/// Builds the bounded WebSocket configuration for the AT Driver endpoint.
///
/// What:
///      `pub(super) fn websocket_config() -> WebSocketConfig`.
///  Sets both the frame bound and the message bound to `MAXIMUM_MESSAGE_BYTES`,
///  keeping the default write buffer settings where the maximum is greater than the target.
/// Why:
///      `tungstenite` checks the frame bound from the frame header before reserving payload memory,
///  and checks the message bound while reassembling fragments;
///  setting both keeps one oversized frame from reserving above the message bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const websocketConfig = () => WebSocketConfig.default()
///   .maxFrameSize(MAXIMUM_MESSAGE_BYTES).maxMessageSize(MAXIMUM_MESSAGE_BYTES);
/// ```
pub(super) fn websocket_config() -> WebSocketConfig {
    return WebSocketConfig::default()
        .max_frame_size(Some(MAXIMUM_MESSAGE_BYTES))
        .max_message_size(Some(MAXIMUM_MESSAGE_BYTES));
}
