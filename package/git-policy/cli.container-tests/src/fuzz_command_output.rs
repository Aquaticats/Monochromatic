//! What:
//!  The stdout and stderr sinks the fuzz command writes its progress and warnings to.
//! Why:
//!  The TypeScript runner prints with `console.log` and `console.warn`;
//!  the Rust runner takes a sink so tests capture the same streams without touching process state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.log(line); console.warn(line);
//! ```

/// Import `Write` for the process-backed sink.
use std::io::Write;

/// What:
///  `FuzzCommandOutput` receives the runner's stdout and stderr text.
/// Why:
///  Production prints to the real streams while tests buffer both streams for fixture comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Output { stdout(text: string): void; stderr(text: string): void }
/// ```
pub trait FuzzCommandOutput {
    /// Append text to standard output.
    fn stdout_text(
        &mut self,
        text: &str,
    );
    /// Append text to standard error.
    fn stderr_text(
        &mut self,
        text: &str,
    );
}

/// What:
///  Write one line to stdout,
///  adding its newline.
/// Why:
///  `console.log` always ends the line and the captured streams rely on that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line);
/// ```
pub fn stdout_line(
    output: &mut dyn FuzzCommandOutput,
    line: &str,
) {
    output.stdout_text(line);
    output.stdout_text("\n");
}

/// What:
///  Write one line to stderr,
///  adding its newline.
/// Why:
///  `console.warn` always ends the line and warnings precede the error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.warn(line);
/// ```
pub fn stderr_line(
    output: &mut dyn FuzzCommandOutput,
    line: &str,
) {
    output.stderr_text(line);
    output.stderr_text("\n");
}

/// What:
///  `BufferedOutput` collects both streams into strings.
/// Why:
///  Tests compare the runner's streams with the captured corpus in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = { stdout: '', stderr: '' };
/// ```
#[derive(Debug, Default, Eq, PartialEq)]
pub struct BufferedOutput {
    /// Collected standard output text.
    pub stdout: String,
    /// Collected standard error text.
    pub stderr: String,
}

/// What:
///  `impl FuzzCommandOutput for BufferedOutput` appends each stream's text to the matching buffer.
/// Why:
///  the runner writes its lines through this interface,
///  and the test compares the two buffers with the captured corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = { stdout: '', stderr: '' }; out.stdout += text;
/// ```
impl FuzzCommandOutput for BufferedOutput {
    /// Append text to the buffered stdout.
    fn stdout_text(
        &mut self,
        text: &str,
    ) {
        self.stdout.push_str(text);
    }

    /// Append text to the buffered stderr.
    fn stderr_text(
        &mut self,
        text: &str,
    ) {
        self.stderr.push_str(text);
    }
}

/// What:
///  `ProcessOutput` writes text to this process's standard streams.
/// Why:
///  The CLI uses the real streams while tests use `BufferedOutput`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text); process.stderr.write(text);
/// ```
pub struct ProcessOutput;

/// What:
///  `impl FuzzCommandOutput for ProcessOutput` writes each stream's text to this process's standard streams.
/// Why:
///  the CLI prints its lines through the same interface tests capture with `BufferedOutput`,
///  and a failed stream write is dropped so printing never ends the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text); process.stderr.write(text);
/// ```
impl FuzzCommandOutput for ProcessOutput {
    /// Write the text to standard output.
    fn stdout_text(
        &mut self,
        text: &str,
    ) {
        let _ = std::io::stdout().write_all(text.as_bytes());
    }

    /// Write the text to standard error.
    fn stderr_text(
        &mut self,
        text: &str,
    ) {
        let _ = std::io::stderr().write_all(text.as_bytes());
    }
}
