//! What:
//!     Holds one Amazon request's method,
//!     service,
//!     protocol and body shape.
//! Why:
//!     The request context and the retry loop both name this shape without a use loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type RequestSpec = { method: string; service: string; protocol: 'query' | 'rest-json'; ... };
//! ```

/// One protocol's failure body shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsAnswerProtocol = 'query' | 'rest-json';
/// ```
pub(crate) enum RequestProtocol {
    /// EC2's Query XML protocol.
    Query,
    /// Scheduler's REST-JSON protocol.
    RestJson,
}

/// One signed request's method,
/// service,
/// protocol and body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RequestSpec = { method: string; service: string; protocol: AwsAnswerProtocol; operation: string; region: string; pathSuffix: string; query: string; body: string; read: boolean; retryWrite: boolean; what: string };
/// ```
pub(crate) struct RequestSpec<'a> {
    /// Upper-case HTTP method.
    pub(crate) method: &'a str,
    /// Amazon service whose credential scope and host this request uses.
    pub(crate) service: &'a str,
    /// Protocol the refusal body and content type follow.
    pub(crate) protocol: RequestProtocol,
    /// Operation name in refusal sentences.
    pub(crate) operation: &'a str,
    /// Region of the request.
    pub(crate) region: &'a str,
    /// Path after the service and region on a local stand-in,
    /// and the whole path on Amazon's host.
    pub(crate) path_suffix: &'a str,
    /// Already encoded query string without its leading `?`.
    pub(crate) query: &'a str,
    /// Request body text.
    pub(crate) body: &'a str,
    /// Whether today's program treats this request as a read.
    pub(crate) read: bool,
    /// Whether a change may safely be sent again.
    pub(crate) retry_write: bool,
    /// The call as messages name it.
    pub(crate) what: &'a str,
}
