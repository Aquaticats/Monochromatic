//! Turns the logger's file sink off for a program a comparison test starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.env.MONOCHROMATIC_LOG_FILE = 'off';
//! ```

/// Import the process builder that starts each program.
/// What:
///     `Command` holds one program's words and environment before it starts.
///     Its sibling `Output` is what it wrote once it ended.
/// Why:
///     the helper adds the logger switch to the command a test already built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Command = { env(name: string, value: string): Command };
/// ```
use std::process::Command;

/// Sets `MONOCHROMATIC_LOG_FILE` to `off` on one command.
/// What:
///     `MONOCHROMATIC_LOG_FILE=off` is the file sink's documented kill switch
///     (`package/logger/core/src/sink/file.ts`),
///     which skips its verification probe.
/// Why:
///     a busy disk can hold that probe past its deadline,
///     adding the logger's notice to the TypeScript program's standard error
///     and turning a byte comparison red;
///     turning the sink off keeps the notice out and avoids the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.env('MONOCHROMATIC_LOG_FILE', 'off');
/// ```
pub fn with_file_sink_off(mut command: Command) -> Command {
    command.env("MONOCHROMATIC_LOG_FILE", "off");
    return command;
}
