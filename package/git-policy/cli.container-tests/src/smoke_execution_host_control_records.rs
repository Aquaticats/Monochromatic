//! What:
//!  The typed records shared by the host control requirements,
//!  the host control gate and the host control runner.
//! Why:
//!  One name pair and one run shape are passed between all three modules,
//!  and keeping them in a leaf module avoids a module loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type HostControlName = { readonly suite: string; readonly test: string };
//! export type HostControlEnding = { kind: 'exited'; status: number } | { kind: 'stopped'; signal: string };
//! export type HostControlRun = { ending: HostControlEnding; output: string; timedOut: boolean };
//! ```

/// What:
///  `HostControlName` is one nextest status entry:
///  the binary nextest prints and the test's name inside it.
///  `String` owns both pieces because fixture inputs and run output outlive the borrowed line they came from;
///  the sibling `&str` could not be stored past one parsed line.
/// Why:
///  Required controls and observed passing or failing tests are compared by this pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlName = { readonly suite: string; readonly test: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostControlName {
    /// Binary identifier nextest prints before the test name.
    pub suite: String,
    /// Test name within that binary.
    pub test: String,
}

/// What:
///  `HostControlEnding` says whether the host control run exited with a status
///  or was stopped by a signal.
///  An enum is used instead of an optional status and optional signal because exactly one ending happened;
///  the sibling struct would allow both or neither.
/// Why:
///  The gate distinguishes a clean exit from a signal that cut the run short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlEnding = { kind: 'exited'; status: number } | { kind: 'stopped'; signal: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostControlEnding {
    /// The program exited normally with this status.
    Exited {
        /// Exit status the program returned.
        status: i32,
    },
    /// A signal ended the program before it exited.
    Stopped {
        /// Signal name nextest or Node reported.
        signal: String,
    },
}

/// What:
///  `HostControlRun` is one finished host control run:
///  how it ended,
///  everything it printed and whether the gate deadline stopped it.
///  `String` owns the captured text because the gate judges it after the run returns;
///  the sibling borrowed text could not outlive the capture buffer.
/// Why:
///  The judge and gate cases read this single record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlRun = { readonly ending: HostControlEnding; readonly output: string; readonly timedOut: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostControlRun {
    /// How the run ended.
    pub ending: HostControlEnding,
    /// Everything the run printed.
    pub output: String,
    /// Whether the deadline stopped the run.
    pub timed_out: bool,
}

crate::message_only_error!(
    /// What:
    ///  `HostControlRunError` carries the sentence a runner that could not start
    ///  or could not be watched reports,
    ///  in the plain `Error` form the TypeScript throws.
    /// Why:
    ///  The gate catches any runner failure and prints the same refusal with the failure's text,
    ///  where the sibling `std::io::Error` would carry a host error code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('the runner could not start');
    /// ```
    HostControlRunError,
    "Error"
);
