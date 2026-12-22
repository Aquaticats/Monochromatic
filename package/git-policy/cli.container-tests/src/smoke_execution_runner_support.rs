//! What:
//!  The capabilities the shared one-shot supervisor currently provides to the
//!  release smoke runners.
//! Why:
//!  The TypeScript runners keep partial output on a deadline,
//!  stop a child at a streaming capture limit,
//!  and stream output to the parent as it arrives.
//!  The shared supervisor returns captured streams only after the child ends
//!  and keeps no streaming byte ceiling.
//!  One typed record names those gaps beside the code that uses the supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const sharedRunnerSupport = {
//!   keepsOutputOnDeadline: false,
//!   stopsAtOutputCaptureLimit: false,
//!   streamsOutputLive: false,
//!   keepsCrossStreamArrivalOrder: false,
//! };
//! ```

/// What:
///  `ReleaseSmokeRunnerSupport` names the four runner behaviors the release
///  smoke checks rely on when a child writes output or crosses a bound.
///  A struct of booleans is used instead of separate constants so a test or
///  caller can assert the whole capability record at once;
///  the sibling shape is a free text note that no code can branch on.
/// Why:
///  The gaps are visible in the type system and can be asserted by the fixture
///  tests without reading a comment,
///  and when the supervisor gains one behavior this record changes in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReleaseSmokeRunnerSupport = {
///   readonly keepsOutputOnDeadline: boolean;
///   readonly stopsAtOutputCaptureLimit: boolean;
///   readonly streamsOutputLive: boolean;
///   readonly keepsCrossStreamArrivalOrder: boolean;
/// };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleaseSmokeRunnerSupport {
    /// Whether a deadline stop still returns the bytes read before the stop.
    pub keeps_output_on_deadline: bool,
    /// Whether a child is stopped while streaming output past the capture limit.
    pub stops_at_output_capture_limit: bool,
    /// Whether output is copied to the parent's streams while the child runs.
    pub streams_output_live: bool,
    /// Whether standard output and standard error share one arrival order.
    pub keeps_cross_stream_arrival_order: bool,
}

/// What:
///  `SHARED_RUNNER_SUPPORT` records what `starting-and-watching-programs` offers
///  today through its one-shot `output_watched_within` entry.
///  All four values are false because that entry returns an error without
///  output on a ceiling stop,
///  has no streaming byte ceiling,
///  and returns separate streams after the child ends.
/// Why:
///  Tests and callers compare against this record rather than assuming the
///  TypeScript behavior is available from the supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedRunnerSupport: ReleaseSmokeRunnerSupport = {
///   keepsOutputOnDeadline: false,
///   stopsAtOutputCaptureLimit: false,
///   streamsOutputLive: false,
///   keepsCrossStreamArrivalOrder: false,
/// };
/// ```
pub const SHARED_RUNNER_SUPPORT: ReleaseSmokeRunnerSupport = ReleaseSmokeRunnerSupport {
    keeps_output_on_deadline: false,
    stops_at_output_capture_limit: false,
    streams_output_live: false,
    keeps_cross_stream_arrival_order: false,
};
