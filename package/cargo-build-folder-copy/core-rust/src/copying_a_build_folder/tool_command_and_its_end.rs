//! What:
//!  The answers one tool's run is asked for and hands back:
//! the command it is given,
//! the two bounds it runs under,
//! how it ended,
//! and what that run left for the person to read.
//! Why:
//!  The Cargo repair,
//! the pnpm repair and the toolchain repair each hand a run one command,
//! and each words the end it got,
//! so the four types live where both sides can name them without naming how a run is made.
//! They are values:
//! no run,
//! no clock and no child is in this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ToolCommand = { arguments: string[]; directory: string; set: [string, string][] };
//! type ToolLimits = { window: number; ceiling: number };
//! type ToolEnd = { kind: 'succeeded' } | { kind: 'failed'; reason: string } | { kind: 'timed-out' } | { kind: 'ceiling'; afterMs: number };
//! type ToolRun = { end: ToolEnd; millis: number; stdout: Uint8Array; notes: string[] };
//! ```

/// Import the owned,
/// platform-native string a program argument and a variable are.
use std::ffi::OsString;
/// Import the borrowed and owned filesystem paths a program and its directory are named by.
use std::path::{
    Path,
    PathBuf,
};
/// Import the span of time a bound is written as.
use std::time::Duration;
/// What:
///  One program start:
/// its arguments,
/// the directory it runs in,
/// and the variables added to its environment.
/// Why:
///   The program path is found separately,
/// so a test can name a fixture and a person's search path is read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolCommand = { arguments: string[]; directory: string; set: [string, string][] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolCommand {
    /// The arguments after the program name.
    pub arguments: Vec<OsString>,
    /// The working directory.
    pub directory: PathBuf,
    /// Variables added to the inherited environment.
    pub set: Vec<(OsString, OsString)>,
}

/// What:
///  Every bound one started program runs under:
/// how long it may stay silent,
/// how long it may run in all,
///  how long it may run before a line says what it waits for,
///  how long its own start is given,
///  and how long that line is given to be written.
/// Why:
///   The bounds travel together because one call reads all of them:
/// the quiet window ends a program that shows nothing,
/// and the ceiling ends one that keeps showing something (owner,
/// 2026-11-04,
/// "Silence plus a ceiling (Recommended)");
///  the notice's two bounds keep a wait that a person cannot see from reading as a hang,
///  and the start's bound ends a program the machine never began.
///  Every one of them is handed in by the caller that owns it,
///  so no file of a run reads a ceiling for itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolLimits = { window: number; ceiling: number; noticeAfter: number; start: number; noticeWriteCeiling: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ToolLimits {
    /// How long the program may show no sign of work.
    pub window: Duration,
    /// How long the program may show no sign of work while its connection to a remote is open,
    ///  which is the program's own figure and travels with the other two.
    pub connected_window: Duration,
    /// The longest the program runs,
    /// whatever it shows.
    pub ceiling: Duration,
    /// How long the program runs before one line says what it waits for,
    /// where it runs and what ends it.
    pub notice_after: Duration,
    /// The longest the program's own start is waited for,
    /// before the run ends as a start that gave no answer.
    pub start: Duration,
    /// The longest the line that says what the program waits for is given to be written,
    /// so a reader that stopped draining holds no loop.
    pub notice_write_ceiling: Duration,
}

/// What:
///  How a started program ended.
/// Why:
///   The repair words each case differently,
/// so they stay apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolEnd = { kind: 'succeeded' } | { kind: 'failed'; reason: string } | { kind: 'timed-out' } | { kind: 'ceiling'; afterMs: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolEnd {
    /// Exit status zero.
    Succeeded,
    /// The program did not start,
    /// or ended with a failure status;
    /// the text names the status and the tail of its output.
    Failed(
        /// The status the program ended with and the tail of its output.
        String,
    ),
    /// The program showed no sign of work for its window,
    /// and was stopped.
    TimedOut,
    /// The program ran as long as the ceiling allows,
    /// whatever it showed,
    /// and was stopped with its whole process group.
    CeilingReached(
        /// The ceiling the program ran to,
        /// which is the longest the wrapper lets one repair tool run.
        Duration,
    ),
}

/// What:
///  The end of one run and how long it took.
/// Why:
///   The time is reported to the person and measured by the docs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolRun = { end: ToolEnd; millis: number; stdout: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolRun {
    /// How the program ended.
    pub end: ToolEnd,
    /// Wall time from start to end,
    /// in milliseconds.
    pub millis: u128,
    /// What the program wrote to its standard output;
    /// empty when it did not run to its end.
    pub stdout: Vec<u8>,
    /// What was left out of the output or could not be read,
    /// in words for the person.
    /// Output with a note is not the whole output:
    ///  a parser of `stdout` must not take it for a complete result.
    pub notes: Vec<String>,
    /// The program's exit status when it ended by itself,
    /// or nothing when it did not start or was stopped.
    pub exit_code: Option<i32>,
}

/// What:
///  The synchronous runner a filling hands every tool run to:
///  the program path,
///  the command,
///  and the bounds go in,
///  and the end and what the run left come back.
/// Why:
///  A library that names no process runner of the program takes one as a value,
///  the way the exclusive write and the copy of one file arrive;
///  the wrapper hands its async runner's synchronous face
///  and a future caller without tokio hands its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunTool = (program: string, command: ToolCommand, limits: ToolLimits) => ToolRun;
/// ```
pub type RunTool = fn(&Path, &ToolCommand, ToolLimits) -> ToolRun;
