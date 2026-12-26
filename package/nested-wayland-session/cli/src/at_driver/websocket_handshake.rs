//! The tungstenite opening handshake for one AT Driver connection.
//!
//! The callback refuses any present `Origin` header with `403`,
//! and any path other than `/<secret>/session` with `404`,
//! before tungstenite writes the `101` response.
//! The WebSocket configuration bounds both frames and messages.

/// The constant-time secret path comparison.
use super::random_secret_and_identifiers::constant_time_equal;
/// The handshake callback trait and request,
/// response,
/// and refusal types.
use tungstenite::handshake::server::{
    Callback,
    ErrorResponse,
    Request,
    Response,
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

/// The handshake callback that enforces the secret path and origin policy.
///
/// What:
///      `struct AtDriverHandshake { expected_path: String }`.
///  Holds the path `/<secret>/session` this endpoint accepts.
/// Why:
///      `tungstenite` calls the callback after parsing the request and before writing `101`,
///  so a refusal becomes a plain HTTP error response.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AtDriverHandshake = { expectedPath: string };
/// ```
pub(super) struct AtDriverHandshake {
    /// The exact path the endpoint accepts.
    expected_path: String,
}

/// The handshake policy checked before the WebSocket upgrade.
impl Callback for AtDriverHandshake {
    /// Refuses any present `Origin` with `403` and any other path with `404`.
    ///
    /// What:
    ///      `fn on_request(self, request, response) -> Result<Response, ErrorResponse>`.
    /// Why:
    ///      The accepted decision requires a secret in the URL and refuses browser origins,
    ///  and the callback runs before the `101` response is written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const onRequest = (self, request, response) => {
    ///   if (request.headers.has("origin")) throw refusal(403, "browser origins are refused");
    ///   if (request.uri.path !== self.expectedPath) throw refusal(404, "not found");
    ///   return response;
    /// };
    /// ```
    fn on_request(
        self,
        request: &Request,
        response: Response,
    ) -> std::result::Result<Response, ErrorResponse> {
        if request.headers().contains_key("Origin") {
            return Err(http_refusal(
                StatusCode::FORBIDDEN,
                "browser origins are refused",
            ));
        }
        if !constant_time_equal(request.uri().path(), &self.expected_path) {
            return Err(http_refusal(StatusCode::NOT_FOUND, "not found"));
        }
        return Ok(response);
    }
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
fn http_refusal(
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

/// Builds the per-connection handshake callback for one session secret.
///
/// What:
///      `pub(super) fn handshake_callback(secret: &str) -> AtDriverHandshake`.
/// Why:
///      The expected path is built once per connection,
///  and the callback owns it through the handshake call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handshakeCallback = (secret: string) => ({ expectedPath: `/${secret}/session` });
/// ```
pub(super) fn handshake_callback(secret: &str) -> AtDriverHandshake {
    return AtDriverHandshake {
        expected_path: format!("/{secret}/session"),
    };
}
