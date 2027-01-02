//! What:
//!     Holds one Google Cloud command answer's status,
//!     streams and deadline fields.
//! Why:
//!     The request client and the refusal sentence both build this answer without a use loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type GcloudAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean; deadlineMs?: number; apiUnanswered?: boolean };
//! ```

/// What one Google Cloud command answer holds.
/// What:
///     `GcloudAnswer` holds the exit status when the call ended,
///     both streams,
///     whether the deadline ended it,
///     that deadline when known,
///     and whether the call got no answer at all.
///     Its sibling is today's `GcloudAnswer` type.
/// Why:
///     Parsers word a failure from these fields exactly as today's program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean; deadlineMs?: number; apiUnanswered?: boolean };
/// ```
#[derive(Clone)]
pub(crate) struct GcloudAnswer {
    /// Exit status,
    /// or absent when no answer arrived.
    pub(crate) status: Option<i32>,
    /// Text printed on standard output.
    pub(crate) stdout: String,
    /// Text printed on standard error.
    pub(crate) stderr: String,
    /// Whether the deadline ended the request.
    pub(crate) timed_out: bool,
    /// The deadline in milliseconds when the deadline ended it.
    pub(crate) deadline_ms: Option<u64>,
    /// Whether the call got no answer from Google.
    pub(crate) api_unanswered: bool,
}
