//! What:
//!     Holds one host command's answer and its failure sentence shape.
//! Why:
//!     The host call,
//!     direct call and PowerShell call name these types without a use loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type HostCommandAnswer = { status: number; stdout: string; stderr: string };
//! ```

/// What one host command answered.
/// What:
///     `HostCommandAnswer` holds the remote status and both streams.
///     Its sibling is today's `HostCommandAnswer`.
/// Why:
///     Host files and listing read status and streams from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostCommandAnswer = { status: number; stdout: string; stderr: string };
/// ```
pub(crate) struct HostCommandAnswer {
    /// Exit status ssh reported for the remote command.
    pub(crate) status: i32,
    /// Standard output of the remote command.
    pub(crate) stdout: String,
    /// Standard error of the remote command.
    pub(crate) stderr: String,
}

/// One host command's failure before its streams arrive.
/// What:
///     `HostError` carries today's failure sentence without the `mvm: ` prefix.
///     Its sibling is today's `HostNoAnswerError` and `HostConnectionBrokeError`.
/// Why:
///     The listing wraps this sentence in its `no host answered` sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostError = { message: string };
/// ```
pub(crate) struct HostError {
    /// Failure sentence without the `mvm: ` prefix.
    pub(crate) message: String,
}
