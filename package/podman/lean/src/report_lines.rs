//! The lines a pass prints,
//! each naming the program on the stream it belongs to.

/// What:
/// `use std::io::Write;` imports the trait that gives a stream its writing methods.
/// Why:
/// `writeln!` writes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stderr.write
/// ```
use std::io::Write;

/// The name each streamed line starts with.
pub const PROGRAM_NAME: &str = "podman-lean";

/// What:
///     `log_line` writes one line to standard error at once,
///     after the program's name.
///     `let _ =` throws the write's own result away.
/// Why:
///     A line that says why something goes is out before the removal it is about;
///     a closed stream ends nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logLine = (text: string) => process.stderr.write(`podman-lean: ${text}\n`);
/// ```
pub fn log_line(text: &str) {
    let _ = writeln!(std::io::stderr(), "{PROGRAM_NAME}: {text}");
}

/// What:
///     `summary_line` writes one line of the pass's summary to standard output,
///     after the program's name unless the
///     line is indented.
///     `starts_with(' ')` asks whether its first character is a space.
/// Why:
///     What a pass did is its answer,
///     apart from the running log,
///     and in a journal of many programs each line has to
///     say whose it is;
///     an indented line belongs to the line before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summaryLine = (text: string) => process.stdout.write(text.startsWith(' ') ? `${text}\n` : `podman-lean: ${text}\n`);
/// ```
pub fn summary_line(text: &str) {
    if text.starts_with(' ') {
        let _ = writeln!(std::io::stdout(), "{text}");
        return;
    }
    let _ = writeln!(std::io::stdout(), "{PROGRAM_NAME}: {text}");
}

/// What:
///     `emit` writes a line at once and keeps it in `log`.
///     `&mut Vec<String>` lends the list to be appended to.
/// Why:
///     The steps of a pass print as they go and a test reads what they said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const emit = (log: string[], line: string) => { logLine(line); log.push(line); };
/// ```
pub fn emit(
    log: &mut Vec<String>,
    line: String,
) {
    log_line(&line);
    log.push(line);
}
