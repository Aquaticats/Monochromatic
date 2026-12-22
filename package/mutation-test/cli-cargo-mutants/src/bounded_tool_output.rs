//! What:
//!  The typed outcome of a supervised program:
//!  its status,
//!  its signal name,
//!  its bounded captured streams and any capture notes.
//! Why:
//!  Every program runner in this group maps the same exit status and captured bytes,
//!  and the TypeScript callers read status,
//!  signal and text rather than raw operating system types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type BoundedToolOutput = { status: number; signal: string; stdout: string; stderr: string };
//! ```

/// What:
///  The exit status reported when a signal ended a program.
/// Why:
///  `runProgram` and `runCaptured` both answer one rather than exposing a missing exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalExitStatus = 1;
/// ```
pub const SIGNAL_EXIT_STATUS: i32 = 1;

/// What:
///  Most bytes of one stream a captured result keeps,
///  the last ones,
///  re-exported from the shared capture library.
/// Why:
///  Callers and tests compare the capture bound without naming the watch library directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_OUTPUT_LIMIT = 8 * 1024 * 1024;
/// ```
pub use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT as CAPTURED_OUTPUT_LIMIT;

/// What:
///  The Linux signal numbers mapped to the names Node reports.
///  `i32` is a signed 32-bit integer,
///  the type signal numbers use (siblings `u8`,
///  `i64`).
/// Why:
///  `runCaptured` captures the signal name,
///  and the portable status report needs the same spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalNames: Record<number, string> = { 1: 'SIGHUP', ... };
/// ```
const SIGNAL_NAMES: [(i32, &str); 31] = [
    (1, "SIGHUP"),
    (2, "SIGINT"),
    (3, "SIGQUIT"),
    (4, "SIGILL"),
    (5, "SIGTRAP"),
    (6, "SIGABRT"),
    (7, "SIGBUS"),
    (8, "SIGFPE"),
    (9, "SIGKILL"),
    (10, "SIGUSR1"),
    (11, "SIGSEGV"),
    (12, "SIGUSR2"),
    (13, "SIGPIPE"),
    (14, "SIGALRM"),
    (15, "SIGTERM"),
    (16, "SIGSTKFLT"),
    (17, "SIGCHLD"),
    (18, "SIGCONT"),
    (19, "SIGSTOP"),
    (20, "SIGTSTP"),
    (21, "SIGTTIN"),
    (22, "SIGTTOU"),
    (23, "SIGURG"),
    (24, "SIGXCPU"),
    (25, "SIGXFSZ"),
    (26, "SIGVTALRM"),
    (27, "SIGPROF"),
    (28, "SIGWINCH"),
    (29, "SIGIO"),
    (30, "SIGPWR"),
    (31, "SIGSYS"),
];

/// What:
///  The typed result of one supervised program.
///  `Vec<u8>` holds arbitrary bytes because output may be any byte sequence,
///  while `Vec<String>` holds the capture notes in order.
/// Why:
///  The runner reports status,
///  signal,
///  both bounded streams and what the capture left out without losing bytes to UTF-8 decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoundedToolOutput = { status: number; signal?: string; stdout: Buffer; stderr: Buffer; notes: string[]; pid?: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedToolOutput {
    /// Exit code,
    /// or `SIGNAL_EXIT_STATUS` when a signal ended the program.
    pub status: i32,
    /// Node-style name of the signal that ended the program,
    /// when one did.
    pub signal: Option<String>,
    /// The tail of standard output kept by the capture,
    /// at most `STEP_OUTPUT_LIMIT` bytes.
    pub standard_output: Vec<u8>,
    /// The tail of standard error kept by the capture,
    /// at most `STEP_OUTPUT_LIMIT` bytes.
    pub standard_error: Vec<u8>,
    /// Capture notes such as omitted leading bytes or a short read.
    pub notes: Vec<String>,
    /// Process id of the started child,
    /// when a child started.
    pub process_id: Option<u32>,
}

/// What:
///  Helpers that turn the byte streams and signal record into TypeScript-compatible text.
/// Why:
///  The reference fixtures compare strings,
///  and Node decodes captured bytes as UTF-8 with replacement for invalid sequences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.stdout.toString('utf8'); output.signal ?? '';
/// ```
impl BoundedToolOutput {
    /// What:
    ///  Decodes standard output as Node's UTF-8 text conversion does.
    /// Why:
    ///  Fixture rows store text,
    ///  not a byte array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.stdout.toString('utf8');
    /// ```
    pub fn standard_output_text(&self) -> String {
        return String::from_utf8_lossy(self.standard_output.as_slice()).into_owned();
    }

    /// What:
    ///  Decodes standard error as Node's UTF-8 text conversion does.
    /// Why:
    ///  `runProgram` and the fixture runner report standard error text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.stderr.toString('utf8');
    /// ```
    pub fn standard_error_text(&self) -> String {
        return String::from_utf8_lossy(self.standard_error.as_slice()).into_owned();
    }

    /// What:
    ///  Returns the captured signal name or the empty string when none ended the program.
    /// Why:
    ///  `runCaptured` reports an empty string when the call exited with a status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.signal ?? '';
    /// ```
    pub fn signal_text(&self) -> &str {
        return self.signal.as_deref().unwrap_or_default();
    }
}

/// What:
///  Names a Linux signal number the way Node's `signal` field does.
/// Why:
///  Exit statuses on Unix expose a number,
///  while the TypeScript interface exposes `SIGKILL` and its siblings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.constants.signals[number] ?? `SIG${number}`;
/// ```
pub fn signal_name_of(signal_number: i32) -> String {
    for (number, name) in SIGNAL_NAMES {
        if number == signal_number {
            return String::from(name);
        }
    }
    return format!("SIG{signal_number}");
}

/// What:
///  Converts one finished child's exit status into the report's status and signal name.
/// Why:
///  A signal end reports status one and the signal name,
///  while a normal exit keeps its exit code and no signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: code ?? 1, signal: signal ?? undefined };
/// ```
pub fn status_and_signal_of(status: std::process::ExitStatus) -> (i32, Option<String>) {
    /// Import the Unix extension that exposes the terminating signal number.
    use std::os::unix::process::ExitStatusExt;
    if let Some(code) = status.code() {
        return (code, None);
    }
    if let Some(number) = status.signal() {
        return (SIGNAL_EXIT_STATUS, Some(signal_name_of(number)));
    }
    return (SIGNAL_EXIT_STATUS, None);
}
