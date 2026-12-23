//! What:
//!  Typed options for one supervised tool call:
//!  deadline,
//!  standard-input source,
//!  output destinations and process-group hooks.
//! Why:
//!  The program,
//!  captured and fixture runners share one options record without naming each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Options = { deadlineMs?: number; stdin: 'inherit' | 'null' | Buffer; stdout: 'capture' | 'inherit' | 'discard'; stderr: 'capture' | 'inherit' | 'discard'; processGroup?: boolean };
//! ```

/// Import durations for the deadline.
use std::time::Duration;

/// What:
///  How the child's standard input is connected.
///  `Bytes` holds an owned `Vec<u8>` because the anonymous file outlives the call setup.
/// Why:
///  The Git crate sends request bytes,
///  while inherited or absent input keeps the caller's stream or `/dev/null`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandardInput = 'inherit' | 'null' | { bytes: Buffer };
/// ```
pub enum StandardInput {
    /// Pass the caller's standard input through.
    Inherit,
    /// Connect `/dev/null`.
    Null,
    /// Write these bytes into an anonymous file and connect it.
    Bytes(/** Exact bytes copied into the anonymous input file. */ Vec<u8>),
}

/// What:
///  Where one output stream of the child goes.
/// Why:
///  The TypeScript runners capture,
///  inherit or discard each stream independently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutputTarget = 'capture' | 'inherit' | 'discard';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputTarget {
    /// Keep the tail in an anonymous file.
    Capture,
    /// Pass the caller's stream through.
    Inherit,
    /// Connect `/dev/null`.
    Discard,
}

/// What:
///  Options of one supervised call.
///  The hooks are owned closures because they run once after the start or after cleanup.
/// Why:
///  Callers choose the bound,
///  the streams and whether the child leads its own process group,
///  and fixture runners register and retire that group at the exact start and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = { deadlineMs?: number; stdin: StandardInput; stdout: OutputTarget; stderr: OutputTarget; processGroup?: boolean; onStarted?(pid): void; onEnded?(pid): void };
/// ```
pub struct BoundedToolOptions {
    /// Longest wait before the child and its descendants are ended.
    pub deadline: Option<Duration>,
    /// Standard-input connection.
    pub standard_input: StandardInput,
    /// Standard-output destination.
    pub standard_output: OutputTarget,
    /// Standard-error destination.
    pub standard_error: OutputTarget,
    /// Put the child at the head of a new process group.
    pub process_group: bool,
    /// Called with the child's process id just after a successful start.
    pub on_started: Option<Box<dyn FnOnce(u32) + Send>>,
    /// Called with the child's process id after the child and group are cleaned up.
    pub on_ended: Option<Box<dyn FnOnce(u32) + Send>>,
}

/// What:
///  Default options:
///  no deadline,
///  absent input,
///  both streams captured and no process group.
/// Why:
///  The typed request API starts with the common safe capture shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { deadline: undefined, stdin: 'null', stdout: 'capture', stderr: 'capture', processGroup: false };
/// ```
impl Default for BoundedToolOptions {
    /// Build the default options value.
    fn default() -> Self {
        return Self {
            deadline: None,
            standard_input: StandardInput::Null,
            standard_output: OutputTarget::Capture,
            standard_error: OutputTarget::Capture,
            process_group: false,
            on_started: None,
            on_ended: None,
        };
    }
}
