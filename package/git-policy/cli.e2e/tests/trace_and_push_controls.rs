//! What:
//!  Integration controls for the trace and push gaps of issue 6360.
//! Why:
//!  These controls pin the parser-to-anonymizer gitlink path,
//!  push wait settlement cases,
//!  claim recovery counts,
//!  staging turn release and trace add/commit event order against captured references.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cross-file controls over commit-shape-trace.unit.test.ts,
//! // push-work-records.unit.test.ts and trace-replay.unit.test.ts
//! ```

use monochromatic_empty_home as _;

/// Load the supporting modules that hold the case readers and controls.
/// What:
///     `trace_and_push_controls_support` owns fixture reading,
///     disposable repositories,
///     the recording process stand-in and the test bodies.
/// Why:
///     One support folder keeps every Rust file under the package line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './trace_and_push_controls_support/mod.ts';
/// ```
mod trace_and_push_controls_support;
